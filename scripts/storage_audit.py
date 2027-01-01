"""Read-only storage summary from an inventory CSV or a local directory tree."""
import argparse
import csv
from dataclasses import dataclass
from datetime import datetime, timezone
import json
import os
import stat
import time
from pathlib import Path
import re
import sys

AREAS = {
    'staging': '.winbridge/updater/staging',
    'archives': '.winbridge/updater/archives',
    'validation': 'cache/validation-v1/targets',
    'installed': 'cache/installed-updates/targets',
    'snapshots': 'workspaces/snapshot-fixture',
    'runtime': 'runtime/update',
    'test205': 'runtime-test-205/update',
}
DAYS = (7, 14, 30, 60)


STAGE_PARTS = {
    'operator-': {'task-checkpoint', 'rollback-checkpoint', 'observer-worker.exe', 'observer-updater.exe'},
    'standard205-': {'target', 'candidate', 'prepared', 'case', 'build', 'saved'},
}


@dataclass
class Group:
    size: int = 0
    files: int = 0
    last: datetime | None = None
    direct: bool = False
    nested: bool = False

    def add(self, size, last, tail):
        self.size += size
        self.files += 1
        self.last = max(self.last, last) if self.last else last
        self.direct |= tail == ['.keep']
        self.nested |= len(tail) > 1 and '.keep' in tail

    def marker(self):
        return 'direct' if self.direct else 'nestedOnly' if self.nested else 'noneSeen'


def timestamp(value):
    if not re.fullmatch(r'[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(?:\.[0-9]{1,7})?Z', value):
        raise ValueError('expected UTC timestamp')
    return datetime.fromisoformat(value)


def totals(groups):
    return dict(directories=len(groups), bytes=sum(g.size for g in groups))


def summarize(groups, as_of, top):
    loose = groups.get(None, Group())
    dirs = {k: v for k, v in groups.items() if k is not None}
    markers = {kind: [g for g in dirs.values() if g.marker() == kind]
               for kind in ('direct', 'nestedOnly', 'noneSeen')}
    result = dict(bytes=sum(g.size for g in groups.values()), files=sum(g.files for g in groups.values()),
                  looseFiles=loose.files, looseBytes=loose.size, directories=len(dirs),
                  keep={key: totals(values) for key, values in markers.items()},
                  olderWithoutObservedKeep={str(days): totals([g for g in markers['noneSeen']
                      if (as_of - g.last).days >= days]) for days in DAYS})
    if top:
        result['largest'] = [
            dict(name=name[:100], bytes=g.size, files=g.files, lastUtc=g.last.isoformat(), keep=g.marker())
            for name, g in sorted(dirs.items(), key=lambda pair: (-pair[1].size, pair[0]))[:top]]
    return result


def csv_rows(path, before):
    with path.open(encoding='utf-8-sig', newline='') as stream:
        rows = csv.reader(stream, strict=True)
        if next(rows, None) != ['Path', 'Bytes', 'Created', 'Modified']:
            raise ValueError('expected Path,Bytes,Created,Modified')
        for row in rows:
            try:
                name, value, created, modified = row
                parts = name.lower().replace('\\', '/').split('/')
                if (':' in name or any(p in ('', '.', '..') for p in parts)
                        or not re.fullmatch('[0-9]+', value)):
                    raise ValueError()
                size = int(value)
                last = max(timestamp(created), timestamp(modified))
            except ValueError:
                raise ValueError(f'invalid inventory row ending at line {rows.line_num}') from None
            yield parts, size, last
    after = path.stat()
    if (before.st_size, before.st_mtime_ns, before.st_ino) != (after.st_size, after.st_mtime_ns, after.st_ino):
        raise ValueError('inventory changed during analysis')


