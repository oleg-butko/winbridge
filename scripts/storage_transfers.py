"""Advisory shared-package inventory and explicit reader receipts. Writes only stdout."""
import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import secrets
import stat
import sys

from storage_audit import directory_info, linked, live_rows


def require(ok, message='invalid'):
    if not ok:
        raise ValueError(message)


def component(name):
    require(isinstance(name, str) and re.fullmatch('[A-Za-z0-9_-][A-Za-z0-9_.-]{0,199}', name)
            and not name.endswith('.') and not re.fullmatch('CON|PRN|AUX|NUL|COM[0-9]|LPT[0-9]',
                                                        name.split('.')[0].upper()), 'unsafe-name')


def check_file(path):
    require('..' not in path.parts, 'unsafe-path')
    path = path.absolute()
    for parent in reversed(path.parents):
        directory_info(parent)
    info = path.lstat()
    require(not linked(info) and stat.S_ISREG(info.st_mode), 'unsafe-file')
    return info


def stamp(info):
    return info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns


def read(path, *, digest=False, sink=None, size=None):
    before = check_file(path)
    if size is not None:
        require(before.st_size == size, 'size-mismatch')
    fd = os.open(path, os.O_RDONLY | getattr(os, 'O_BINARY', 0) |
                 getattr(os, 'O_NOFOLLOW', 0) | getattr(os, 'O_NONBLOCK', 0))
    with os.fdopen(fd, 'rb') as stream:
        require(stamp(os.fstat(fd)) == stamp(before), 'changed')
        if sink is not None:
            hasher = hashlib.sha256()
            remaining = before.st_size
            while remaining:
                block = stream.read(min(remaining, 1024 * 1024))
                require(block, 'short copy')
                hasher.update(block)
                require(sink.write(block) == len(block), 'short write')
                remaining -= len(block)
            require(not stream.read(1), 'changed')
            value = hasher.hexdigest()
        elif digest:
            value = hashlib.file_digest(stream, 'sha256').hexdigest()
        else:
            value = stream.read(65537)
            require(len(value) <= 65536, 'oversized')
        require(stamp(os.fstat(fd)) == stamp(before), 'changed')
    require(stamp(check_file(path)) == stamp(before), 'changed')
    return value


def decode(raw):
    def unique(pairs):
        result = dict(pairs)
        require(len(pairs) == len(result), 'duplicate-key')
        return result
    value = json.loads(raw.decode('utf-8-sig'), object_pairs_hook=unique)
    require(isinstance(value, dict))
    return value


def package_parts(key):
    parts = key.split('/')
    for part in parts:
        component(part)
    require((parts[0] == 'deliveries' and len(parts) == 3) or
            (parts[0] == 'source-archives' and len(parts) in (2, 3) and parts[-1].endswith('.zip')),
            'unsupported')
    return parts


def inspect(root, key, *, copy_to=None, expected=None):
    parts = package_parts(key)
    package = root.joinpath(*parts)
    snapshot = parts[0] == 'deliveries' and len(parts) == 3
    if snapshot:
        require('.part-' not in parts[2].lower(), 'staging-present')
        payload = package / 'payload.zip'
        marker = package / 'ready.json'
    else:
        payload = package
        marker = payload.with_suffix('.zip.ready.json')
    if not snapshot:
        try:
            payload.with_suffix('.zip.part').lstat()
        except FileNotFoundError:
            pass
        else:
            raise ValueError('staging-present')
    raw = read(marker)
    ready = decode(raw)
    require(type(ready.get('schemaVersion')) is int and ready['schemaVersion'] == 1)
    side = package / 'manifest.json' if snapshot else payload.with_suffix('.zip.sha256')
    before = stamp(check_file(side))
    if snapshot:
        require(ready['projectId'] == parts[1] and ready['snapshotId'] == parts[2], 'identity')
        require(read(side, digest=True) == ready['manifestSha256'], 'manifest-mismatch')
        size, digest = ready['payloadBytes'], ready['payloadSha256']
    else:
        require(ready['archive'] == parts[-1], 'identity')
        size, digest = ready['bytes'], ready['sha256']
        require(read(side).decode().rstrip('\r\n') == f'{digest}  {payload.name}', 'checksum-mismatch')
    require(type(size) is int and size > 0 and isinstance(digest, str) and re.fullmatch('[a-f0-9]{64}', digest))
    require(check_file(payload).st_size == size, 'size-mismatch')
    package_id = dict(path=key, bytes=size, sha256=digest, readySha256=hashlib.sha256(raw).hexdigest())
    if expected is not None:
        require(package_id == expected, 'package-changed')
    require(read(payload, digest=True, sink=copy_to, size=size) == digest, 'payload-mismatch')
    require(read(marker) == raw and stamp(check_file(side)) == before, 'changed')
    return package_id


