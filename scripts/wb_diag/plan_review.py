"""One read-only briefing. Only the unmodified check-plan output is runner input."""

from . import check_plan as planner, plan_rust
from .common import DiagnosticError, encode, require
from .source import validate_path


def history(sources, required):
    if not sources:
        return None
    from . import catalog, cost
    result = cost.compare(sources, None, 1,
                          lambda src: catalog.read(src) if src.startswith('@') else cost.collect(src),
                          top_command=True)
    mode = result['mode']
    profile = {'updater-dev': planner.DEV, 'full': planner.FULL}.get(mode)
    local = result.get('platform') == 'local'
    metric = 'medianCommandSumMs' if local else 'medianCommandWindowMs'
    return dict(mode=mode, platform='local' if local else 'windows', samples=result['samples'],
                selection=result['selection'], profileInRequired=profile in required,
                sameSourceAndCacheVerified=False, **{metric: result[metric]}, slowest=result['costs'][0])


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


def rust_file(path, base, head, dirty):
    try:
        validate_path(path)
    except DiagnosticError:
        return dict(error='unsupported-source-path')
    try:
        result = plan_rust.report(head, path, 20, tests=True, related=True, base_ref=base)
    except DiagnosticError as exc:
        return dict(path=path, error=str(exc))
    except (UnicodeError, OSError):
        return dict(path=path, error='unreadable-rust-source')
    before, after = result['before'], result['after']
    row = dict(path=path, removedLines=before['changed'])
    if after['changed']:
        row['after'] = summarize_side(after, dirty)
    else:
        row['before'] = summarize_side(before, dirty)
    return row


def rust_changes(plan, layers, limit, path_filter):
    if plan['problems']:
        return {'status': 'incomplete-git-scope'}
    dirty = set().union(*(paths for name, paths in layers.items() if name != 'committed'))
    committed = {p for p in layers['committed'] if p.endswith('.rs')}
    eligible = sorted(committed - dirty, key=lambda p: (p != planner.PHYSICAL, p))
    if path_filter is not None:
        require(path_filter in eligible, 'clean-committed-rust-path-required')
    rows = []
    for path in ([path_filter] if path_filter else eligible[:limit]):
        item = rust_file(path, plan['mergeBase'], plan['head'], dirty)
        if len(encode(rows + [item])) > 6144:
            break
        rows.append(item)
    return dict(hintsOnly=True, committed=len(committed), dirtyPathsSkipped=sum(p.endswith('.rs') for p in dirty),
                omitted=len(eligible)-len(rows), files=rows)


def report(base, contexts, limit, sources, path_filter=None):
    require(1 <= limit <= 4, 'invalid-review-limit')
    plan, layers = planner.inspect_plan(base, contexts)
    result = planner.compact(plan)
    focus = plan['iteration']
    result.update(reviewOnly=True, layers=plan['layers'], scope=plan['scope'],
                  focus=dict(eligible=focus['automatic'], groups=focus['groups'],
                             blockers=focus['blockers'], uncoveredAreas=focus['uncoveredAreas']))
    if plan['problems']:
        result['next'] = 'resolve-git-scope'
    elif plan['unknownPathsCount']:
        result['next'] = 'classify-unmapped-changes'
    elif focus['automatic']:
        result['next'] = 'generate-check-plan'
    else:
        result['next'] = 'review-required-checks'
    result['rust'] = rust_changes(plan, layers, limit, path_filter)
    if sources:
        result['history'] = history(sources, plan['required'])
    # Scope and catalog can move during a lengthy read. Avoid combining two generations.
    if not plan['problems']:
        require((plan, layers) == planner.inspect_plan(base, contexts), 'review-inputs-changed')
    return result
