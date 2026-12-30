"""Review one saved Windows Cargo trace. Never emit package IDs, argv or paths."""
from collections import Counter
from dataclasses import dataclass, field
from heapq import nsmallest
from io import BytesIO
from itertools import combinations
from pathlib import Path
from statistics import median

from . import cost, native
from .common import digest, encode, label, local_path, number, parse, require


def artifacts(command, files):
    """Cross-check the runner's counters and ordered rebuild list against stdout."""
    reported = 'freshArtifacts' in command or 'rebuiltArtifacts' in command
    fresh, rebuilt = 0, []
    output = command.get('stdout', command.get('log'))
    require(not reported or output, 'missing-command-log')
    if output:
        for line in BytesIO(files[output]):
            line = line.removeprefix(b'\xef\xbb\xbf').lstrip()
            if not line.startswith(b'{') or b'compiler-artifact' not in line:
                continue
            row = parse(line)
            if row.get('reason') != 'compiler-artifact':
                continue
            require(type(row['fresh']) is bool, 'invalid-cargo-artifact')
            if row['fresh']:
                fresh += 1
            else:
                target = row['target']
                rebuilt.append(dict(package=row['package_id'], target=target['name'], kind=target['kind']))
            yield row
    if reported or fresh or rebuilt:
        require(reported and 'freshArtifacts' in command and 'rebuiltArtifacts' in command and
                number(command['freshArtifacts']) == fresh and command['rebuiltArtifacts'] == rebuilt,
                'artifact-evidence-mismatch')


@dataclass
class Usage:
    first_seen: str
    fresh: int = 0
    rebuilds: Counter = field(default_factory=Counter)


def variant(row):
    target = row['target']
    kind, package = target['kind'], row['package_id']
    profile, features, paths = row['profile'], row['features'], row['filenames']
    require(isinstance(package, str) and package and isinstance(kind, list) and kind
            and isinstance(paths, list) and paths and isinstance(features, list)
            and all(isinstance(s, str) and s for s in kind + paths + features)
            and isinstance(profile, dict) and type(profile['test']) is bool, 'invalid-cargo-artifact')
    # Compare observed Cargo fields, not actual target contents or fingerprints.
    return (package, tuple(sorted(kind)), tuple(sorted(features)),
            encode(sorted(profile.items())), tuple(sorted(paths)))


def read(source):
    require(not source.startswith('@'), 'result-required')
    path = local_path(Path(source))
    require(path.name == 'result' and path.is_dir(), 'result-required')
    files, sha = native.verified(path)
    view = native.project(path, files, sha)
    return view, checked_report(files), files


def checked_report(files):
    report = parse(files['report.json'])
    streams = [c.get('stdout', c.get('log')) for c in report['commands']]
    streams = [s for s in streams if s]
    require(len(set(streams)) == len(streams), 'duplicate-command-log')
    return report


def bounded(result, rows, limit, total=None):
    result.update(total=len(rows) if total is None else total, items=rows[:limit])
    while len(encode(result)) + 1 > 8192:
        require(len(result['items']) > 1, 'review-too-large')
        result['items'].pop()
    return result


def compare_phase(args):
    phase = label(args.phase)
    groups, reports, snapshots = {}, set(), []
    profile = None
    for index, source in enumerate(args.sources):
        view, report, files = read(source)
        require(view.summary['reportedPassed'], 'failed-report-not-comparable')
        report_id = view.summary['reportSha256']
        require(report_id not in reports, 'duplicate-report')
        reports.add(report_id)
        snapshots.append(view.sha)
        selection = cost.selection_digest(report)
        require(profile is None or profile == selection, 'different-command-selections')
        profile = selection
        cmd = next((c for c in report['commands'] if c['name'] == phase), None)
        require(cmd is not None, 'unknown-command')
        outputs = []
        for row in artifacts(cmd, files):
            outputs.append((label(row['target']['name']), variant(row), row['fresh']))
        require(outputs, 'cargo-artifacts-required')
        # Preserve multiplicity. Different output sets must not be pooled
        # merely because the total number of rebuilt artifacts is the same.
        key = digest(encode(sorted(outputs)).encode())
        if key not in groups:
            rebuilt = sorted(name for name, _, fresh in outputs if not fresh)
            groups[key] = dict(fresh=len(outputs) - len(rebuilt), rebuilt=len(rebuilt),
                               firstTargets=rebuilt[:12], runIndexes=[], times=[])
        groups[key]['runIndexes'].append(index)
        groups[key]['times'].append(cmd['elapsedMs'])
        del files

    snapshot = digest(encode([phase, snapshots]).encode())
    require(args.snapshot is None or args.snapshot == snapshot, 'source-changed')
    for group in groups.values():
        times = group.pop('times')
        group.update(medianMs=median(times), minMs=min(times), maxMs=max(times))
    result = dict(phase=phase, snapshot=snapshot, samples=len(reports), selection=profile,
                  mode=report['validationMode'], live=False, releaseValidated=False,
                  sameSourceAndCacheVerified=False)
    return bounded(result, sorted(groups.values(), key=lambda row: row['rebuilt']), args.limit)


