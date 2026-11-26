import contextlib
import importlib.util
import io
from pathlib import Path
import sqlite3
import tempfile
import unittest

spec = importlib.util.spec_from_file_location('recovery_state', Path(__file__).with_name('recover-bootstrap-204-state.py'))
state = importlib.util.module_from_spec(spec)
spec.loader.exec_module(state)


class ConsistentArchiveTests(unittest.TestCase):
    def test_backup_includes_committed_wal_and_never_overwrites_existing_archive(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            with contextlib.closing(sqlite3.connect(root / 'live.sqlite')) as live:
                live.execute('PRAGMA journal_mode=WAL')
                live.execute('CREATE TABLE data(value TEXT)')
                live.execute("INSERT INTO data VALUES('committed-in-wal')")
                live.commit()
                self.assertGreater((root / 'live.sqlite-wal').stat().st_size, 0)
                state.backup(root / 'live.sqlite', root / 'archive.sqlite')
                with contextlib.closing(state.ro(root / 'archive.sqlite')) as archived:
                    self.assertEqual(archived.execute('SELECT value FROM data').fetchall(), [('committed-in-wal',)])
                before = state.sha(root / 'archive.sqlite')
                with self.assertRaises(FileExistsError):
                    state.backup(root / 'live.sqlite', root / 'archive.sqlite')
                self.assertEqual(state.sha(root / 'archive.sqlite'), before)
                self.assertEqual(live.execute('SELECT count(*) FROM data').fetchone(), (1,))

    def test_history_verification_allows_new_tasks_but_refuses_changed_old_output(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            archive = root / '.winbridge/updater/archives/owned-fixture'
            archive.mkdir(parents=True)
            worker = root / 'runtime/state/journal.sqlite'
            worker.parent.mkdir(parents=True)
            with contextlib.closing(sqlite3.connect(worker)) as live:
                live.executescript('CREATE TABLE journal_authority(singleton INTEGER,incarnation TEXT);'
                                   'CREATE TABLE tasks(id TEXT,record TEXT);'
                                   'CREATE TABLE output(task TEXT,sequence INTEGER,bytes BLOB);'
                                   'CREATE TABLE imports(record TEXT);CREATE TABLE workflows(record TEXT);'
                                   'CREATE TABLE applications(record TEXT);')
                live.execute('INSERT INTO journal_authority VALUES(1,?)', (state.INCARNATION,))
                live.execute('INSERT INTO tasks VALUES(?,?)', ('original', '{"status":"succeeded"}'))
                live.execute('INSERT INTO output VALUES(?,?,?)', ('original', 1, b'original output'))
                live.commit()
                state.save(archive / 'history-baseline.json', state.history(worker))
                live.execute('INSERT INTO tasks VALUES(?,?)', ('new', '{"status":"succeeded"}'))
                live.commit()
                original_root = state.ROOT
                try:
                    state.ROOT = root
                    live.execute('INSERT INTO applications VALUES(?)', ('{"status":"ready"}',))
                    live.commit()
                    with self.assertRaisesRegex(RuntimeError, 'Accepted work still exists'):
                        state.run('idle', archive)
                    live.execute('DELETE FROM applications')
                    live.commit()
                    with contextlib.redirect_stdout(io.StringIO()):
                        state.run('verify', archive)
                    live.execute('UPDATE output SET bytes=?', (b'changed output',))
                    live.commit()
                    with self.assertRaisesRegex(RuntimeError, 'Historical output changed'):
                        state.run('verify', archive)
                finally:
                    state.ROOT = original_root


if __name__ == '__main__':
    unittest.main()
