import json
import sqlite3
import tempfile
import unittest
from unittest.mock import patch
import uuid
from contextlib import closing
from pathlib import Path

import update_attempt_retention as maintenance


class Rotation(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name) / 'runtime-test-205'
        self.folder = self.root / 'update'
        self.folder.mkdir(parents=True)
        self.keys = [str(uuid.uuid4()) for _ in range(9)]
        self.paths = [self.folder / k for k in self.keys]
        for path in self.paths:
            (path / 'supervisor').mkdir(parents=True)
            (path / 'supervisor/winbridge-update.exe').write_bytes(b'old')
        self.worker = self.root / 'state/journal.sqlite'
        self.updater = self.root / 'update-state/updates.sqlite'
        for path, table, phase in [(self.worker, 'worker_update_leases', 'released'),
                                   (self.updater, 'updates', 'committed')]:
            path.parent.mkdir()
            with closing(sqlite3.connect(path)) as db:
                db.execute(f'CREATE TABLE {table}(id TEXT PRIMARY KEY,phase TEXT,active INTEGER)')
                db.executemany(f'INSERT INTO {table} VALUES(?,?,0)',
                               [(k, json.dumps(phase)) for k in self.keys])
                db.commit()

    def change(self, path, sql, pos):
        with closing(sqlite3.connect(path)) as db:
            db.execute(sql, (self.keys[pos],))
            db.commit()

    def test_changed_candidate_is_preserved_and_explained(self):
        candidate = self.paths[0]
        file = candidate / 'supervisor/winbridge-update.exe'
        plan = maintenance.plan
        def changed(*args):
            result = plan(*args)
            file.write_bytes(b'longer')
            return result
        with patch.object(maintenance, 'plan', side_effect=changed):
            with self.assertRaisesRegex(ValueError, 'planned 3 bytes, recheck 6 bytes'):
                maintenance.rotate(self.root, set(self.keys[1:]), apply=True)
        self.assertEqual(file.read_bytes(), b'longer')
        def pinned(*args):
            result = plan(*args)
            (candidate / '.keep').touch()
            return result
        with patch.object(maintenance, 'plan', side_effect=pinned):
            with self.assertRaisesRegex(ValueError, 'planned 6 bytes, recheck pinned'):
                maintenance.rotate(self.root, set(self.keys[1:]), apply=True)
        self.assertTrue(file.exists())

    def test_preview_and_apply(self):
        (self.paths[0] / 'supervisor/.keep').touch()
        (self.paths[1] / 'unexpected').touch()
        self.change(self.worker, 'DELETE FROM worker_update_leases WHERE id=?', 2)
        self.change(self.updater, 'DELETE FROM updates WHERE id=?', 4)
        self.change(self.updater, "UPDATE updates SET phase='\"opening\"' WHERE id=?", 5)
        protected = {self.keys[3]}
        self.assertEqual(maintenance.rotate(self.root, protected)['bytes'], 3)
        self.assertTrue(all(p.exists() for p in self.paths))
        self.assertEqual(maintenance.rotate(self.root, protected, True)['removed'], [self.keys[4]])
        self.assertTrue(self.worker.exists() and self.updater.exists())
        self.assertEqual(maintenance.rotate(self.root, protected, True)['bytes'], 0)

    def test_active_in_either_journal_blocks_all(self):
        for path, table in [(self.worker, 'worker_update_leases'), (self.updater, 'updates')]:
            self.change(path, f'UPDATE {table} SET active=1 WHERE id=?', 8)
            with self.assertRaisesRegex(ValueError, 'Active'):
                maintenance.rotate(self.root, set(), True)
            self.assertTrue(all(p.exists() for p in self.paths))
            self.change(path, f'UPDATE {table} SET active=0 WHERE id=?', 8)

    def test_links_and_unknown_attempts_preserved(self):
        outside = self.root / 'source'
        outside.write_text('user')
        (self.paths[0] / 'supervisor/link').symlink_to(outside)
        (self.paths[1] / 'supervisor/shared').hardlink_to(outside)
        unknown = self.folder / str(uuid.uuid4())
        unknown.mkdir()
        maintenance.rotate(self.root, set(), True)
        self.assertTrue(unknown.exists() and all(p.exists() for p in self.paths[:2]))
        self.assertEqual(outside.read_text(), 'user')

    def test_keeps_last_successes_through_failures(self):
        for i in (6, 7, 8):
            self.change(self.updater, "UPDATE updates SET phase='\"failed_before_cutover\"' WHERE id=?", i)
        self.assertEqual(set(maintenance.rotate(self.root, set())['candidates']), set(self.keys[:4]))


if __name__ == '__main__':
    unittest.main()
