"""Bounded local storage summary and a disposable Debian scenario."""
from datetime import datetime
from pathlib import Path
from tempfile import TemporaryDirectory

import storage_growth as growth
import storage_inbox
import storage_owners as ledger

from . import ROOT
from .common import encode, require


def summary(root, agent):
    ledger.agent(agent)
    queue = storage_inbox.local_queues(root, agent, top=0, brief=True)
    pending = {k: queue[k]['pending'] for k in ('scratch', 'registry', 'transfers') if k in queue}
    result = dict(agent=agent, deletionAuthorized=False, pending=pending,
                  problems=queue['problems'], nextChecks=[])
    checks = result['nextChecks']
    if any(pending.values()) or queue['problems']:
        checks.append('inbox')
    notices = []
    try:
        with ledger.locked(False, False, root=root, namespace=ledger.GROWTH, nonblocking=True) as fd:
            notices = growth.read_notices(fd, agent)
            saved = growth.read_cache(fd, agent)
        status = growth.freshness(saved, 24)
    except (OSError, ValueError, TypeError, KeyError, AttributeError, RecursionError, OverflowError):
        result['problems']['shared'] = 'unavailable'
        checks.append('inspect-cache')
    else:
        result['shared'] = status
        notice = next((r for r in notices if r['zone'] == 'shared'), None)
        if saved and saved.get('notice') and (
                not notice or datetime.fromisoformat(notice['asOfUtc']) < datetime.fromisoformat(status['asOfUtc'])):
            checks.append('restore-notice')
        if status['due']:
            checks.append('check-shared')
        if status.get('repeatedGrowth'):
            checks.append('trends')
    for row in notices:
        zone = row['zone']
        result.setdefault('notices', {})[zone] = {
            k: row[k] for k in ('asOfUtc', 'stale', 'newUnregistered', 'growingGroups', 'growthBytes')}
        result['notices'][zone]['asOfUtc'] = datetime.fromisoformat(row['asOfUtc']).isoformat()
        if row['stale'] or row['newUnregistered'] or row['growingGroups']:
            current = result.get('shared', {})
            same = (zone == 'shared' and not current.get('baseline', True)
                    and row['asOfUtc'] == current['asOfUtc']
                    and row['previousUtc'] == saved['previous']['asOfUtc'])
            checks.append('last-growth' if same else zone + '-notice')
    return result


def selftest():
    """Exercise real scans, cache reads, isolation and rejection, using only new files."""
    with TemporaryDirectory(prefix='wb-storage-', dir='/tmp') as folder:
        root = Path(folder) / 'repo'
        root.mkdir()
        shared = Path(folder) / 'shared'
        target = shared / 'growing'
        target.mkdir(parents=True)
        payload = target / 'data'
        payload.write_bytes(b'x')
        first = growth.check_shared(root, '203', shared, 24, 0, 100)
        require(first['refreshed'] and first['baseline'], 'baseline-failed')
        for size in (11, 31):
            payload.write_bytes(b'x' * size)
            if size == 31:
                (shared / 'new').mkdir()
                (shared / 'new' / 'data').write_bytes(b'abc')
            growth.refresh_shared(root, '203', shared, 0, 100)
        saved = growth.local_shared(root, '203')
        trend = growth.trend_report(saved, 2, 1, 1)
        require(trend['matching'] == 1 and trend['growthBytes'] == 30, 'trend-failed')
        link = shared / 'link'
        link.symlink_to(payload)
        try:
            growth.refresh_shared(root, '203', shared, 0, 100)
        except ValueError as exc:
            require('partial' in str(exc), 'unexpected-refresh-error')
        else:
            require(False, 'partial-scan-accepted')
        require(saved == growth.local_shared(root, '203'), 'baseline-changed')
        shared.rename(Path(folder) / 'offline')
        require(not growth.check_shared(root, '203', shared, 24, 0, 100)['refreshed'], 'cache-miss')
        result = summary(root, '203')
        require(result['notices']['shared']['newUnregistered'] == 1 and
                result['nextChecks'] == ['trends', 'last-growth'], 'summary-mismatch')
        require(summary(root, '205')['shared']['reason'] == 'missing', 'agent-scope-mismatch')
        return dict(deletionAuthorized=False, passed=True, snapshots=3, growthBytes=30,
                    newUnregistered=1, partialRejected=True, offlineRead=True, agentsIsolated=True,
                    summaryBytes=len(encode(result).encode()))


def run(args):
    return selftest() if args.selftest else summary(ROOT, args.agent)
