"""One read-only briefing. Only the unmodified check-plan output is runner input."""

from contextlib import nullcontext
import json
import subprocess

from . import check_plan as planner, plan_rust
from .common import DiagnosticError, digest, encode, parse, require
from .source import validate_path


def history(sources, required, *, samples=None):
    if not sources:
        return None
    from . import catalog, cost

    def read(src):
        if samples is not None:
            return samples[src]
        return catalog.read(src) if src.startswith('@') else cost.collect(src)

    result = cost.compare(sources, None, 1, read, top_command=True)
    mode = result['mode']
    profile = {'updater-dev': planner.DEV, 'full': planner.FULL}.get(mode)
    local = result.get('platform') == 'local'
    metric = 'medianCommandSumMs' if local else 'medianCommandWindowMs'
    return dict(mode=mode, platform='local' if local else 'windows', samples=result['samples'],
                selection=result['selection'], profileInRequired=profile in required,
                sameSourceAndCacheVerified=False, **{metric: result[metric]}, slowest=result['costs'][0])


def automatic_history(required, connection=None):
    """Use one bounded index snapshot. Never substitute updater-dev for mandatory full."""
    from . import catalog
    mode = 'full' if planner.FULL in required else 'updater-dev' if planner.DEV in required else None
    meta = dict(source='local-index', sourceRechecked=False, currentSelectionVerified=False, mode=mode)
    if not mode:
        return dict(meta, status='no-required-profile')
    samples, reports = {}, set()
    selection = None
    failures = incompatible = duplicates = 0
    try:
        with (catalog.database() if connection is None else nullcontext(connection)) as conn:
            for i, row in enumerate(catalog.scan(conn, 32, None)):
                if i == 32:
                    meta['more'] = True
                    break
                run = row[0]
                require(catalog.RUN.fullmatch(run), 'index-corrupt')
                if row[3] != mode:
                    continue
                view, sample = catalog.decode(*row)
                meta.setdefault('latest', dict(ref='@' + run, passed=sample is not None))
                if sample is None:
                    failures += 1
                    continue
                require(sample['mode'] == mode, 'index-corrupt')
                if selection is None:
                    selection = sample['profile']
                if sample['profile'] != selection:
                    incompatible += 1
                    continue
                if sample['report'] in reports:
                    duplicates += 1
                    continue
                reports.add(sample['report'])
                samples['@' + run] = (view, sample)
                if len(samples) == 3:
                    meta['sampleLimitReached'] = True
                    break
    except FileNotFoundError:
        return dict(meta, status='index-missing')
    meta.update(failures=failures, otherSelections=incompatible, duplicates=duplicates)
    if not samples:
        return dict(meta, status='no-success-in-window')
    return dict(history(list(samples), required, samples=samples), **meta, refs=list(samples), status='historical')


def failure_candidates(rust):
    """Infer conventional libtest names only for visible updater test hints."""
    candidates = {}
    for row in rust.get('files', []):
        side = row.get('after', row.get('before', {}))
        for test in side.get('tests', []):
            path = test.get('path', row['path'])
            if not path.startswith('apps/update/src/'):
                continue
            parts = path[len('apps/update/src/'):-3].split('/')
            if parts[-1] in ('main', 'lib', 'mod'):
                parts.pop()
            for suffix in ([], ['tests']):
                name = '::'.join(parts + suffix + [test['name']])
                candidates[name] = test['calls']
    return candidates


def failure_history(conn, candidates):
    from . import catalog
    phase = 'updater-unit-tests'
    hits, latest = [], {}
    meta = dict(phase=phase, source='local-index', sourceRechecked=False, nameHintsOnly=True,
                scanned=0, incomplete=0, matchingRuns=0, more=False)
    for i, row in enumerate(catalog.scan(conn, 32, None)):
        if i == 32:
            meta['more'] = True
            break
        run = row[0]
        require(catalog.RUN.fullmatch(run), 'index-corrupt')
        view, sample = catalog.decode(*row, tests_conn=conn)
        outcomes, gap = catalog.phase_outcomes(view, sample, phase)
        meta['scanned'] += 1
        meta['incomplete'] += int(gap is not None)
        matched = False
        for name in sorted(candidates.keys() & outcomes.keys()):
            outcome = outcomes[name]
            source = dict(ref='@' + run, mode=view.scope['mode'])
            if outcome == 'failed':
                matched = True
                hit = dict(source, test=name, calls=candidates[name])
                if name in latest:
                    hit['newer'] = latest[name]
                hits.append(hit)
            if outcome in ('ok', 'failed'):
                latest.setdefault(name, dict(source, outcome=outcome))
        meta['matchingRuns'] += matched
    return dict(meta, status='historical', matches=hits[:3], omitted=max(0, len(hits)-3))


