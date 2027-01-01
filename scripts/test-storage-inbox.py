"""Exercise local reminders in disposable checkouts only."""
from contextlib import redirect_stdout
import fcntl
import io
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import patch

import agent_tmp as tmp
import storage_inbox as inbox
import storage_growth as snapshots
import storage_owners as ledger
from wb_diag import brief, storage


class Inbox(unittest.TestCase):
    def setUp(self):
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.enterContext(patch.object(tmp, 'ROOT', self.root))
        self.enterContext(patch.object(ledger, 'ROOT', self.root))
        self.clock = self.enterContext(patch.object(tmp.time, 'time_ns', return_value=time.time_ns() + 10**10))

    def cli(self, *args):
        with redirect_stdout(io.StringIO()) as output:
            tmp.main(['--agent', '203', *args])
        return json.loads(output.getvalue())

    def test_profile_deadline_and_hold_preserves_purpose(self):
        work = tmp.allocate('203', 'diagnostic', 'repro')
        key = work.parent.name
        self.cli('release', key)
        self.cli('hold', key)
        self.cli('release', key)
        self.clock.return_value += 14 * tmp.DAY - 1
        self.assertEqual(self.cli('sweep', '--apply')['counts'], {'waiting': 1})
        self.assertEqual(inbox.reminder(self.root, '203'), '')
        self.clock.return_value += 1
        with patch.object(tmp, 'inventory', side_effect=AssertionError):
            report = inbox.inbox(self.root, '203')
        row = report['scratch']['rows'][0]
        self.assertEqual((row['purpose'], row['profile'], row['status']), ('repro', 'diagnostic', 'verify'))
        self.assertTrue(work.exists())
        self.assertEqual(self.cli('sweep', '--apply')['counts'], {'deleted': 1})

    def test_invalid_and_old_record(self):
        work = tmp.allocate('203', 'inventory', 'check')
        self.cli('release', work.parent.name)
        file = work.parent / tmp.RECORD
        record = json.loads(file.read_text())
        record['days'] = 1
        file.write_text(json.dumps(record))
        self.clock.return_value += 7 * tmp.DAY
        self.assertEqual(self.cli('sweep', '--apply')['counts'], {'invalid': 1})
        self.assertEqual(inbox.inbox(self.root, '203')['scratch']['counts'], {'invalid': 1})
        file.write_text(json.dumps([record['owner'], record['updated'], record['snapshot']]))
        self.assertEqual(self.cli('sweep')['counts'], {'eligible': 1})
        self.assertEqual(inbox.inbox(self.root, '203')['scratch']['rows'][0]['purpose'], 'legacy')

    def test_delta_rechecks_without_showing_paths(self):
        for path, _, _ in [*brief.SECTIONS, ('docs/agents/203.md', None, 0)]:
            dest = self.root / path
            dest.parent.mkdir(exist_ok=True, parents=True)
            shutil.copy(brief.ROOT / path, dest)
        with patch.object(brief, 'ROOT', self.root), patch.object(brief, 'git_brief', return_value=('offline', {})):
            full = brief.render('203', compact=True)
            self.assertFalse((self.root / '.winbridge').exists())
            token = full.splitlines()[-1].split()[1]
            tmp.allocate('203', 'scratch', 'hidden-label')
            tmp.allocate('205', 'scratch', 'other')
            self.clock.return_value += tmp.WEEK
            delta = brief.render('203', after=token, compact=True)
            self.assertIn('временные 1', delta)
            self.assertNotIn('hidden-label', delta)
            self.assertEqual(delta.splitlines()[-1].split()[1], token)
            self.assertNotIn('storage_inbox', brief.render())

    def test_busy_oversized_or_malformed_do_not_block(self):
        work = tmp.allocate('203', 'scratch', 'test')
        base = work.parent.parent
        with tmp.directory(None, base) as fd:
            fcntl.flock(fd, fcntl.LOCK_EX)
            self.assertIn('busy', inbox.reminder(self.root, '203'))
        (base / 'unknown').mkdir()
        with patch.object(inbox, 'BRIEF_LIMIT', 1):
            self.assertIn('limit', inbox.reminder(self.root, '203'))
        self.assertEqual(inbox.inbox(self.root, '203')['scratch']['pending'], 1)
        with ledger.locked(True, True) as fd:
            self.assertIn('busy', inbox.reminder(self.root, '203'))
        (self.root / '.winbridge' / ledger.LEDGER / 'broken').touch()
        self.assertIn('unavailable', inbox.reminder(self.root, '203'))

    def test_offers_and_due_counted_once(self):
        tree = self.root / 'shared' / 'delivery'
        tree.mkdir(parents=True)
        (tree / 'x').write_text('test')
        data = ledger.review.snapshot('shared', tree.parent)
        index = self.root / 'inventory'
        index.write_text(json.dumps(data))
        r = ledger.run(ledger.parse(['register', '--agent', '203', '--index', str(index),
                                     '--path', 'delivery', '--purpose', 'x', '--condition', 'y']))
        self.assertEqual(inbox.reminder(self.root, '203'), '')
        ledger.run(ledger.parse(['offer', r['id'], '--revision', '1', '--agent', '203', '--to', '205']))
        with patch.object(ledger, 'now', return_value=ledger.now()+ledger.timedelta(days=9)):
            for agent in ('203', '205'):
                data = inbox.inbox(self.root, agent)['registry']
                self.assertEqual((data['pending'], data['due'], data['offers']), (1, 1, 1))
            self.assertEqual(inbox.reminder(self.root, '204'), '')

    def test_legacy_excludes_managed_and_skips_links(self):
        tmp.allocate('203', 'scratch', 'skip')
        state = self.root / '.winbridge'
        for name in ('controller-runtime-updates', 'unmarked', 'worktree', 'linked'):
            (state / name).mkdir()
        (state / 'unmarked/data').write_bytes(b'abc')
        (state / 'worktree/.git').touch()
        (state / 'linked/link').symlink_to(self.root)
        self.clock.return_value += 8 * tmp.DAY
        docs = self.root / 'docs'
        docs.mkdir()
        (docs / 'source.md').write_text('See .winbridge/archived-run/receipt')
        for args in (['init', '-q'], ['add', 'docs'],
                     ['-c', 'user.name=fixture', '-c', 'user.email=test@example.org', 'commit', '-qm', 'docs']):
            subprocess.run(['git', *args], cwd=self.root, check=True)
        (state / 'archived-run').mkdir()
        r = inbox.legacy(self.root, 1)
        self.assertEqual(r['documented'], 1)
        self.assertEqual(r['directories'], 5)
        self.assertEqual(r['categories']['review']['bytes'], 3)
        self.assertEqual(r['categories']['protected']['groups'], 3)
        self.assertEqual(r['skippedByType'], {'link': 1})
        self.assertFalse(r['deletionAuthorized'])

    def growth_pair(self):
        tree = self.root / 'shared'
        (tree / 'old').mkdir(parents=True)
        (tree / 'old/x').write_bytes(b'a' * 40)
        (tree / 'larger').mkdir()
        (tree / 'larger/x').write_bytes(b'a')
        old, new = self.root / 'old.json', self.root / 'new.json'
        old.write_text(json.dumps(ledger.review.snapshot('shared', tree)))
        (tree / 'old/x').unlink()
        (tree / 'larger/x').write_bytes(b'x' * 11)
        (tree / 'private-name').mkdir()
        (tree / 'private-name/.keep').touch()
        (tree / 'private-name/state.json').write_bytes(b'{}')
        new.write_text(json.dumps(ledger.review.snapshot('shared', tree)))
        return old, new

    def test_growth_separates_shrinkage_and_registration(self):
        old, new = self.growth_pair()
        report = snapshots.growth(self.root, old, new, 1, 10)
        self.assertEqual(report['netBytes'], -28)
        self.assertEqual(report['growthBytes'], 12)
        self.assertEqual(report['newUnregistered'], 1)
        self.assertEqual(report['growingGroups'], 1)
        self.assertEqual(report['matching'], 2)
        self.assertEqual(report['rows'][0]['path'], 'larger')
        self.assertFalse((self.root / '.winbridge').exists())
        item = snapshots.growth(self.root, old, new, 1, 10, True)['rows'][0]
        self.assertEqual(snapshots.growth(self.root, old, new, 1, 10, offset=1)['rows'], [item])
        self.assertTrue(item['containsState'])
        self.assertEqual(item['marker'], 'direct')
        ledger.run(ledger.parse(['register', '--agent', '205', '--index', str(new),
                                 '--path', 'private-name', '--purpose', 'x', '--condition', 'y']))
        self.assertEqual(snapshots.growth(self.root, old, new, 0, 10)['newUnregistered'], 0)
        with self.assertRaises(ValueError):
            snapshots.growth(self.root, new, old, 1, 1)
        data = json.loads(new.read_text())
        data['scan']['errors'] = 1
        new.write_text(json.dumps(data))
        with self.assertRaises(ValueError):
            snapshots.growth(self.root, old, new, 1, 1)

    def test_notices_scoped_atomic_bounded_and_expiring(self):
        from datetime import timedelta
        old, new = self.growth_pair()
        report = snapshots.growth(self.root, old, new, 5, 10)
        self.assertTrue(snapshots.publish_growth(self.root, '203', report))
        self.assertFalse(snapshots.publish_growth(self.root, '203', report))
        with self.assertRaises(ValueError):
            snapshots.publish_growth(self.root, '203', dict(report, thresholdBytes=5))
        old.unlink()
        new.unlink()
        folder = self.root / '.winbridge' / ledger.GROWTH
        path = folder / '203-shared.json'
        self.assertNotIn('private-name', path.read_text())
        self.assertEqual(inbox.reminder(self.root, '205'), '')
        self.assertIn('без регистрации +1', inbox.reminder(self.root, '203'))
        with patch.object(ledger, 'now', return_value=ledger.now() + timedelta(days=8)):
            self.assertIn('обновить замер', inbox.reminder(self.root, '203'))
        with ledger.locked(True, True, namespace=ledger.GROWTH):
            self.assertIn('growth', inbox.inbox(self.root, '203')['problems'])
        path.unlink()
        path.symlink_to(self.root / 'absent')
        self.assertIn('growth', inbox.inbox(self.root, '203')['problems'])
        self.assertFalse((self.root / 'absent').exists())

    def test_due_check_skips_fresh_shared_and_respects_scan_lock(self):
        from datetime import timedelta
        shared = Path(self.enterContext(tempfile.TemporaryDirectory()))
        (shared / 'group').mkdir()
        (shared / 'group/file').write_bytes(b'data')
        def check():
            return snapshots.check_shared(self.root, '203', shared, 24, 1, 10)
        self.assertTrue(snapshots.freshness(None, 24)['due'])
        with snapshots.scan_lock(self.root, '203'):
            with self.assertRaises(BlockingIOError):
                check()
            with snapshots.scan_lock(self.root, '205'):
                self.assertEqual(inbox.reminder(self.root, '203'), '')
        result = check()
        self.assertTrue(result['refreshed'])
        self.assertTrue(result['baseline'])
        stamp = inbox.datetime.fromisoformat(result['asOfUtc'])
        with patch.object(ledger.review, 'snapshot', side_effect=AssertionError):
            with patch.object(ledger, 'now', return_value=stamp + timedelta(hours=24, seconds=-1)):
                self.assertFalse(check()['refreshed'])
            with patch.object(ledger, 'now', return_value=stamp - timedelta(seconds=1)):
                with self.assertRaisesRegex(ValueError, 'future'):
                    check()
            with self.assertRaisesRegex(ValueError, 'different shared path'):
                snapshots.check_shared(self.root, '203', shared / 'group', 24, 1, 10)
        with patch.object(ledger, 'now', return_value=stamp + timedelta(hours=24)):
            result = check()
            self.assertEqual(result['trigger'], 'expired')
            self.assertTrue(result['refreshed'])
        self.assertIsNone(snapshots.local_shared(self.root, '205'))

    def test_trends_stop_on_flat_shrinking_absent_and_reset(self):
        shared = Path(self.enterContext(tempfile.TemporaryDirectory()))
        for group in ('a', 'b'):
            (shared / group).mkdir()
        def measure(a, b):
            for name, length in [('a', a), ('b', b)]:
                path = shared / name / 'x'
                if length is not None:
                    path.write_bytes(b'a' * length)
                else:
                    path.unlink()
            snapshots.refresh_shared(self.root, '203', shared, 0, 100)
            return snapshots.local_shared(self.root, '203')
        measure(10, 10)
        once = measure(11, 12)
        self.assertEqual(snapshots.trend_report(once, 2, 1, 5)['matching'], 0)
        self.assertFalse(snapshots.trend_report(once, 2, 1, 5)['enoughHistory'])
        twice = measure(13, 15)
        report = snapshots.trend_report(twice, 2, 1, 1)
        self.assertEqual(report['matching'], 2)
        self.assertEqual(report['growthBytes'], 8)
        self.assertTrue(report['enoughHistory'])
        self.assertEqual(report['observedIntervals'], 2)
        self.assertEqual(report['rows'][0]['path'], 'b')
        self.assertEqual(snapshots.trend_report(twice, 2, 4, 0)['matching'], 1)
        self.assertEqual(snapshots.trend_report(twice, 2, 1, 1, 1)['rows'][0]['path'], 'a')
        self.assertEqual(snapshots.trend_report(twice, 3, 1, 1)['matching'], 0)
        self.assertEqual(measure(13, 14)['streaks'], {})
        measure(15, 16)
        self.assertNotIn('a', measure(None, 17)['streaks'])
        final = measure(30, 18)
        self.assertNotIn('a', final['streaks'])
        self.assertEqual(snapshots.trend_report(final, 3, 1, 1)['matching'], 1)
        snapshots.refresh_shared(self.root, '203', shared, 0, 100, reset=True)
        self.assertEqual(snapshots.trend_report(snapshots.local_shared(self.root, '203'), 2, 1, 1)['matching'], 0)

    def test_failed_due_check_keeps_local_inbox(self):
        with patch.object(sys, 'argv', ['storage_inbox', '--agent', '203', '--check-shared',
                                       str(self.root / 'missing')]), redirect_stdout(io.StringIO()) as out:
            with self.assertRaises(SystemExit) as result:
                inbox.main()
        self.assertEqual(result.exception.code, 2)
        data = json.loads(out.getvalue())
        self.assertIn('shared', data['problems'])
        self.assertEqual(data['scratch']['pending'], 0)
        self.assertFalse(data['deletionAuthorized'])

    def test_refresh_rolls_two_snapshots_and_reads_last_without_shared(self):
        shared = Path(self.enterContext(tempfile.TemporaryDirectory()))
        (shared / 'first').write_bytes(b'a')
        refresh = lambda: snapshots.refresh_shared(self.root, '203', shared, 5, 10)
        self.assertTrue(refresh()['baseline'])
        self.assertEqual(inbox.reminder(self.root, '203'), '')
        for name in ('second', 'third'):
            (shared / name).mkdir()
            (shared / name / 'sample').write_bytes(b'content')
            result = refresh()
            self.assertEqual(result['newUnregistered'], 1)
            self.assertEqual(result['rows'][0]['path'], name)
        with patch.object(ledger.review, 'snapshot', side_effect=AssertionError):
            result = snapshots.refresh_shared(self.root, '203', None, 5, 10)
            self.assertEqual(result['rows'][0]['path'], 'third')
            with self.assertRaises(ValueError):
                snapshots.refresh_shared(self.root, '205', None, 5, 10)
        with patch.object(snapshots, 'read_cache', side_effect=AssertionError):
            self.assertIn('без регистрации +1', inbox.reminder(self.root, '203'))
        folder = self.root / '.winbridge' / ledger.GROWTH
        self.assertEqual(len(list(folder.iterdir())), 2)

    def test_notice_recovery_after_interrupted_write(self):
        shared = Path(self.enterContext(tempfile.TemporaryDirectory()))
        (shared / 'a').write_bytes(b'start')
        snapshots.refresh_shared(self.root, '203', shared, 1, 3)
        (shared / 'a').write_bytes(b'new data')
        with patch.object(snapshots, 'write_notice', side_effect=OSError('interrupted')):
            with self.assertRaises(OSError):
                snapshots.refresh_shared(self.root, '203', shared, 1, 3)
        with patch.object(ledger.review, 'snapshot', side_effect=AssertionError):
            report = snapshots.restore_notice(self.root, '203')
            self.assertTrue(report['updated'])
            self.assertEqual(report['growingGroups'], 1)
            self.assertFalse(snapshots.restore_notice(self.root, '203')['updated'])
        self.assertIn('достигли порога 1', inbox.reminder(self.root, '203'))

    def test_bad_refresh_preserves_baseline(self):
        shared = Path(self.enterContext(tempfile.TemporaryDirectory()))
        other = Path(self.enterContext(tempfile.TemporaryDirectory()))
        (shared / 'a').touch()
        (other / 'b').touch()
        def refresh(path, reset=False):
            return snapshots.refresh_shared(self.root, '203', path, 5, 10, reset=reset)
        refresh(shared)
        cache = self.root / '.winbridge' / ledger.GROWTH / '203-shared-index.json'
        previous = cache.read_bytes()
        with self.assertRaisesRegex(ValueError, 'root changed'):
            refresh(other)
        (shared / 'link').symlink_to(other)
        with self.assertRaisesRegex(ValueError, 'partial'):
            refresh(shared)
        (shared / 'link').unlink()
        with patch.object(inbox.os, 'replace', side_effect=OSError('no space')):
            with self.assertRaises(OSError):
                refresh(shared)
        with patch.object(snapshots, 'CACHE_LIMIT', 1):
            with self.assertRaises(ValueError):
                refresh(shared)
        self.assertEqual(previous, cache.read_bytes())
        self.assertTrue(refresh(other, True)['baseline'])
        with self.assertRaises(ValueError):
            refresh(self.root)
        cache.unlink()
        cache.symlink_to(other / 'b')
        with self.assertRaises(OSError):
            refresh(other)
        self.assertEqual((other / 'b').stat().st_size, 0)

    def test_controller_live_socket_fd_and_protection(self):
        import socket
        folder = self.root / 'wbmc-ab12_345'
        folder.mkdir(mode=0o700)
        config = folder / 'controller.json'
        config.write_bytes(b'opaque')
        (self.root / 'wbmc-unrelated').mkdir()
        def inspect():
            report = inbox.controller_inventory(self.root, 1)
            self.assertEqual(report['groups'], 1)
            self.assertFalse(report['deletionAuthorized'])
            return report['largest'][0]
        with config.open('rb'), socket.socket(socket.AF_UNIX) as sock:
            sock.bind(str(folder / 'controller-demo.sock'))
            row = inspect()
            self.assertEqual(row['status'], 'referenced')
            self.assertIn('fd', row['signals'])
            self.assertIn('unix', row['signals'])
        with patch.object(inbox, 'controller_references', return_value=({}, 0)):
            self.assertEqual(inspect()['status'], 'protected')
            (folder / 'controller-demo.sock').unlink()
            self.clock.return_value += tmp.WEEK
            self.assertEqual(inspect()['status'], 'review')
            (folder / 'journal.sqlite-wal').touch()
            self.assertEqual(inspect()['status'], 'protected')
            (folder / 'link').symlink_to(config)
            self.assertEqual(inspect()['status'], 'incomplete')

    def test_producers_static_only(self):
        scripts = self.root / 'scripts'
        scripts.mkdir()
        (scripts / 'producer.py').write_text("raise AssertionError()\nimport tempfile\ntempfile.mkdtemp()\n")
        (scripts / 'bad.py').write_text('not valid (')
        subprocess.run(['git', 'init', '-q'], cwd=self.root, check=True)
        subprocess.run(['git', 'add', 'scripts'], cwd=self.root, check=True)
        (scripts / 'ignored.py').write_text('tempfile.mkdtemp()')
        result = inbox.producers(self.root, 5)
        self.assertEqual(result['skipped'], 1)
        self.assertEqual(result['matching'], 1)
        self.assertEqual(result['rows'][0]['line'], 3)
        self.assertFalse(result['rows'][0]['cleanupInFile'])
        self.assertEqual(inbox.producers(self.root, 0, 'mkdir')['matching'], 0)

    def test_storage_cli_isolated_selftest_and_no_cache(self):
        command = [sys.executable, '-B', str(Path(__file__).with_name('wb.py')), 'storage']
        result = json.loads(subprocess.check_output([*command, '--selftest']))
        self.assertTrue(result['passed'] and result['agentsIsolated'] and result['partialRejected'])
        self.assertEqual(result['growthBytes'], 30)
        self.assertLess(result['summaryBytes'], 1024)
        result = storage.summary(self.root, '203')
        self.assertEqual(result['nextChecks'], ['check-shared'])
        self.assertFalse((self.root / '.winbridge').exists())

    def test_storage_summary_conflicting_identity_and_notice_recovery(self):
        shared = Path(self.enterContext(tempfile.TemporaryDirectory()))
        target = shared / 'secret-label'
        target.mkdir()
        (target / 'data').write_bytes(b'first')
        snapshots.refresh_shared(self.root, '203', shared, 1, 1)
        (target / 'data').write_bytes(b'longer')
        with patch.object(snapshots, 'write_notice', side_effect=OSError):
            with self.assertRaises(OSError):
                snapshots.refresh_shared(self.root, '203', shared, 1, 1)
        self.assertEqual(storage.summary(self.root, '203')['nextChecks'], ['restore-notice'])
        snapshots.restore_notice(self.root, '203')
        result = storage.summary(self.root, '203')
        self.assertEqual(result['nextChecks'], ['last-growth'])
        self.assertNotIn('secret-label', json.dumps(result))
        file = self.root / '.winbridge' / ledger.GROWTH / '203-shared-index.json'
        saved = json.loads(file.read_text())
        saved['previous']['scan']['rootId'][1] += 1
        file.write_text(json.dumps(saved))
        result = storage.summary(self.root, '203')
        self.assertIn('inspect-cache', result['nextChecks'])
        self.assertEqual(result['problems']['shared'], 'unavailable')
        self.assertEqual(result['pending']['scratch'], 0)

    def test_managed_snapshot_roundtrip(self):
        scripts = self.root / 'scripts'
        scripts.mkdir()
        for name in ('agent_tmp.py', 'storage_review.py', 'storage_audit.py'):
            shutil.copy(Path(__file__).parent / name, scripts)
        cmd = [sys.executable, '-B', str(scripts / 'storage_review.py')]
        source = self.root / 'shared'
        source.mkdir()
        (source / 'a').write_bytes(b'data')
        created = json.loads(subprocess.check_output([*cmd, '--shared', str(source), '--scratch-agent', '203']))
        managed = created.pop('scratch')
        self.assertEqual(json.loads(subprocess.check_output([*cmd, '--index', managed['index']])), created)
        row = inbox.inbox(self.root, '203')['scratch']['rows'][0]
        self.assertEqual((managed['id'], row['status'], row['profile']), (row['id'], 'held', 'inventory'))
        self.assertNotEqual(subprocess.run([*cmd, '--scan', str(self.root), '--scratch-agent', '203'],
                                           capture_output=True).returncode, 0)


if __name__ == '__main__':
    unittest.main()
