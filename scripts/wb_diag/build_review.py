"""Review one saved Windows Cargo trace. Never emit package IDs, argv or paths."""
from collections import Counter
from dataclasses import dataclass, field
from io import BytesIO
from pathlib import Path

from . import native
from .common import encode, label, local_path, number, parse, require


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


def review(args):
    require(1 <= args.limit <= 32, 'invalid-budget')
    if args.target is not None:
        label(args.target)
    require(not args.source.startswith('@'), 'result-required')
    path = local_path(Path(args.source))
    require(path.name == 'result' and path.is_dir(), 'result-required')
    files, sha = native.verified(path)
    view = native.project(path, files, sha)
    if args.snapshot is not None:
        require(args.snapshot == sha, 'source-changed')
    commands = parse(files['report.json'])['commands']
    targets, streams = {}, set()
    fresh = rebuilt = measured = 0
    for command in commands:
        stream = command.get('stdout', command.get('log'))
        if stream:
            require(stream not in streams, 'duplicate-command-log')
            streams.add(stream)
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
            entry = variants.setdefault(key, Usage())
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
    result.update(total=len(rows), items=rows[:args.limit])
    while len(encode(result)) + 1 > 8192:
        require(len(result['items']) > 1, 'review-too-large')
        result['items'].pop()
    return result