def command_targets(cmd, files):
    targets = {}
    for row in artifacts(cmd, files):
        package, kind, features, profile, paths = variant(row)
        identity = (label(row['target']['name']), package, kind)
        outputs = targets.setdefault(identity, {})
        # A command may report the same variant more than once.
        key = features, profile, paths
        outputs[key] = outputs.get(key, False) or not row['fresh']
    return targets


def compare_commands(result, commands, files, phases, limit):
    require(phases[0] != phases[1], 'distinct-commands-required')
    selected = {c['name']: c for c in commands}
    require(all(label(p) in selected for p in phases), 'unknown-command')
    left, right = (command_targets(selected[p], files) for p in phases)
    require(left and right, 'cargo-artifacts-required')
    shared = left.keys() & right.keys()
    result.update(left=phases[0], right=phases[1], leftOnly=len(left) - len(shared),
                  rightOnly=len(right) - len(shared), shared=len(shared),
                  changedConfigurations=0, outputsOnly=0, rebuiltInBoth=0,
                  causeVerified=False)
    transitions = Counter()
    rows = []
    for name, package, kind in sorted(shared):
        a, b = left[name, package, kind], right[name, package, kind]
        changed = {k[:2] for k in a} != {k[:2] for k in b}
        outputs_only = not changed and a.keys() != b.keys()
        states = Counter((a[k], b[k]) for k in a.keys() & b.keys())
        transitions.update(states)
        repeated = states[True, True]
        result['changedConfigurations'] += changed
        result['outputsOnly'] += outputs_only
        result['rebuiltInBoth'] += bool(repeated)
        if not (changed or outputs_only or repeated):
            continue
        row = dict(target=name)
        if repeated:
            row['repeatedVariants'] = repeated
        if outputs_only:
            row['outputsOnly'] = True
        if changed:
            row['configurationChanged'] = True
            row['profileChanged'] = {k[1] for k in a} != {k[1] for k in b}
            row['featuresChanged'] = {k[0] for k in a} != {k[0] for k in b}
            # Reveal only known flags. A mixture of variants is not a single flag value.
            for flag in ('io-std', 'bundled-sqlite', 'update-validation'):
                states = [{flag in k[0] for k in side} for side in (a, b)]
                if states[0] != states[1]:
                    row[flag] = [next(iter(v)) if len(v) == 1 else None for v in states]
        rows.append(row)
    result['sharedVariants'] = dict(freshBoth=transitions[False, False],
                                    rebuiltLeft=transitions[True, False],
                                    rebuiltRight=transitions[False, True],
                                    rebuiltBoth=transitions[True, True])
    rows.sort(key=lambda r: ('configurationChanged' not in r, 'repeatedVariants' not in r, r['target']))
    return bounded(result, rows, limit)


@dataclass(frozen=True)
class TargetSets:
    configurations: frozenset
    outputs: frozenset
    rebuilt: frozenset