def indexed_review(result, auto_cost, failures):
    from . import catalog
    candidates = failure_candidates(result['rust']) if failures else {}
    if candidates:
        try:
            with catalog.database() as conn:
                result['failures'] = failure_history(conn, candidates)
                if auto_cost:
                    result['history'] = automatic_history(result['required'], conn)
            return
        except FileNotFoundError:
            result['failures'] = dict(status='index-missing')
    elif failures:
        result['failures'] = dict(status='no-visible-updater-tests')
    if auto_cost:
        result['history'] = automatic_history(result['required'])


def summarize_side(side, dirty):
    # Highlight ignored candidates before truncation. Never present them as passed tests.
    related = side['related']
    current = [item for item in related['tests'] if item['path'] not in dirty]
    tests = side['testHints'] + current
    tests.sort(key=lambda item: (not item['ignored'], not item.get('changed', False)))
    functions = side['functions']
    row = dict(lines=side['changed'], functions=[item['name'] for item in functions[:3]])
    if side['outside']:
        row['outside'] = side['outside']
    missing = side['omitted'] + max(0, len(functions) - 3)
    if missing:
        row['omittedFunctions'] = missing
    for item in tests[:3]:
        hint = dict(item, calls=item['calls'][:3])
        extra = hint.pop('omittedCalls') + max(0, len(item['calls']) - 3)
        if extra:
            hint['omittedCalls'] = extra
        row.setdefault('tests', []).append(hint)
    if len(current) != len(related['tests']):
        row['dirtyTestHintsSkipped'] = len(related['tests']) - len(current)
    hidden = side['omittedTests'] + related['omittedTests'] + max(0, len(tests) - 3)
    if hidden:
        row['omittedTests'] = hidden
    if related['skipped']:
        row['skippedModules'] = related['skipped']
    return row


def working_input(path):
    try:
        mode, data = planner.read_regular(path, 1024 * 1024, single_link=True)
    except FileNotFoundError:
        return None, None
    return (mode, digest(data)), data


def rust_file(path, base, head, dirty, snapshots):
    try:
        validate_path(path)
    except DiagnosticError:
        return dict(error='unsupported-source-path')
    row = dict(path=path)
    try:
        if path in dirty:
            row['source'] = 'working-tree'
            stamp, data = working_input(path)
            snapshots[path] = stamp
            row['fileSha256'] = stamp[1] if stamp else None
            result = plan_rust.working_report(base, head, path, data)
            if result is None:
                return dict(row, status='no-net-text-change')
        else:
            result = plan_rust.report(head, path, 20, tests=True, related=True, base_ref=base)
    except DiagnosticError as exc:
        return dict(row, error=str(exc))
    except (ValueError, OSError, subprocess.SubprocessError):
        return dict(row, error='unreadable-rust-source')
    before, after = result['before'], result['after']
    row['removedLines'] = before['changed']
    if after['changed']:
        row['after'] = summarize_side(after, dirty)
    else:
        row['before'] = summarize_side(before, dirty)
    return row


def rust_changes(plan, layers, limit, path_filter, working, snapshots):
    if plan['problems']:
        return {'status': 'incomplete-git-scope'}
    dirty = set().union(*(paths for name, paths in layers.items() if name != 'committed'))
    committed = {p for p in layers['committed'] if p.endswith('.rs')}
    local = {p for p in dirty if p.endswith('.rs')}
    choices = (committed | local) if working else (committed - dirty)
    eligible = sorted(choices, key=lambda p: (p not in local, p != planner.PHYSICAL, p))
    if path_filter is not None:
        require(path_filter in eligible, 'changed-rust-path-required' if working else 'clean-committed-rust-path-required')
    rows = []
    for path in ([path_filter] if path_filter else eligible[:limit]):
        item = rust_file(path, plan['mergeBase'], plan['head'], dirty, snapshots)
        if len(encode(rows + [item])) > 6144:
            break
        rows.append(item)
    shown = {r.get('path') for r in rows if 'error' not in r}
    return dict(hintsOnly=True, committed=len(committed), dirtyPathsSkipped=len(local - shown),
                omitted=len(eligible)-len(rows), files=rows)