def linked(info):
    return stat.S_ISLNK(info.st_mode) or bool(
        getattr(info, 'st_file_attributes', 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT)


def directory_info(path):
    info = path.lstat()
    if linked(info) or not stat.S_ISDIR(info.st_mode):
        raise ValueError('expected a directory without links or reparse points')
    return info


def live_rows(root, scan, *, preserve_case=False):
    if '..' in root.parts:
        raise ValueError('parent traversal in scan root')
    root = root.absolute()
    for ancestor in reversed(root.parents):
        directory_info(ancestor)
    base = directory_info(root)
    pending = [(root, [])]
    while pending:
        path, prefix = pending.pop()
        try:
            current = path.lstat()
            if linked(current) or current.st_dev != base.st_dev or not stat.S_ISDIR(current.st_mode):
                scan['skipped'] += 1
                continue
            with os.scandir(path) as children:
                scan['directoriesVisited'] += 1
                for entry in children:
                    try:
                        info = entry.stat(follow_symlinks=False)
                        if linked(info):
                            scan['skipped'] += 1
                            continue
                        parts = prefix + [entry.name if preserve_case else entry.name.lower()]
                        if stat.S_ISDIR(info.st_mode):
                            pending.append((Path(entry.path), parts))
                        elif stat.S_ISREG(info.st_mode):
                            # Windows 3.11 reports creation via ctime. POSIX ctime is metadata change.
                            created = getattr(info, 'st_birthtime', info.st_ctime) if os.name == 'nt' else 0
                            yield parts, info.st_size, datetime.fromtimestamp(
                                max(created, info.st_mtime), timezone.utc)
                        else:
                            scan['skipped'] += 1
                    except (OSError, OverflowError, ValueError):
                        scan['errors'] += 1
        except OSError:
            scan['errors'] += 1
    if not os.path.samestat(base, directory_info(root)):
        raise ValueError('scan root changed during measurement')


def child_directories(root):
    if '..' in root.parts:
        raise ValueError('parent traversal in comparison root')
    root = root.absolute()
    for ancestor in reversed(root.parents):
        directory_info(ancestor)
    directory_info(root)
    with os.scandir(root) as entries:
        names = set()
        for entry in entries:
            info = entry.stat(follow_symlinks=False)
            if stat.S_ISDIR(info.st_mode) and not linked(info):
                names.add(entry.name.lower())
        return names


def match_deliveries(stage, shared_root):
    # Paths are from fixed layouts. Never open a path supplied by the CSV.
    names = child_directories(shared_root)
    deliveries = child_directories(shared_root / 'installed-updates')
    result = {}
    for prefix in STAGE_PARTS:
        matched, unseen = [], []
        for name, group in stage.items():
            if name and name.startswith(prefix):
                found = name in names or (prefix == 'operator-' and name[len(prefix):] in deliveries)
                (matched if found else unseen).append(group)
        result[prefix + '*'] = dict(nameMatch=totals(matched), noNameMatch=totals(unseen))
    return result


def aggregate(rows, as_of, area, top, shared=False, match_shared=None):
    buckets = {key: {} for key in AREAS}
    overall = {}
    future = 0
    lookup = {tuple(prefix.split('/')): key for key, prefix in AREAS.items()}
    components = {}
    targets = {}
    for parts, size, last in rows:
        future += last > as_of
        key = parts[0] if len(parts) > 1 else None
        overall.setdefault(key, Group()).add(size, last, parts[1:])
        if shared:
            continue
        for depth in (2, 3):
            if len(parts) <= depth:
                break
            key = lookup.get(tuple(parts[:depth]))
            if key:
                child = parts[depth] if len(parts) > depth + 1 else None
                buckets[key].setdefault(child, Group()).add(size, last, parts[depth+1:])
                if key == 'staging' and child:
                    for prefix, known in STAGE_PARTS.items():
                        if child.startswith(prefix):
                            component = parts[depth+1]
                            if prefix == 'standard205-' and component == 'target':
                                targets[child] = targets.get(child, 0) + size
                            label = component if component in known else 'other'
                            group = components.setdefault(prefix + '*', {})
                            group[label] = group.get(label, 0) + size
                break
    if shared:
        buckets = {prefix + '*': {name: g for name, g in overall.items()
                                  if name and name.startswith(prefix)}
                   for prefix in ('standard205-', 'operator-', 'service204-')}
    if not shared and area in (None, 'staging'):
        for prefix in ('operator-', 'standard205-'):
            buckets['staging/' + prefix + '*'] = {
                name: group for name, group in buckets['staging'].items() if name and name.startswith(prefix)}
    result = dict(schema=1, asOfUtc=as_of.isoformat(), deletionAuthorized=False,
                files=sum(g.files for g in overall.values()), logicalBytes=sum(g.size for g in overall.values()),
                futureRows=future, areas={
                    k: summarize(v, as_of, top if area else 0)
                    for k, v in {'root': overall, **buckets}.items() if not area or area == k or k.startswith(area + '/')})
    if match_shared is not None:
        result['sharedComparison'] = match_deliveries(buckets['staging'], match_shared)
    if components and area in (None, 'staging'):
        result['stagingComponentBytes'] = components
        # Age the enclosing attempt, even when its target is older.
        stage = buckets['staging']
        old = [size for name, size in targets.items() if stage[name].marker() == 'noneSeen'
               and (as_of - stage[name].last).days >= 7]
        result['standard205Targets'] = dict(runs=len(targets), bytes=sum(targets.values()),
                                            olderRunsWithoutKeep7d=len(old), targetBytesInThoseRuns=sum(old))
    return result


def audit(path, as_of=None, area=None, top=0, match_shared=None):
    before = path.stat()
    as_of = as_of or datetime.fromtimestamp(before.st_mtime, timezone.utc)
    result = aggregate(csv_rows(path, before), as_of, area, top, match_shared=match_shared)
    if not result['files']:
        raise ValueError('empty inventory')
    return result


def scan_tree(root, as_of=None, area=None, top=0, shared=False):
    if shared and area not in (None, 'root'):
        raise ValueError('shared supports only --area root')
    start = time.monotonic()
    scan = dict(errors=0, skipped=0, directoriesVisited=0,
                zone='shared' if shared else 'installation',
                ageBasis='creationOrWrite' if os.name == 'nt' else 'write')
    result = aggregate(live_rows(root, scan), as_of or datetime.now(timezone.utc), area, top, shared)
    scan['elapsedMs'] = round((time.monotonic() - start) * 1000)
    scan['partial'] = bool(scan['errors'] or scan['skipped'])
    if scan['partial']:
        # Missing files can include a pin or a more recent write.
        for group in result['areas'].values():
            group.pop('olderWithoutObservedKeep', None)
        result.pop('standard205Targets', None)
    result['scan'] = scan
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument('csv', nargs='?', type=Path)
    source.add_argument('--scan', type=Path, help='installation root, metadata only')
    source.add_argument('--shared', type=Path, help='WinBridge transfer root, metadata only')
    parser.add_argument('--match-shared', type=Path, help='compare CSV staging names with shared deliveries')
    parser.add_argument('--as-of', type=timestamp, help='UTC snapshot time ending in Z (default CSV mtime)')
    parser.add_argument('--area', choices=['root', *AREAS], help='include largest child directories')
    parser.add_argument('--top', type=int, choices=range(21), default=5)
    args = parser.parse_args()
    if args.match_shared and (not args.csv or args.area not in (None, 'staging')):
        parser.error('--match-shared needs an installation CSV and optionally --area staging')
    try:
        if args.csv:
            result = audit(args.csv, args.as_of, args.area, args.top, args.match_shared)
        else:
            result = scan_tree(args.scan or args.shared, args.as_of, args.area, args.top, bool(args.shared))
        print(json.dumps(result, separators=(',', ':')))
        if result.get('scan', {}).get('partial'):
            sys.exit(2)
    except (OSError, csv.Error, ValueError) as exc:
        sys.exit(f'storage audit failed: {exc}')


if __name__ == '__main__':
    main()
