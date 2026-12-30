"""Review one saved Windows Cargo trace. Never emit package IDs, argv or paths."""
from collections import Counter
from dataclasses import dataclass, field
from io import BytesIO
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
    report = parse(files['report.json'])
    streams = [c.get('stdout', c.get('log')) for c in report['commands']]
    streams = [s for s in streams if s]
    require(len(set(streams)) == len(streams), 'duplicate-command-log')
    return view, report, files


def bounded(result, rows, limit):
    result.update(total=len(rows), items=rows[:limit])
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
