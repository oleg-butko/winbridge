"""Exercise the advisory ledger only in disposable repositories."""
from datetime import datetime, timedelta, timezone
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import storage_owners as ledger


class Owners(unittest.TestCase):
    def setUp(self):
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.enterContext(patch.object(ledger, 'ROOT', self.root))
        self.clock = self.enterContext(patch.object(ledger, 'now', return_value=datetime(2027, 1, 5, tzinfo=timezone.utc)))
        self.index = self.root / 'inventory.json'
        self.path = '.winbridge/updater/staging/example'
        self.snapshot()

    def snapshot(self, day=1, size=10, extra='', errors=0):
        csv = self.root / 'inventory.csv'
        csv.write_text('Path,Bytes,Created,Modified\n' + ''.join(
            f'{self.path}/{name},{size},2026-12-01T00:00:00Z,2026-12-01T00:00:00Z\n'
            for name in ['result'] + ([extra] if extra else [])))
        data = ledger.review.snapshot('csv', csv, datetime(2027, 1, day, tzinfo=timezone.utc))
        data['scan']['errors'] = errors
        self.index.write_text(json.dumps(data))

    def cli(self, *argv):
        return ledger.run(ledger.parse(list(map(str, argv))))

    def register(self):
        data = self.cli('register', '--agent', '203', '--index', self.index, '--purpose', 'test',
                        '--condition', 'verified run', '--path', self.path)
        self.key = data['id']
        return data

    def change(self, action, revision, *extra, actor='203'):
        return self.cli(action, self.key, '--revision', revision, '--agent', actor, *extra)

    def test_registration_due_and_unassigned(self):
        initial = self.cli('report', '--index', self.index, '--unregistered')
        self.assertEqual(initial['unregistered']['matching'], 1)
        self.assertFalse((self.root / '.winbridge').exists())
        self.register()
        with self.assertRaises(ValueError):
            self.register()
        self.assertEqual(self.cli('report', '--due')['total'], 0)
        self.clock.return_value += timedelta(days=7)
        r = self.cli('report', '--due', '--index', self.index)
        self.assertEqual(r['unregistered']['groups'], 0)
        self.assertEqual(r['rows'][0]['state'], 'active')
        self.assertEqual(r['counts']['due'], 1)
        self.change('renew', 1, '--days', 14, '--note', 'still in use')
        self.assertEqual(self.cli('report', '--due')['total'], 0)

    def test_two_step_transfer_preserves_pin_and_rejects_old_receipt(self):
        self.register()
        self.change('pin', 1, '--note', 'pending test')
        offer = self.change('offer', 2, '--to', '205')
        packet = self.root / 'offer.json'
        packet.write_text(json.dumps(offer))
        self.assertEqual(self.cli('report', '--agent', '205')['rows'][0]['owner'], '203')
        with self.assertRaises(ValueError):
            self.cli('ack', '--offer', packet, '--agent', '204')
        with patch.object(ledger, 'ROOT', self.root / 'absent-recipient-repo'):
            receipt = self.cli('ack', '--offer', packet, '--agent', '205')
        ack = self.root / 'ack.json'
        ack.write_text(json.dumps(receipt))
        with self.assertRaises(ValueError):
            self.change('unpin', 3, '--note', 'blocked')
        self.change('cancel', 3, '--note', 'retry')
        packet.write_text(json.dumps(self.change('offer', 4, '--to', '205')))
        with self.assertRaises(ValueError):
            self.change('accept', 5, '--receipt', ack)
        ack.write_text(json.dumps(self.cli('ack', '--offer', packet, '--agent', '205')))
        self.assertEqual(self.change('accept', 5, '--receipt', ack)['owner'], '205')
        with self.assertRaises(ValueError):
            self.change('unpin', 6, '--note', 'former owner')
        self.assertEqual(self.cli('report')['counts']['registryPins'], 1)
        self.change('unpin', 6, '--note', 'finished', actor='205')
        self.assertEqual(self.cli('history', self.key, '--top', 2)['total'], 7)

    def test_release_needs_fresh_matching_unprotected_index(self):
        self.register()
        def release(rev):
            return self.change('release', rev, '--index', self.index, '--note', 'verified')
        with self.assertRaises(ValueError):
            release(1)
        self.snapshot(2, 20)
        with self.assertRaises(ValueError):
            release(1)
        self.assertEqual(self.cli('report', '--index', self.index)['counts']['changed'], 1)
        self.change('refresh', 1, '--index', self.index, '--note', 'inspected')
        self.snapshot(3, 20)
        self.change('pin', 2, '--note', 'hold')
        with self.assertRaises(ValueError):
            release(3)
        self.change('unpin', 3, '--note', 'confirmed')
        self.assertEqual(release(4)['state'], 'released')
        self.clock.return_value += timedelta(days=8)
        self.assertEqual(self.cli('report', '--due')['rows'][0]['state'], 'released')
        self.change('reopen', 5, '--note', 'needed again')

    def test_physical_markers_and_state_survive_registry_edits(self):
        self.snapshot(errors=1)
        with self.assertRaises(ValueError):
            self.register()
        self.snapshot()
        self.register()
        for rev, name in enumerate(('.keep', 'nested/tasks.sqlite-wal'), 1):
            self.snapshot(2 * rev, extra=name)
            self.change('refresh', rev, '--index', self.index, '--note', 'changed')
            self.snapshot(2 * rev + 1, extra=name)
            with self.assertRaises(ValueError):
                self.change('release', rev+1, '--index', self.index, '--note', 'blocked')

    def test_concurrent_revision_only_one_wins(self):
        self.register()
        scripts = self.root / 'scripts'
        scripts.mkdir()
        for name in ('storage_owners.py', 'storage_review.py', 'storage_audit.py', 'agent_tmp.py'):
            shutil.copy(Path(__file__).parent / name, scripts)
        cmd = [sys.executable, '-B', str(scripts / 'storage_owners.py'), 'pin', self.key,
               '--revision', '1', '--agent', '203', '--note']
        processes = [subprocess.Popen(cmd + [note], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
                     for note in ('a', 'b')]
        results = [p.communicate(timeout=10) for p in processes]
        self.assertEqual(sorted(p.returncode for p in processes), [0, 1])
        self.assertIn(b'stale revision', b''.join(err for _, err in results))
        self.assertEqual(self.cli('history', self.key)['total'], 2)

    def test_separate_checkouts_exchange_cli_receipts(self):
        def install(name):
            scripts = self.root / name / 'scripts'
            scripts.mkdir(parents=True)
            for filename in ('agent_tmp.py', 'storage_review.py', 'storage_audit.py', 'storage_owners.py'):
                shutil.copy(Path(__file__).parent / filename, scripts)
            return [sys.executable, '-B', str(scripts / 'storage_owners.py')]

        owner = install('owner')
        peer = install('recipient')
        result = subprocess.check_output([*owner, 'register', '--agent', '203', '--index', str(self.index),
                                          '--path', self.path, '--purpose', 'test', '--condition', 'verified'])
        key = json.loads(result)['id']
        packet = self.root / 'offer.json'
        packet.write_bytes(subprocess.check_output([*owner, 'offer', key, '--agent', '203',
                                                    '--revision', '1', '--to', '205']))
        receipt = self.root / 'receipt.json'
        receipt.write_bytes(subprocess.check_output([*peer, 'ack', '--offer', str(packet), '--agent', '205']))
        self.assertFalse((self.root / 'recipient' / '.winbridge').exists())
        result = json.loads(subprocess.check_output([*owner, 'accept', key, '--agent', '203',
                                                     '--revision', '2', '--receipt', str(receipt)]))
        self.assertFalse(result['deletionAuthorized'])
        self.assertEqual(result['owner'], '205')
        self.assertEqual(result['revision'], 3)

    def test_missing_group_and_different_source(self):
        self.register()
        self.path = '.winbridge/updater/staging/other'
        self.snapshot(2)
        report = self.cli('report', '--index', self.index, '--unregistered', '--reason', 'staging')
        self.assertEqual(report['counts']['missing'], 1)
        self.assertEqual(report['unregistered']['matching'], 1)
        with self.assertRaises(ValueError):
            self.change('refresh', 1, '--index', self.index, '--note', 'inspected')
        data = json.loads(self.index.read_text())
        data['scan']['rootId'] = [1, 2]
        self.index.write_text(json.dumps(data))
        self.assertEqual(self.cli('report', '--index', self.index)['counts']['different-source'], 1)

    def test_broken_history_and_symlink(self):
        self.register()
        self.change('pin', 1, '--note', 'test')
        folder = self.root / '.winbridge' / ledger.LEDGER
        original = folder / (self.key+'-1.json')
        original.unlink()
        with self.assertRaises(ValueError):
            self.cli('report')
        original.symlink_to(self.index)
        with self.assertRaises(OSError):
            self.cli('report')

    def test_pin_review_keeps_registry_reason_separate(self):
        self.snapshot(extra='.keep')
        def report(*args):
            return self.cli('pins', '--index', self.index, *args)
        self.assertEqual(report()['counts'], {'unregistered': 1})
        self.assertFalse((self.root / '.winbridge').exists())
        self.register()
        self.assertEqual(report()['counts'], {'needs-reason': 1})
        self.change('pin', 1, '--note', 'recovery-123')
        item = report('--area', 'staging', '--marker', 'direct')['rows'][0]
        self.assertEqual(item['registryReason'], 'recovery-123')
        self.assertEqual(item['status'], 'documented')
        self.assertEqual(item['condition'], 'verified run')
        self.assertEqual(report('--status', 'unregistered')['matching'], 0)
        self.assertEqual(report('--offset', '1')['rows'], [])
        self.snapshot(day=2, extra='nested/.keep')
        result = report('--top', '0')
        self.assertEqual(result['counts'], {'changed': 1})
        self.assertEqual(result['markers'], {'nested': 1})
        self.assertEqual(result['rows'], [])
        self.snapshot(day=3)
        self.assertEqual(report()['groups'], 0)
        self.snapshot(day=4, extra='.keep', errors=1)
        with self.assertRaises(ValueError):
            report()

    def test_overview_compares_only_compatible_complete_snapshots(self):
        folder = self.root / 'shared'
        folder.mkdir()
        file = folder / 'zip'
        file.write_bytes(b'first')
        old = self.root / 'before.json'
        current = self.root / 'after.json'
        old.write_text(json.dumps(ledger.review.snapshot('shared', folder)))
        file.write_bytes(b'next version')
        data = ledger.review.snapshot('shared', folder)
        current.write_text(json.dumps(data))
        self.snapshot(extra='.keep')
        args = ['overview', '--agent', '203', '--installation', self.index, '--shared', current]
        result = self.cli(*args, '--previous-shared', old)
        self.assertFalse(result['partial'])
        self.assertEqual(result['shared']['delta']['logicalBytesDelta'], 7)
        self.assertEqual(result['installation']['pinnedGroupBytes'], 20)
        self.assertGreater(result['debian']['availableBytes'], 0)
        self.assertFalse((self.root / '.winbridge').exists())
        with self.assertRaisesRegex(ValueError, 'wrong storage zone'):
            self.cli(*args, '--shared', self.index)
        data['scan']['rootId'][1] += 1
        current.write_text(json.dumps(data))
        with self.assertRaisesRegex(ValueError, 'incompatible'):
            self.cli(*args, '--previous-shared', old)
        data['scan']['rootId'][1] -= 1
        data['scan']['errors'] = 1
        current.write_text(json.dumps(data))
        self.assertTrue(self.cli(*args)['partial'])
        with self.assertRaisesRegex(ValueError, 'partial'):
            self.cli(*args, '--previous-shared', old)

    def test_receipts_distinguish_new_pins_existing_references_and_removal(self):
        base = 'K:/project/.winbridge/updater/archives/'
        repair = dict(kind='winbridge_offline_repair_applied', recovery=base+'test-91',
                      history=base+'history-3', createdKeepMarkers=[base+'test-91/.keep'])
        file = self.root / 'repair.json'
        file.write_text(json.dumps(repair))
        retention = self.root / 'retention.json'
        receipt = dict(kind='updater_archive_retention', schemaVersion=1, completed=True,
                       applied=True, protected=['History-3'], kept=[], removed=['test-91'])
        retention.write_text(json.dumps(receipt))
        sources = [dict(name=name, bytes=12, documents=int(name == 'other'))
                   for name in ('test-91', 'history-3', 'other', 'unknown')]
        with patch.object(ledger, 'references', return_value=dict(commit='fixture', rows=sources)):
            args = ['evidence', '--index', self.index, '--receipt', file]
            first = self.cli(*args)
            self.assertEqual(first['counts'], {'created-pin': 1, 'receipt': 1, 'docs': 1, 'missing': 1})
            self.assertEqual(first['rows'][1]['links'][0]['role'], 'history-referenced')
            self.assertNotIn('K:/', json.dumps(first))
            joined = self.cli(*args, '--receipt', retention, '--group', 'check-removal')
            self.assertEqual(joined['matching'], 1)
            self.assertEqual(joined['rows'][0]['links'][1], dict(receipt=2, role='removed'))
            self.assertEqual(self.cli(*args, '--name', 'TEST-91')['matching'], 1)
            with self.assertRaisesRegex(ValueError, 'duplicate receipt'):
                self.cli(*args, '--receipt', file)
        for bad in (dict(receipt, completed=False), dict(receipt, kept=['HISTORY-3']),
                    dict(repair, createdKeepMarkers=[base+'foreign/.keep']),
                    dict(repair, recovery=base+'../test-91'), dict(kind='unknown')):
            file.write_text(json.dumps(bad))
            with self.assertRaises(ValueError):
                ledger.receipt_links(file)
        file.unlink()
        file.symlink_to(retention)
        with self.assertRaises(ValueError):
            ledger.receipt_links(file)

    def test_references_exact_name_and_commit(self):
        self.path = '.winbridge/updater/archives/test-91'
        self.snapshot(extra='.keep')
        docs = self.root / 'docs'
        docs.mkdir()
        (docs / 'handoff.md').write_text('test-910\ntest-91-continued\n')
        page = docs / 'check.md'
        page.write_text('Test-91\n')
        for args in (['init', '-q'], ['add', 'docs'],
                     ['-c', 'user.name=fixture', '-c', 'user.email=test@example.org', 'commit', '-qm', 'docs']):
            subprocess.run(['git', *args], cwd=self.root, check=True)
        page.write_text('changed after commit')
        r = self.cli('references', '--index', self.index)
        self.assertEqual(r['counts'], {'other': 1})
        self.assertEqual(r['rows'][0]['examples'], ['docs/check.md:1'])


if __name__ == '__main__':
    unittest.main()