def scan_packages(root, scan):
    for zone in ('deliveries', 'source-archives'):
        candidates = {}
        try:
            for parts, size, _ in live_rows(root / zone, scan, preserve_case=True):
                if zone == 'deliveries' and len(parts) == 3:
                    if parts[2] not in ('payload.zip', 'manifest.json', 'ready.json'):
                        scan['skipped'] += 1
                        continue
                    name = '/'.join(parts[:2])
                elif zone == 'source-archives' and len(parts) in (1, 2):
                    name = re.sub(r'\.(ready\.json|sha256|part)$', '', '/'.join(parts))
                    if not name.endswith('.zip'):
                        scan['skipped'] += 1
                        continue
                else:
                    scan['skipped'] += 1
                    continue
                key = zone + '/' + name
                candidates[key] = candidates.get(key, 0) + size
        except (OSError, ValueError):
            scan['errors'] += 1
        for key, size in sorted(candidates.items()):
            status, package = inspect_status(root, key)
            yield key, size, status, package


def inspect_status(root, key):
    package = None
    try:
        package = inspect(root, key)
        status = 'verified'
    except FileNotFoundError:
        status = 'incomplete'
    except (OSError, ValueError, KeyError, TypeError, RecursionError) as exc:
        status = str(exc) if type(exc) is ValueError and re.fullmatch('[a-z-]+', str(exc)) else 'unreadable'
    return status, package


def explain(root, key, compare=False):
    package_parts(key)
    directory_info(root)
    status, package = inspect_status(root, key)
    if package:
        return dict(status=status, package=package)
    category, details = diagnose(root, key, status, compare)
    return dict(path=key, status=status, reason=category, **details)


def diagnose(root, key, status, compare):
    parts = package_parts(key)
    path = root / key
    snapshot = parts[0] == 'deliveries'
    if snapshot:
        files = {'manifest': path / 'manifest.json', 'ready': path / 'ready.json',
                 'payload': path / 'payload.zip'}
    else:
        files = {'checksum': path.with_suffix('.zip.sha256'), 'ready': path.with_suffix('.zip.ready.json'),
                 'payload': path}
    sizes = {}
    missing = []
    for role, file in files.items():
        try:
            sizes[role] = check_file(file).st_size
        except FileNotFoundError:
            missing.append(role)
    result = dict(missing=missing, observedBytes=sizes)
    if status == 'size-mismatch' and 'ready' in sizes:
        ready = decode(read(files['ready']))
        declared = ready['payloadBytes' if snapshot else 'bytes']
        require(type(declared) is int and declared > 0)
        result['declaredPayloadBytes'] = declared
    if status == 'staging-present':
        if compare and snapshot and 'manifest' in sizes and 'payload' in sizes:
            published = key.split('/')[-1].partition('.part-')[0]
            target = '/'.join([*parts[:2], published])
            try:
                checked = inspect(root, target)
                manifest = read(root / target / 'manifest.json', digest=True)
                same = (sizes['payload'] == checked['bytes']
                        and read(files['payload'], digest=True) == checked['sha256']
                        and read(files['manifest'], digest=True) == manifest)
                result['publishedPair'] = 'matches' if same else 'different'
            except (OSError, ValueError, KeyError, TypeError, RecursionError):
                result['publishedPair'] = 'unverified'
        return 'staging', result
    if (snapshot and parts[1] == 'snapshot-fixture'
            and re.fullmatch(r'gate-[a-zA-Z0-9_-]+-(missing-ready|corrupt)', parts[2])
            and 'manifest' in sizes and status in ('size-mismatch', 'incomplete')):
        manifest = decode(read(files['manifest']))
        if manifest.get('snapshotId') == parts[2]:
            if (parts[2].endswith('-missing-ready') and status == 'incomplete'
                    and missing == ['ready', 'payload']):
                return 'fixture-missing-ready', result
            if (parts[2].endswith('-corrupt') and status == 'size-mismatch' and not missing
                    and read(files['payload']) == b'not the declared ZIP'):
                return 'fixture-corrupt', result
    if not snapshot and missing == ['checksum', 'ready']:
        if compare:
            result['sha256'] = read(path, digest=True, size=sizes['payload'])
        return 'archive-without-sidecars', result
    return status, result