def report(base, contexts, limit, sources, path_filter=None, *, working=False, auto_cost=False, failures=False,
           why=()):
    require(1 <= limit <= 4, 'invalid-review-limit')
    require(len(why) <= 4, 'too-many-review-queries')
    plan, layers = planner.inspect_plan(base, contexts)
    result = planner.compact(plan)
    focus = plan['iteration']
    result.update(reviewOnly=True, layers=plan['layers'], scope=plan['scope'],
                  focus=dict(eligible=focus['automatic'], groups=focus['groups'],
                             blockers=focus['blockers'], uncoveredAreas=focus['uncoveredAreas']))
    if focus['areas']:
        # Same path, symbols and line counts can still mean a different pilot input.
        for key in ('areas', 'catalogSha256', 'localInputsSha256'):
            result['focus'][key] = focus[key]
    for query in why:
        detail = planner.explain(plan, query)
        keys = ('decision', 'areas') if query == 'focus' else ('decision', 'triggeredBy', 'triggeredContexts')
        result.setdefault('why', {})[detail['query']] = {key: detail[key] for key in keys}
    if plan['problems']:
        result['next'] = 'resolve-git-scope'
    elif plan['unknownPathsCount']:
        result['next'] = 'classify-unmapped-changes'
    elif focus['automatic']:
        result['next'] = 'generate-check-plan'
    else:
        result['next'] = 'review-required-checks'
    snapshots = {}
    result['rust'] = rust_changes(plan, layers, limit, path_filter, working, snapshots)
    if auto_cost or failures:
        indexed_review(result, auto_cost, failures)
    if sources:
        result['history'] = history(sources, plan['required'])
    # Scope and catalog can move during a lengthy read. Avoid combining two generations.
    if not plan['problems']:
        require((plan, layers) == planner.inspect_plan(base, contexts), 'review-inputs-changed')
    for path, stamp in snapshots.items():
        try:
            require(working_input(path)[0] == stamp, 'review-inputs-changed')
        except (OSError, ValueError):
            raise DiagnosticError('review-inputs-changed') from None
    return result


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(',', ':'), allow_nan=False)


def baseline(stream):
    """Rebuild the latest full view in memory from one bounded CLI output chain."""
    raw = stream.read(131073)
    require(len(raw) <= 131072, 'review-chain-too-large')
    lines = raw.splitlines()
    require(1 <= len(lines) <= 16, 'invalid-review-chain')
    current = parse(lines[0])
    validate_review(current)
    for line in lines[1:]:
        change = parse(line)
        require(isinstance(change, dict) and type(change.get('replace')) is dict
                and type(change.get('remove')) is list, 'invalid-review-chain')
        following = {k: v for k, v in current.items() if k not in change['remove']}
        following.update(change['replace'])
        validate_review(following)
        require(canonical(change) == canonical(delta(current, following)), 'invalid-review-chain')
        current = following
    return current


def validate_review(before):
    keys = {'base', 'mergeBase', 'head', 'context', 'required', 'problems', 'unknownPathsCount',
            'needsReview', 'executed', 'releaseValidated', 'reviewOnly', 'layers', 'scope',
            'focus', 'next', 'rust', 'history', 'failures', 'why'}
    require(isinstance(before, dict) and set(before) <= keys and before.get('reviewOnly') is True
            and before.get('executed') is False and before.get('releaseValidated') is False
            and isinstance(before.get('required'), list) and isinstance(before.get('head'), str)
            and type(before.get('needsReview')) is bool and isinstance(before.get('next'), str)
            and all(isinstance(before.get(k), dict) for k in ('focus', 'layers', 'scope', 'rust')),
            'full-review-required')


def fingerprint(review):
    return digest(canonical(review).encode())


def delta(before, current, *, include_hashes=True):
    # Only current sections and known field names can reach stdout.
    validate_review(before)
    replacements = {k: v for k, v in current.items() if k not in before or canonical(v) != canonical(before[k])}
    removed = sorted(before.keys() - current.keys())
    result = dict(reviewOnly=True, executed=False, releaseValidated=False)
    if include_hashes:
        result.update(fromSha256=fingerprint(before), toSha256=fingerprint(current))
    return dict(result, replace=replacements, remove=removed)