def rank_pairs(result, commands, files, limit, *, optional=False):
    # Index once. Keep only the fields needed for set comparisons per pair.
    indexed = {}
    for cmd in commands:
        targets = command_targets(cmd, files)
        if targets:
            indexed[cmd['name']] = {
                identity: TargetSets(frozenset(k[:2] for k in variants), frozenset(variants),
                                     frozenset(k for k, rebuilt in variants.items() if rebuilt))
                for identity, variants in targets.items()
            }
    count = len(indexed)
    require(optional or count >= 2, 'two-cargo-commands-required')
    result.update(commands=len(commands), commandsWithArtifacts=count,
                  pairsChecked=count * (count - 1) // 2, pairsWithRebuilds=0,
                  causeVerified=False, total=0)

    def candidates():
        for first, second in combinations(indexed, 2):
            left, right = indexed[first], indexed[second]
            shared = left.keys() & right.keys()
            changed = paths = repeated = 0
            for identity in shared:
                a, b = left[identity], right[identity]
                if a.configurations != b.configurations:
                    changed += 1
                elif a.outputs != b.outputs:
                    paths += 1
                repeated += not a.rebuilt.isdisjoint(b.rebuilt)
            if changed or paths or repeated:
                result['total'] += 1
                result['pairsWithRebuilds'] += bool(repeated)
                yield dict(left=first, right=second, shared=len(shared),
                           rebuiltInBoth=repeated, changedConfigurations=changed, outputsOnly=paths)

    # Stable ties follow report order. Do not retain all O(n²) candidate rows.
    top = nsmallest(limit, candidates(), key=lambda r: (
        -r['rebuiltInBoth'], -r['changedConfigurations'], -r['outputsOnly']))
    for row in top:
        if row['rebuiltInBoth']:
            left, right = indexed[row['left']], indexed[row['right']]
            row['firstTargets'] = nsmallest(3, (i[0] for i in left.keys() & right.keys()
                                                if not left[i].rebuilt.isdisjoint(right[i].rebuilt)))
    return bounded(result, top, limit, total=result['total'])


def review(args):
    require(1 <= args.limit <= 32 and 1 <= len(args.sources) <= 32, 'invalid-budget')
    if args.phase is not None:
        return compare_phase(args)
    require(len(args.sources) == 1, 'phase-required')
    if args.target is not None:
        label(args.target)
    view, report, files = read(args.sources[0])
    require(args.snapshot is None or args.snapshot == view.sha, 'source-changed')
    commands = report['commands']
    if args.compare or args.pairs:
        result = dict(**view.header(), reportedPassed=view.summary['reportedPassed'])
        require(result['reportedPassed'], 'failed-report-not-comparable')
        if args.pairs:
            return rank_pairs(result, commands, files, args.limit)
        return compare_commands(result, commands, files, args.compare, args.limit)
    targets = {}
    fresh = rebuilt = measured = 0
    for command in commands:
        seen = False
        for row in artifacts(command, files):
            seen = True
            name = label(row['target']['name'])
            key = variant(row)
            fresh += row['fresh']
            rebuilt += not row['fresh']
            if args.target is not None and name != args.target:
                continue
            variants = targets.setdefault(name, {})
            entry = variants.setdefault(key, Usage(command['name']))
            if row['fresh']:
                entry.fresh += 1
            else:
                entry.rebuilds[command['name']] += 1
        measured += seen

    require(measured, 'cargo-artifacts-required')
    result = dict(**view.header(), reportedPassed=view.summary['reportedPassed'],
                  commands=len(commands), commandsWithArtifacts=measured,
                  freshArtifacts=fresh, rebuiltArtifacts=rebuilt)
    rows = []
    for name, variants in targets.items():
        configs = {}
        phases = Counter()
        repeats = 0
        for key, entry in variants.items():
            # Key without filenames: same visible configuration can produce
            # different outputs (e.g. workspace build vs test dependency).
            config = configs.setdefault(key[:-1], len(configs) + 1)
            phases.update(entry.rebuilds)
            repeats += max(0, len(entry.rebuilds) - 1)
            if args.target is not None:
                rows.append(dict(variant=len(rows) + 1, configuration=config, fresh=entry.fresh,
                                 rebuilt=sum(entry.rebuilds.values()),
                                 firstSeen=entry.first_seen, ioStd='io-std' in key[2],
                                 bundledSqlite='bundled-sqlite' in key[2],
                                 updateValidation='update-validation' in key[2],
                                 rebuildingCommands=len(entry.rebuilds), firstCommands=list(entry.rebuilds)[:3]))
        if args.target is None and phases:
            rows.append(dict(target=name, rebuilt=sum(phases.values()), fresh=sum(v.fresh for v in variants.values()),
                             configurations=len(configs), variants=len(variants),
                             rebuildingCommands=len(phases), repeatRebuilds=repeats))
    if args.target is None:
        rows.sort(key=lambda r: (-r['rebuilt'], r['target']))
    else:
        result['target'] = args.target
    return bounded(result, rows, args.limit)