def triage(root, top, reason=None, offset=0, compare=False):
    require(offset >= 0, 'negative offset')
    scan = dict(skipped=0, errors=0, directoriesVisited=0)
    counts, sizes = Counter(), Counter()
    rows = []
    verified = 0
    for key, size, status, _ in scan_packages(root, scan):
        if status == 'verified':
            verified += 1
            continue
        try:
            category, details = diagnose(root, key, status, compare)
        except (OSError, ValueError, KeyError, TypeError, AttributeError, RecursionError):
            category, details = 'unverified', {}
        counts[category] += 1
        sizes[category] += size
        if not reason or reason == category:
            rows.append(dict(path=key, bytes=size, status=status, reason=category, **details))
    rows.sort(key=lambda r: (-r['bytes'], r['path']))
    return dict(scan=scan, partial=bool(scan['errors'] or scan['skipped']), verified=verified,
                issues=sum(counts.values()), counts=dict(counts), logicalBytes=dict(sizes),
                matching=len(rows), rows=rows[offset:offset + top])


def discover(root, top):
    counts, sizes = Counter(), Counter()
    issues = []
    scan = dict(skipped=0, errors=0, directoriesVisited=0)
    for key, size, status, _ in scan_packages(root, scan):
        zone = key.split('/')[0]
        counts[zone + '/' + status] += 1
        sizes[zone + '/' + status] += size
        if status != 'verified':
            issues.append(dict(path=key, status=status, bytes=size))
    return dict(scan=scan, counts=dict(counts), logicalBytes=dict(sizes),
                issues=len(issues), examples=sorted(issues, key=lambda r: -r['bytes'])[:top])


def reader(name):
    require(isinstance(name, str) and re.fullmatch('[1-9][0-9]{0,2}', name), 'invalid-agent')
    return name


def ticket(root, package, sender, readers):
    require(1 <= len(readers) <= 64 and len(set(readers)) == len(readers), 'invalid-readers')
    return dict(version=1, transfer=secrets.token_hex(12), sender=reader(sender),
                readers=sorted(map(reader, readers)), package=inspect(root, package))


def validate(t):
    require(type(t['version']) is int and t['version'] == 1 and re.fullmatch('[a-f0-9]{24}', t['transfer']))
    reader(t['sender'])
    readers = t['readers']
    require(type(readers) is list and 1 <= len(readers) <= 64 and len(set(readers)) == len(readers))
    for name in readers:
        reader(name)
    p = t['package']
    require(isinstance(p['path'], str) and type(p['bytes']) is int and p['bytes'] > 0
            and all(re.fullmatch('[0-9a-f]{64}', p[k]) for k in ('sha256', 'readySha256')))


def receive(root, t, agent, copy):
    validate(t)
    require(reader(agent) in t['readers'], 'unknown-reader')
    check_file(copy)
    require(not copy.absolute().is_relative_to(root.absolute()), 'expected-local-copy')
    package = t['package']
    require(inspect(root, package['path']) == package, 'package-changed')
    original = root / package['path']
    if package['path'].startswith('deliveries/'):
        original = original / 'payload.zip'
    require(not copy.samefile(original), 'expected-local-copy')
    require(check_file(copy).st_size == t['package']['bytes']
            and read(copy, digest=True) == t['package']['sha256'], 'copy-mismatch')
    return dict(ticket=t, reader=agent, phase='received')


