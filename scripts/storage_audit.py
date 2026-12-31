"""Summarize a Windows installation inventory without opening any listed path."""
import argparse
import csv
from dataclasses import dataclass
from datetime import datetime, timezone
import json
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


def audit(path, as_of=None, area=None, top=0):
    stat = path.stat()
    as_of = as_of or datetime.fromtimestamp(stat.st_mtime, timezone.utc)
    buckets = {key: {} for key in AREAS}
    overall = {}
    future = 0
    lookup = {tuple(prefix.split('/')): key for key, prefix in AREAS.items()}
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
            future += last > as_of
            key = parts[0] if len(parts) > 1 else None
            overall.setdefault(key, Group()).add(size, last, parts[1:])
            for depth in (2, 3):
                if len(parts) <= depth:
                    break
                key = lookup.get(tuple(parts[:depth]))
                if key:
                    child = parts[depth] if len(parts) > depth + 1 else None
                    buckets[key].setdefault(child, Group()).add(size, last, parts[depth+1:])
                    break
    if not overall:
        raise ValueError('empty inventory')
    after = path.stat()
    if (stat.st_size, stat.st_mtime_ns, stat.st_ino) != (after.st_size, after.st_mtime_ns, after.st_ino):
        raise ValueError('inventory changed during analysis')
    if area in (None, 'staging'):
        for prefix in ('operator-', 'standard205-'):
            buckets['staging/' + prefix + '*'] = {
                name: group for name, group in buckets['staging'].items() if name and name.startswith(prefix)}
    return dict(schema=1, asOfUtc=as_of.isoformat(), deletionAuthorized=False,
                files=sum(g.files for g in overall.values()), logicalBytes=sum(g.size for g in overall.values()),
                futureRows=future, areas={
                    k: summarize(v, as_of, top if area else 0)
                    for k, v in {'root': overall, **buckets}.items() if not area or area == k or k.startswith(area + '/')})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('csv', type=Path)
    parser.add_argument('--as-of', type=timestamp, help='UTC snapshot time ending in Z (default CSV mtime)')
    parser.add_argument('--area', choices=['root', *AREAS], help='include largest child directories')
    parser.add_argument('--top', type=int, choices=range(21), default=5)
    args = parser.parse_args()
    try:
        print(json.dumps(audit(args.csv, args.as_of, args.area, args.top), separators=(',', ':')))
    except (OSError, csv.Error, ValueError) as exc:
        sys.exit(f'storage audit failed: {exc}')


if __name__ == '__main__':
    main()
