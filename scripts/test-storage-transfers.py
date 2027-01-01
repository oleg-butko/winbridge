"""Isolated publisher and reader fixtures. No access to the real shared folder."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
from types import SimpleNamespace

import storage_transfers as tx


class Transfers(unittest.TestCase):
    def setUp(self):
        base = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.root = base / 'shared'
        self.key = 'deliveries/demo/Snapshot-1'
        self.folder = self.root / self.key
        self.folder.mkdir(parents=True)
        self.copy = base / 'local.zip'
        data = b'fixture'
        self.copy.write_bytes(data)
        self.payload = self.folder / 'payload.zip'
        self.payload.write_bytes(data)
        self.digest = hashlib.sha256(data).hexdigest()
        self.manifest = self.folder / 'manifest.json'
        self.manifest.write_bytes(b'{}')
        self.ready = self.folder / 'ready.json'
        self.ready.write_text(json.dumps(dict(schemaVersion=1, snapshotId=self.folder.name,
            projectId='demo', payloadBytes=len(data), payloadSha256=self.digest,
            manifestSha256=hashlib.sha256(b'{}').hexdigest())))
        self.archive = self.root / 'source-archives' / 'winbridge-T1Z.zip'
        self.archive.parent.mkdir()
        self.archive.write_bytes(data)
        self.side = self.archive.with_suffix('.zip.sha256')
        self.side.write_text(self.digest + '  ' + self.archive.name)
        self.archive.with_suffix('.zip.ready.json').write_text(json.dumps(
            dict(schemaVersion=1, archive=self.archive.name, sha256=self.digest, bytes=len(data))))

    def ticket(self):
        return tx.ticket(self.root, self.key, '203', ['204', '205'])

    def test_explain_one_package_never_scans(self):
        with patch.object(tx, 'live_rows', side_effect=AssertionError('unexpected walk')):
            self.assertEqual(tx.explain(self.root, self.key)['package']['sha256'], self.digest)
            self.ready.unlink()
            self.assertEqual(tx.explain(self.root, self.key)['missing'], ['ready'])
            for invalid in ('deliveries/../secret', '/tmp/x', 'other/x.zip', 'source-archives/x'):
                with self.assertRaises(ValueError):
                    tx.explain(self.root, invalid, True)

    def test_triage_staging_and_orphaned_archive(self):
        import shutil
        staging = self.folder.with_name(self.folder.name + '.part-x')
        shutil.copytree(self.folder, staging)
        (staging / 'ready.json').unlink()
        self.archive.with_suffix('.zip.ready.json').unlink()
        self.side.unlink()
        result = tx.triage(self.root, 0)
        self.assertEqual(result['rows'], [])
        self.assertEqual(result['counts'], {'staging': 1, 'archive-without-sidecars': 1})
        archive = tx.triage(self.root, 1, 'archive-without-sidecars', compare=True)['rows'][0]
        self.assertEqual(archive['sha256'], self.digest)
        self.assertEqual(archive['missing'], ['checksum', 'ready'])
        def pair():
            return tx.triage(self.root, 1, 'staging', compare=True)['rows'][0]['publishedPair']
        self.assertEqual(pair(), 'matches')
        (staging / 'manifest.json').write_bytes(b'changed')
        self.assertEqual(pair(), 'different')
        self.ready.unlink()
        self.assertEqual(pair(), 'unverified')
        with self.assertRaises(ValueError):
            tx.triage(self.root, 1, offset=-1)

    def test_triage_checks_fault_signature_and_identity(self):
        fixture = self.root / 'deliveries/snapshot-fixture'
        for suffix in ['missing-ready', 'corrupt']:
            path = fixture / ('gate-example-' + suffix)
            path.mkdir(parents=True)
            manifest = json.dumps(dict(snapshotId=path.name)).encode()
            (path / 'manifest.json').write_bytes(manifest)
        (path / 'ready.json').write_text(json.dumps(dict(schemaVersion=1,
            projectId=fixture.name, snapshotId=path.name, payloadBytes=1, payloadSha256=self.digest,
            manifestSha256=hashlib.sha256(manifest).hexdigest())))
        payload = path / 'payload.zip'
        payload.write_bytes(b'not the declared ZIP')
        report = tx.triage(self.root, 2)
        self.assertEqual(report['counts'], {'fixture-corrupt': 1, 'fixture-missing-ready': 1})
        self.assertEqual(tx.triage(self.root, 1, offset=1)['rows'], report['rows'][1:])
        payload.write_bytes(b'unrelated')
        (fixture / 'gate-example-missing-ready/manifest.json').write_bytes(b'{}')
        report = tx.triage(self.root, 2)
        self.assertEqual(report['counts'], {'size-mismatch': 1, 'incomplete': 1})

    def test_scan_case_preserved_and_faults(self):
        self.assertEqual(tx.discover(self.root, 1)['counts'],
                         {'deliveries/verified': 1, 'source-archives/verified': 1})
        self.side.write_text('wrong')
        self.payload.write_bytes(b'altered')
        report = tx.discover(self.root, 1)
        self.assertEqual(report['issues'], 2)
        self.assertEqual(len(report['examples']), 1)
        self.assertEqual(report['counts']['deliveries/payload-mismatch'], 1)
        self.ready.unlink()
        self.assertIn('deliveries/incomplete', tx.discover(self.root, 1)['counts'])

    def test_receipts_out_of_order_and_multiple_readers(self):
        t = self.ticket()
        a, b = [tx.receive(self.root, t, agent, self.copy) for agent in t['readers']]
        done = tx.finish(a, '204', 'run-4')
        result = tx.status(self.root, t, [done, a, done])
        self.assertEqual(result['waiting'], ['205'])
        self.assertFalse(result['allConfirmed'])
        self.assertEqual(tx.status(self.root, t, [done, b])['received'], ['205'])
        self.assertTrue(tx.status(self.root, t, [done, tx.finish(b, '205', 'run-5')])['allConfirmed'])
        with self.assertRaises(ValueError):
            tx.status(self.root, t, [done, tx.finish(a, '204', 'different')])
        with self.assertRaises(ValueError):
            tx.status(self.root, self.ticket(), [done])
        with self.assertRaises(ValueError):
            tx.finish(a, '205', 'wrong')

    def test_source_is_not_copy_and_manifest_change_blocks(self):
        t = self.ticket()
        for copy in (self.payload, self.archive):
            with self.assertRaises(ValueError):
                tx.receive(self.root, t, '204', copy)
        self.copy.write_bytes(b'changed')
        with self.assertRaises(ValueError):
            tx.receive(self.root, t, '204', self.copy)
        self.manifest.write_bytes(b'[]')
        with self.assertRaises(ValueError):
            tx.status(self.root, t, [])

    def test_unfinished_publish_and_marker_replacement(self):
        self.archive.with_suffix('.zip.part').touch()
        self.assertIn('source-archives/staging-present', tx.discover(self.root, 2)['counts'])
        t = self.ticket()
        self.ready.write_text(self.ready.read_text() + ' ')
        with self.assertRaisesRegex(ValueError, 'package-changed'):
            tx.status(self.root, t, [])

    def test_paths_and_links(self):
        for name in ('deliveries/../a', 'source-archives/NUL.zip', '/x/y', 'source-archives/a:b.zip'):
            with self.assertRaises(ValueError):
                tx.inspect(self.root, name)
        self.payload.unlink()
        self.payload.symlink_to(self.copy)
        with self.assertRaises(ValueError):
            self.ticket()
        self.assertTrue(tx.discover(self.root, 0)['scan']['skipped'])

    def test_cli_local_copy_to_final_receipt(self):
        def invoke(*args):
            data = subprocess.check_output([sys.executable, '-B', tx.__file__, *args])
            result = json.loads(data)
            self.assertFalse(result['deletionAuthorized'])
            return data
        root = ['--root', self.root]
        package = self.archive.relative_to(self.root).as_posix()
        ticket = self.root.parent / 'ticket.json'
        ticket.write_bytes(invoke('ticket', *root, '--package', package, '--sender', '203', '--reader', '205'))
        ack = self.root.parent / 'received.json'
        ack.write_bytes(invoke('receive', *root, '--ticket', ticket, '--agent', '205', '--copy', self.copy))
        done = self.root.parent / 'finished.json'
        done.write_bytes(invoke('finish', '--agent', '205', '--received', ack, '--evidence', 'cycle-5'))
        self.assertTrue(json.loads(invoke('status', *root, '--ticket', ticket, '--receipt', done))['allConfirmed'])


@unittest.skipUnless(sys.platform == 'linux', 'Debian ledger')
class Ledger(unittest.TestCase):
    setUp = Transfers.setUp

    def run_cmd(self, command, **kwargs):
        import transfer_ledger
        return transfer_ledger.execute(SimpleNamespace(root=self.root, command=command, top=10, **kwargs))

    def prepare(self):
        import transfer_ledger
        self.repo = self.root.parent / 'repo'
        self.repo.mkdir()
        self.enterContext(patch.object(transfer_ledger.store, 'ROOT', self.repo))
        self.clock = self.enterContext(patch.object(transfer_ledger.time, 'time_ns', return_value=10**18))
        self.week = transfer_ledger.WEEK

    def issue(self, *agents):
        return self.run_cmd('issue', package=self.key, sender='203', reader=agents)['ticket']

    def record(self, t, receipt):
        file = self.root.parent / 'receipt.json'
        file.write_text(json.dumps({'receipt': receipt}))
        return self.run_cmd('record', transfer=t['transfer'], receipt=file)

    def test_managed_export_and_fetch(self):
        import agent_tmp
        import shutil
        self.prepare()
        receiver = self.root.parent / 'receiver'
        receiver.mkdir()
        self.enterContext(patch.object(agent_tmp, 'ROOT', receiver))
        (self.repo / 'scripts').mkdir()
        shutil.copy(Path(__file__).with_name('export-source.py'), self.repo / 'scripts')
        for cmd in [('init', '-q'), ('add', 'scripts'), ('-c', 'user.name=test',
                    '-c', 'user.email=test@example.invalid', 'commit', '-qm', 'fixture')]:
            subprocess.run(['git', *cmd], cwd=self.repo, check=True)
        result = self.run_cmd('publish', sender='203', reader=['205'], include_built_ui=False)
        ticket = result['ticket']
        archive = Path(result['export']['archivePath'])
        self.assertEqual(self.run_cmd('get', transfer=ticket['transfer'])['ticket'], ticket)
        file = self.repo / 'ticket.json'
        file.write_text(json.dumps(result))
        with self.assertRaisesRegex(ValueError, 'unknown-reader'):
            self.run_cmd('fetch', ticket=file, agent='204')
        self.assertFalse((receiver / '.winbridge').exists())
        received = self.run_cmd('fetch', ticket=file, agent='205')
        copy = Path(received['scratch']['copy'])
        self.assertEqual(copy.read_bytes(), archive.read_bytes())
        self.assertEqual(copy.parent.parent.name, received['scratch']['id'])
        self.assertTrue(copy.is_relative_to(receiver))
        self.assertIsNone(json.loads((copy.parent.parent / '.job.json').read_text())['snapshot'])
        self.assertFalse(self.record(ticket, received['receipt'])['allConfirmed'])
        self.assertTrue(self.record(ticket, tx.finish(received['receipt'], '205', 'fixture'))['allConfirmed'])
        self.assertEqual(self.run_cmd('preview')['counts'], {'retained': 1})
        archive.write_bytes(b'bad')
        with self.assertRaises(ValueError):
            self.run_cmd('fetch', ticket=file, agent='205')

    def test_export_refuses_link_and_duplicate_reader(self):
        self.prepare()
        root = self.root.parent / 'other'
        root.mkdir()
        (root / 'source-archives').symlink_to(self.root)
        self.root = root
        with self.assertRaisesRegex(ValueError, 'invalid-readers'):
            self.run_cmd('publish', sender='203', reader=['205', '205'])
        with self.assertRaises(ValueError):
            self.run_cmd('publish', sender='203', reader=['205'])
        self.assertEqual(self.run_cmd('list', package=None)['total'], 0)

    def test_fetch_snapshot_failure_keeps_partial_only(self):
        import agent_tmp
        self.prepare()
        self.enterContext(patch.object(agent_tmp, 'ROOT', self.repo))
        file = self.repo / 'ticket.json'
        file.write_text(json.dumps(dict(ticket=self.issue('205'))))
        original = tx.read
        def corrupt(path, **kwargs):
            if path.name == 'payload.zip.part':
                path.write_bytes(b'corrupt')
            return original(path, **kwargs)
        with patch.object(tx, 'read', side_effect=corrupt):
            with self.assertRaisesRegex(ValueError, 'held scratch'):
                self.run_cmd('fetch', ticket=file, agent='205')
        self.assertEqual(len(list(self.repo.rglob('payload.zip.part'))), 1)
        self.assertFalse(list(self.repo.rglob('payload.zip')))
        result = self.run_cmd('fetch', ticket=file, agent='205')
        self.assertEqual(Path(result['scratch']['copy']).read_bytes(), self.payload.read_bytes())

    def test_owner_hold_release_and_changed_summary(self):
        import storage_owners as store
        self.prepare()
        ticket = self.issue('205')
        self.record(ticket, tx.finish(tx.receive(self.root, ticket, '205', self.copy), '205', 'done'))
        self.clock.return_value += self.week
        index = self.repo / 'index.json'
        def owner(*args):
            index.write_text(json.dumps(store.review.snapshot('shared', self.root)))
            return store.run(store.parse([*args, '--agent', '203', '--index', str(index)]))
        row = owner('register', '--purpose', 'fixture', '--condition', 'done', '--path', 'deliveries')
        self.assertEqual(self.run_cmd('preview')['counts'], {'owner-hold': 1})
        owner('release', row['id'], '--revision', '1', '--note', 'done')
        self.assertEqual(self.run_cmd('preview')['counts'], {'review': 1})
        (self.root / 'deliveries' / 'other').write_bytes(b'new')
        result = self.run_cmd('preview')
        self.assertEqual(result['largest'][0]['ownerStatus'], 'changed')
        self.assertEqual(result['reviewBytes'], 0)

    def test_reconcile_counts_once_and_tracks_all_readers(self):
        self.prepare()
        def audit(status=None, offset=0):
            return self.run_cmd('reconcile', status=status, offset=offset)
        initial = audit()
        self.assertEqual(initial['counts'], {'unregistered': 2})
        self.assertFalse((self.repo / '.winbridge').exists())
        self.assertEqual(audit('unregistered', 1)['largest'], initial['largest'][1:])
        a = self.issue('205')
        b = self.run_cmd('issue', package=self.key, sender='204', reader=['205'])['ticket']
        for ticket in (a, b):
            pending = audit('pending')
            self.assertEqual(pending['matching'], 1)
            self.assertEqual(pending['largest'][0]['transfers'], 2)
            self.assertEqual(pending['senderBytes']['multiple'],
                             sum(p.stat().st_size for p in self.folder.iterdir()))
            self.record(ticket, tx.finish(tx.receive(self.root, ticket, '205', self.copy), '205', 'done'))
        self.assertEqual(audit()['counts'], {'confirmed': 1, 'unregistered': 1})
        self.ready.write_text(self.ready.read_text() + ' ')
        self.assertEqual(audit('changed')['matching'], 1)
        self.folder.rename(self.root.parent / 'gone')
        self.assertEqual(audit('not-observed')['largest'][0]['bytes'], 0)
        self.side.unlink()
        self.assertEqual(audit('incomplete')['matching'], 1)
        self.archive.parent.rename(self.root.parent / 'elsewhere')
        self.assertTrue(audit()['partial'])

    def test_reconcile_allows_concurrent_issue_and_flags_stale_results(self):
        self.prepare()
        scan = tx.scan_packages
        def concurrent(root, counters):
            self.issue('205')
            yield from scan(root, counters)
        with patch.object(tx, 'scan_packages', side_effect=concurrent):
            result = self.run_cmd('reconcile', status=None, offset=0)
        self.assertTrue(result['ledgerChanged'])
        self.assertTrue(result['partial'])
        current = self.run_cmd('reconcile', status=None, offset=0)
        self.assertFalse(current['partial'])
        self.assertEqual(current['counts']['pending'], 1)

    def test_reconcile_ambiguous_case(self):
        self.prepare()
        self.issue('205')
        import shutil
        shutil.copytree(self.folder, self.folder.with_name('snapshot-1'))
        result = self.run_cmd('reconcile', status='ambiguous', offset=0)
        self.assertEqual(result['matching'], 1)
        self.assertEqual(result['largest'][0]['bytes'], 2 * sum(p.stat().st_size for p in self.folder.iterdir()))

    def test_recover_lost_receipt_without_allocating(self):
        import agent_tmp
        self.prepare()
        self.enterContext(patch.object(agent_tmp, 'ROOT', self.repo))
        ticket = self.issue('205')
        file = self.repo / 'ticket.json'
        file.write_text(json.dumps(dict(ticket=ticket)))
        def recover(name=None):
            return self.run_cmd('recover', ticket=file, agent='205', scratch=name)
        first = self.run_cmd('fetch', ticket=file, agent='205')
        self.assertEqual(first, recover())
        name = first['scratch']['id']
        with self.assertRaises(ValueError):
            recover('../' + name)
        second = self.run_cmd('fetch', ticket=file, agent='205')
        with self.assertRaisesRegex(ValueError, 'select --scratch'):
            recover()
        self.assertEqual(recover(name), first)
        with agent_tmp.directory(None, self.repo) as fd:
            agent_tmp.run(SimpleNamespace(action='release', agent='205', id=name), fd,
                          (*agent_tmp.PREFIX, '205'))
        with self.assertRaisesRegex(ValueError, 'no held'):
            recover(name)
        self.assertEqual(recover(), second)
        Path(second['scratch']['copy']).write_bytes(b'changed')
        with self.assertRaisesRegex(ValueError, 'copy-mismatch'):
            recover()
        self.assertEqual(len(list(self.repo.rglob('payload.zip'))), 2)

    def test_parallel_transfers_last_ack_duplicate_and_new_reader(self):
        self.prepare()
        self.assertEqual(self.run_cmd('preview')['packages'], 0)
        self.assertFalse((self.repo / '.winbridge').exists())
        a = self.issue('204', '205')
        b = self.issue('205')
        self.assertEqual(self.run_cmd('get', transfer=a['transfer'])['ticket'], a)
        for who in a['readers']:
            receipt = tx.receive(self.root, a, who, self.copy)
            self.record(a, tx.finish(receipt, who, 'cycle-a'))
        self.clock.return_value += self.week
        self.assertEqual(self.run_cmd('preview')['counts'], {'waiting-readers': 1})
        received = tx.receive(self.root, b, '205', self.copy)
        self.record(b, received)
        with self.assertRaises(ValueError):
            self.record(a, received)
        done = tx.finish(received, '205', 'cycle-b')
        self.record(b, done)
        self.clock.return_value += self.week - 1
        self.assertFalse(self.record(b, done)['updated'])
        self.assertFalse(self.record(b, received)['updated'])
        self.assertEqual(self.run_cmd('preview')['counts'], {'retained': 1})
        self.clock.return_value += 1
        result = self.run_cmd('preview')
        self.assertEqual(result['reviewBytes'], self.payload.stat().st_size)
        self.assertEqual(result['transfers'], 2)
        self.assertEqual(result['packages'], 1)
        self.issue('204')
        self.assertEqual(self.run_cmd('preview')['reviewBytes'], 0)

    def test_pins_and_corruption(self):
        self.prepare()
        t = self.issue('205')
        self.record(t, tx.finish(tx.receive(self.root, t, '205', self.copy), '205', 'cycle'))
        self.clock.return_value += self.week
        for pin in (self.root / '.keep', self.folder.parent / '.keep', self.folder / 'additional'):
            pin.touch()
            self.assertEqual(self.run_cmd('preview')['counts'], {'protected': 1})
            pin.unlink()
        self.payload.write_bytes(b'corrupt')
        self.assertEqual(self.run_cmd('preview')['counts'], {'unverified': 1})

    def test_inbox_is_local_and_sender_only(self):
        import storage_inbox
        self.prepare()
        self.issue('205')
        self.assertEqual(storage_inbox.reminder(self.repo, '203'), '')
        self.clock.return_value += self.week
        with patch.object(tx, 'inspect', side_effect=AssertionError):
            self.assertEqual(storage_inbox.reminder(self.repo, '205'), '')
            self.assertIn('передачи 1', storage_inbox.reminder(self.repo, '203'))

    def test_root_and_history_guards(self):
        import storage_owners
        self.prepare()
        t = self.issue('205')
        self.record(t, tx.receive(self.root, t, '205', self.copy))
        root = self.root
        self.root = self.root.parent
        with self.assertRaises(ValueError):
            self.run_cmd('preview')
        self.root = root
        (self.repo / '.winbridge' / storage_owners.TRANSFERS / (t['transfer'] + '-1.json')).unlink()
        with self.assertRaises(ValueError):
            self.run_cmd('preview')


if __name__ == '__main__':
    unittest.main()
