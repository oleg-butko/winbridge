"""Isolated publisher and reader fixtures. No access to the real shared folder."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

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


if __name__ == '__main__':
    unittest.main()
