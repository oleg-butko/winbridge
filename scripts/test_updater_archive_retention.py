"""Disposable retention scenarios; also run with native Windows Python."""
from contextlib import closing
import json
from pathlib import Path
import sqlite3
import tempfile
import unittest
from unittest.mock import patch
import zipfile

import importlib.util
_spec = importlib.util.spec_from_file_location('retention_under_test', Path(__file__).with_name('updater_archive_retention.py'))
m = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(m)


class Retention(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name).resolve()
        self.runtime = self.root/'runtime'
        self.archives = self.root/'.winbridge/updater/archives'
        self.source = self.root/'src'
        for p in (self.runtime/'state', self.runtime/'update-state', self.archives, self.source):
            p.mkdir(parents=True)
        (self.source/'hello.rs').write_text('fn main() {}')
        m.save(self.source/'winbridge-source-manifest.json', {'files':[
            {'path':'hello.rs', 'bytes':12, 'sha256':m.sha(self.source/'hello.rs')}]})
        artifacts = []
        for name in m.IMAGES:
            p = self.runtime/name
            p.write_bytes(name.encode())
            artifacts.append(dict(name=name, bytes=p.stat().st_size, sha256=m.sha(p),
                descriptor={'build':{'sourceManifestSha256':m.sha(self.source/'winbridge-source-manifest.json')}}))
        m.save(self.runtime/'winbridge-installed-set.json', dict(kind='winbridge_installed_set',
            schemaVersion=1, artifacts=artifacts, installationId='fixture', scopeSha256='fixture'))
        m.save(self.runtime/m.CONFIGS[0], {'stateDirectory':str(self.runtime/'state')})
        m.save(self.runtime/m.CONFIGS[1], {'sourceDirectory':str(self.source)})
        m.save(self.runtime/m.CONFIGS[2], {})
        with closing(sqlite3.connect(self.runtime/'state/journal.sqlite')) as db:
            db.execute('CREATE TABLE tasks(id TEXT, output BLOB)')
            db.execute("INSERT INTO tasks VALUES('keep', X'0102')")
            db.commit()
        with closing(sqlite3.connect(self.runtime/'update-state/updates.sqlite')) as db:
            db.execute('CREATE TABLE updates(active INTEGER)')
            db.commit()
        for i in range(5):
            p = self.archives/f'old-{i}'
            p.mkdir()
            (p/'huge.exe').write_bytes(b'obsolete')
            m.backup(self.runtime/'state/journal.sqlite', p/'journal.sqlite')

    def run_maintenance(self):
        return m.maintain(self.root, apply=True)

    def test_rotation_and_live_data(self):
        before = m.sha(self.runtime/'state/journal.sqlite')
        for _ in range(4):
            self.assertTrue(self.run_maintenance()['completed'])
        managed = [m.verify(p) for p in self.archives.iterdir() if p.is_dir()]
        self.assertEqual({kind:sum(x['category']==kind for x in managed) for kind in m.KINDS}, m.KINDS)
        self.assertEqual(before, m.sha(self.runtime/'state/journal.sqlite'))
        recovery = next(self.archives.glob('recovery-*'))
        self.assertTrue((recovery/'updater-history.sqlite').exists())
        self.assertTrue((recovery/'worker-history.sqlite').exists())

    def test_new_kit_replaces_old_only_after_verification(self):
        self.run_maintenance()
        old = next(self.archives.glob('recovery-*'))
        (self.runtime/m.CONFIGS[2]).write_text('{"soundEnabled":false}')
        self.run_maintenance()
        kits = list(self.archives.glob('recovery-*'))
        self.assertEqual(len(kits), 1)
        self.assertNotEqual(kits[0], old)
        self.assertFalse(old.exists())
        (self.runtime/m.IMAGES[0]).write_bytes(b'broken installed image')
        with self.assertRaises(ValueError):
            self.run_maintenance()
        self.assertTrue(kits[0].exists())

    def test_legacy_source_archive_is_replaced_by_an_updater_package(self):
        self.run_maintenance()
        old = next(self.archives.glob('recovery-*'))
        marker = old/m.MARKER
        data = m.verify(old)
        del data['sourceArchiveFormat']
        with zipfile.ZipFile(old/'source.zip', 'w') as source_zip:
            source_zip.write(self.source/'winbridge-source-manifest.json', 'winbridge-source-manifest.json')
            source_zip.write(self.source/'hello.rs', 'hello.rs')
        source_entry = next(member for member in data['files'] if member['path'] == 'source.zip')
        source_entry.update(bytes=(old/'source.zip').stat().st_size, sha256=m.sha(old/'source.zip'))
        marker.unlink()
        m.save(marker, data)
        m.verify(old)

        self.run_maintenance()
        new, = self.archives.glob('recovery-*')
        self.assertNotEqual(new, old)
        self.assertEqual(m.verify(new)['sourceArchiveFormat'], 'winbridge-source-v1')
        with zipfile.ZipFile(new/'source.zip') as source_zip:
            self.assertEqual(source_zip.namelist(), ['winbridge/winbridge-source-manifest.json', 'winbridge/hello.rs'])
            self.assertEqual(source_zip.read('winbridge/hello.rs'), b'fn main() {}')

    def test_dry_run_and_protection(self):
        before = m.fingerprint(self.archives)
        m.maintain(self.root)
        self.assertEqual(before, m.fingerprint(self.archives))
        (self.archives/'old-0/.keep').touch()
        m.maintain(self.root, True, ['old-1'])
        self.assertTrue((self.archives/'old-0/huge.exe').exists())
        self.assertTrue((self.archives/'old-1/huge.exe').exists())

    def test_backup_failure_preserves_originals(self):
        with patch.object(m, 'make_history', side_effect=OSError('disk full')):
            with self.assertRaises(OSError):
                self.run_maintenance()
        self.assertTrue(all((self.archives/f'old-{i}/huge.exe').exists() for i in range(5)))

    def test_cancelled_build_reuses_only_verified_installed_sources(self):
        self.run_maintenance()
        kit, = self.archives.glob('recovery-*')
        (self.source/'winbridge-source-manifest.json').write_text('{"files":[]}')
        self.assertTrue(self.run_maintenance()['completed'])
        self.assertEqual(list(self.archives.glob('recovery-*')), [kit])
        with self.assertRaisesRegex(ValueError, 'Recovery source manifest differs'):
            m.verify_recovery_source(kit, '0' * 64)
        (self.runtime/m.CONFIGS[2]).write_text('{"changed":true}')
        with self.assertRaisesRegex(ValueError, 'Current source manifest differs'):
            self.run_maintenance()
        self.assertTrue(kit.exists())

    def test_changed_source_preserves_originals(self):
        (self.source/'hello.rs').write_text('changed')
        with self.assertRaises(ValueError):
            self.run_maintenance()
        self.assertTrue((self.archives/'old-0').exists())

    def test_active_update_refuses(self):
        with closing(sqlite3.connect(self.runtime/'update-state/updates.sqlite')) as db:
            db.execute('INSERT INTO updates VALUES(1)')
            db.commit()
        with self.assertRaises(ValueError):
            self.run_maintenance()
        self.assertTrue((self.archives/'old-0').exists())

    def test_corrupt_kit_preserves_originals(self):
        self.run_maintenance()
        (next(self.archives.glob('recovery-*'))/'runtime/winbridge-worker.exe').write_bytes(b'tamper')
        p = self.archives/'old-new';p.mkdir();(p/'keep.txt').write_text('keep')
        with self.assertRaises(ValueError):
            self.run_maintenance()
        self.assertTrue((p/'keep.txt').exists())

    def test_wal_snapshot_closed_before_move(self):
        with closing(sqlite3.connect(self.runtime/'state/journal.sqlite')) as db:
            db.execute('PRAGMA journal_mode=WAL')
            db.execute("INSERT INTO tasks VALUES('wal', X'03')")
            db.commit()
            target = self.root/'copy.sqlite'
            m.backup(self.runtime/'state/journal.sqlite', target)
            with closing(sqlite3.connect(target)) as copied:
                self.assertEqual(copied.execute('SELECT COUNT(*) FROM tasks').fetchone()[0], 2)
            target.rename(self.root/'moved.sqlite')

    def test_readonly_sqlite_sidecars_do_not_invalidate_snapshot(self):
        pending = self.root/'snapshot'
        pending.mkdir()
        m.backup(self.runtime/'update-state/updates.sqlite', pending/'updater.sqlite')
        archived = m.publish(pending, self.archives/'history-sidecars', 'history')
        (archived/'updater.sqlite-wal').write_bytes(b'')
        (archived/'updater.sqlite-shm').write_bytes(bytes(32768))
        m.verify(archived)
        before = m.sha(archived/'updater.sqlite')
        m.backup(archived/'updater.sqlite', self.root/'frozen-copy.sqlite', immutable=True)
        self.assertEqual(m.sha(archived/'updater.sqlite'), before)
        m.verify(archived)
        (archived/'updater.sqlite-wal').write_bytes(b'nonempty unexpected WAL')
        with self.assertRaises(ValueError):
            m.verify(archived)

    def test_sidecars_do_not_hide_corrupt_database_or_unrelated_files(self):
        pending = self.root/'snapshot'
        pending.mkdir()
        m.backup(self.runtime/'update-state/updates.sqlite', pending/'updater.sqlite')
        archived = m.publish(pending, self.archives/'history-sidecars', 'history')
        (archived/'unrelated.sqlite-shm').write_bytes(b'')
        with self.assertRaises(ValueError):
            m.verify(archived)
        (archived/'unrelated.sqlite-shm').unlink()
        (archived/'updater.sqlite-shm').write_bytes(bytes(32768))
        with (archived/'updater.sqlite').open('ab') as f:
            f.write(b'changed')
        with self.assertRaises(ValueError):
            m.verify(archived)

    def test_diagnostic_read_does_not_change_closed_wal_snapshot(self):
        entry = self.archives/'legacy-closed'
        entry.mkdir()
        with closing(sqlite3.connect(entry/'updater.sqlite')) as db:
            db.execute('pragma journal_mode=WAL')
            db.execute('create table keep(value text)')
            db.execute("insert into keep values('current')")
            db.commit()
        before = m.fingerprint(entry)
        result = m.make_diagnostic(self.archives, 'closed', entry)
        self.assertEqual(m.fingerprint(entry), before)
        (entry/'updater.sqlite-wal').write_bytes(b'')
        (entry/'updater.sqlite-shm').write_bytes(bytes(32768))
        self.assertEqual(m.fingerprint(entry), before)
        m.verify(result)
        with closing(sqlite3.connect(result/'db-updater.sqlite')) as copied:
            self.assertEqual(copied.execute('select value from keep').fetchall(), [('current',)])
        (entry/'updater.sqlite-wal').write_bytes(b'new data')
        self.assertNotEqual(m.fingerprint(entry), before)

    def test_diagnostic_nonempty_wal_is_included_in_backup(self):
        entry = self.archives/'legacy-wal'
        entry.mkdir()
        with closing(sqlite3.connect(entry/'worker.sqlite')) as db:
            db.execute('pragma journal_mode=WAL')
            db.execute('pragma wal_autocheckpoint=0')
            db.execute('create table keep(value text)')
            db.execute("insert into keep values('latest WAL data')")
            db.commit()
            result = m.make_diagnostic(self.archives, 'live-wal', entry)
        with closing(sqlite3.connect(result/'db-worker.sqlite')) as copied:
            self.assertEqual(copied.execute('select value from keep').fetchall(), [('latest WAL data',)])

    def test_paths_and_credentials(self):
        for name in ('../bad', 'CON.txt', 'a\\b', '/absolute', 'a//b', 'a:bad'):
            with self.assertRaises(ValueError):
                m.relative(name)
        m.save(self.runtime/'sensitive.json', {'apiKey':'not-a-real-key'})
        with self.assertRaises(ValueError):
            m.no_credentials(json.loads((self.runtime/'sensitive.json').read_text()), 'fixture')

    def test_links_refused(self):
        if __import__('os').name == 'nt':
            import subprocess
            subprocess.run(['cmd.exe', '/d', '/c', 'mklink', '/J', str(self.archives/'link'), str(self.source)], check=True, capture_output=True)
        else:
            (self.archives/'link').symlink_to(self.source, target_is_directory=True)
        with self.assertRaises(ValueError):
            self.run_maintenance()
        self.assertTrue((self.archives/'old-0').exists())


if __name__ == '__main__':
    unittest.main(verbosity=2)