def finish(receipt, agent, evidence):
    validate(receipt['ticket'])
    require(receipt['phase'] == 'received' and receipt['reader'] == reader(agent)
            and agent in receipt['ticket']['readers'], 'wrong-reader-or-phase')
    require(isinstance(evidence, str) and re.fullmatch('[a-zA-Z0-9_.-]{1,100}', evidence), 'invalid-evidence-id')
    return dict(receipt, phase='finished', evidence=evidence)


def status(root, t, receipts):
    validate(t)
    require(inspect(root, t['package']['path']) == t['package'], 'package-changed')
    return receipt_status(t, receipts)


def receipt_status(t, receipts):
    waiting, active, done = set(t['readers']), set(), {}
    for r in receipts:
        who = reader(r['reader'])
        require(r['ticket'] == t and who in t['readers'], 'foreign-receipt')
        require(r['phase'] in ('received', 'finished'), 'unknown-phase')
        waiting.discard(who)
        if r['phase'] == 'finished':
            require(re.fullmatch('[a-zA-Z0-9_.-]{1,100}', r['evidence'])
                    and done.get(who, r['evidence']) == r['evidence'], 'conflicting-evidence')
            done[who] = r['evidence']
        else:
            active.add(who)
    return dict(waiting=sorted(waiting), received=sorted(active - done.keys()), finished=done,
                allConfirmed=len(done) == len(t['readers']))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    actions = parser.add_subparsers(dest='command', required=True)
    for cmd in ('scan', 'triage', 'explain', 'ticket', 'receive', 'finish', 'status'):
        p = actions.add_parser(cmd)
        if cmd in ('scan', 'triage', 'explain', 'ticket', 'receive', 'status'):
            p.add_argument('--root', required=True, type=Path)
        if cmd in ('receive', 'finish'):
            p.add_argument('--agent', required=True)
        if cmd in ('receive', 'status'):
            p.add_argument('--ticket', required=True, type=Path)
        if cmd in ('scan', 'triage'):
            if cmd == 'triage':
                p.add_argument('--compare', action='store_true')
                p.add_argument('--reason')
                p.add_argument('--offset', type=int, default=0)
            p.add_argument('--top', type=int, choices=range(21), default=3)
        elif cmd == 'explain':
            p.add_argument('--package', required=True)
            p.add_argument('--compare', action='store_true')
        elif cmd == 'ticket':
            p.add_argument('--sender', required=True)
            p.add_argument('--reader', required=True, action='append')
            p.add_argument('--package', required=True)
        elif cmd == 'receive':
            p.add_argument('--copy', required=True, type=Path)
        elif cmd == 'finish':
            p.add_argument('--received', required=True, type=Path)
            p.add_argument('--evidence', required=True)
        else:
            p.add_argument('--receipt', action='append', type=Path, default=[])
    args = parser.parse_args()
    try:
        if args.command == 'scan':
            result = discover(args.root, args.top)
        elif args.command == 'triage':
            result = triage(args.root, args.top, args.reason, args.offset, args.compare)
        elif args.command == 'explain':
            result = explain(args.root, args.package, args.compare)
        elif args.command == 'ticket':
            result = dict(ticket=ticket(args.root, args.package, args.sender, args.reader))
        elif args.command == 'receive':
            result = dict(receipt=receive(args.root, decode(read(args.ticket))['ticket'], args.agent, args.copy))
        elif args.command == 'finish':
            result = dict(receipt=finish(decode(read(args.received))['receipt'], args.agent, args.evidence))
        else:
            result = status(args.root, decode(read(args.ticket))['ticket'],
                            [decode(read(path))['receipt'] for path in args.receipt])
        print(json.dumps(dict(deletionAuthorized=False, **result), separators=(',', ':')))
        if args.command == 'scan' and (result['issues'] or result['scan']['errors'] or result['scan']['skipped']):
            sys.exit(2)
    except (OSError, ValueError, KeyError, TypeError, RecursionError) as exc:
        sys.exit(f'transfer review failed: {exc}')


if __name__ == '__main__':
    main()
