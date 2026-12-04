"""Disposable repair failures: whole-set rollback and unchanged current databases."""
from contextlib import closing
import importlib.util
import json
import os
from pathlib import Path
import sqlite3
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).parent))
import repair_runtime as m
r = m.retained


class Repair(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name).resolve()
        self.runtime = self.root/'runtime-test-204'
        self.current = self.root/'src-before'
        self.target = self.root/'candidate-source'
        self.candidate = self.root/'candidate'
        self.stage = self.root/'.winbridge/updater/staging/repair-test'
        for p in (self.runtime/'state', self.runtime/'update-state', self.current,
                  self.target, self.candidate/'payload', self.stage):
            p.mkdir(parents=True)
        self.inspection = dict(schemaVersion=1, kind='candidate_file_inspection', journalBound=False,
            readOnly=True, runtimeApplied=False, candidateVerified=False, artifacts=[])
        artifacts = []
        for source, text, commit in ((self.current, 'old', 'a'*40), (self.target, 'new', 'b'*40)):
            (source/'input.rs').write_text(text)
            r.save(source/m.SOURCE_MANIFEST, dict(schemaVersion=1, dirty=False,
                includesBuiltUi=True, sourceCommit=commit, files=[dict(path='input.rs',
                    bytes=3, sha256=r.sha(source/'input.rs'))]))
            for name, role in zip(r.IMAGES, ('worker', 'fixture', 'desktop', 'updater')):
                image = self.runtime/name if text == 'old' else self.candidate/'payload'/name
                image.write_bytes((text+name).encode())
                descriptor = dict(role=role, build=dict(sourceDirty=False, sourceCommit=commit,
                    sourceManifestSha256=r.sha(source/m.SOURCE_MANIFEST)))
                evidence = dict(bytes=image.stat().st_size, sha256=r.sha(image), querySupported=True)
                if text == 'old':
                    artifacts.append(dict(name=name, descriptor=descriptor,
                        bytes=evidence['bytes'], sha256=evidence['sha256']))
                else:
                    self.inspection['artifacts'].append(dict(name=name, descriptor=descriptor, image=evidence))
        r.save(self.runtime/m.MANIFEST, dict(schemaVersion=1, kind='winbridge_installed_set',
            setId='old', installationId='installation', scopeSha256='scope', artifacts=artifacts))
        r.save(self.runtime/r.CONFIGS[0], dict(stateDirectory=str(self.runtime/'state')))
        r.save(self.runtime/r.CONFIGS[1], dict(sourceDirectory=str(self.current)))
        r.save(self.runtime/r.CONFIGS[2], {})
        with closing(sqlite3.connect(self.runtime/'state/journal.sqlite')) as c:
            c.execute('CREATE TABLE tasks(id TEXT, record TEXT)')
            c.execute('INSERT INTO tasks VALUES(?,?)', ('keep', json.dumps({'status':'succeeded'})))
            c.execute('CREATE TABLE applications(status TEXT)')
            c.execute('CREATE TABLE output(bytes BLOB)')
            c.execute("INSERT INTO output VALUES(X'00FF0102')")
            c.execute('CREATE TABLE worker_update_leases(active INTEGER)')
            c.execute('PRAGMA user_version=19')
            c.commit()
        with closing(sqlite3.connect(self.runtime/'update-state/updates.sqlite')) as c:
            c.execute('CREATE TABLE updates(active INTEGER)')
            c.execute('INSERT INTO updates VALUES(0)')
            c.commit()
        self.before = {name:r.sha(self.runtime/name) for name in (*r.IMAGES, m.MANIFEST, *r.CONFIGS,
            'state/journal.sqlite', 'update-state/updates.sqlite')}
        self.plan = m.prepare(self.runtime, self.target, self.candidate, self.inspection, self.stage)
        self.guard = patch.dict(os.environ, WINBRIDGE_RUNTIME_REPAIR_GUARDED='1')
        self.guard.start()
        self.addCleanup(self.guard.stop)

    def assert_data(self):
        for name in (*r.CONFIGS, 'state/journal.sqlite', 'update-state/updates.sqlite'):
            self.assertEqual(r.sha(self.runtime/name), self.before[name], name)

    def test_applied_set_and_explicit_restore_preserve_both_journals(self):
        result = m.apply(self.plan)
        self.assertFalse(result['ordinaryUpdateConfirmed'])
        self.assertFalse(result['journalsReinitialized'])
        self.assertEqual((self.current/'input.rs').read_text(), 'new')
        for item in self.plan['newSet']['artifacts']:
            self.assertEqual(r.sha(self.runtime/item['name']), item['sha256'])
        self.assert_data()
        # A task accepted after repair must survive a later explicit rollback.
        with closing(sqlite3.connect(self.runtime/'state/journal.sqlite')) as c:
            c.execute('INSERT INTO tasks VALUES(?,?)', ('after', json.dumps({'status':'succeeded'})))
            c.commit()
        current_hash = r.sha(self.runtime/'state/journal.sqlite')
        m.restore(self.plan)
        self.assertEqual(r.sha(self.runtime/'state/journal.sqlite'), current_hash)
        self.assertEqual((self.current/'input.rs').read_text(), 'old')
        for name in (*r.IMAGES, m.MANIFEST):
            self.assertEqual(r.sha(self.runtime/name), self.before[name])
        with self.assertRaisesRegex(ValueError, 'already issued'):
            m.apply(self.plan)

    def test_partial_replacement_restores_old_set_without_database_restore(self):
        replace = os.replace
        failed = False
        def fail_manifest(src, dst):
            nonlocal failed
            if Path(src).name == 'manifest-new.json' and not failed:
                failed = True
                raise OSError('simulated interruption before manifest publication')
            return replace(src, dst)
        with patch.object(m.os, 'replace', side_effect=fail_manifest):
            with self.assertRaisesRegex(OSError, 'simulated interruption'):
                m.apply(self.plan)
        self.assertTrue(failed)
        self.assertEqual((self.current/'input.rs').read_text(), 'old')
        for name, digest in self.before.items():
            self.assertEqual(r.sha(self.runtime/name), digest, name)

    def test_changed_candidate_refused_before_replacement(self):
        (self.candidate/'payload'/r.IMAGES[-1]).write_bytes(b'changed')
        with self.assertRaisesRegex(ValueError, 'Candidate image changed'):
            m.apply(self.plan)
        self.assertEqual((self.current/'input.rs').read_text(), 'old')
        for name, digest in self.before.items():
            self.assertEqual(r.sha(self.runtime/name), digest)

    def test_source_change_during_staging_cannot_reach_installed_paths(self):
        copy = r.copy
        def changed_source(src, dst):
            if src == self.target/'input.rs':
                src.write_text('bad')
            return copy(src, dst)
        with patch.object(r, 'copy', side_effect=changed_source):
            with self.assertRaisesRegex(ValueError, 'Source bytes changed'):
                m.apply(self.plan)
        self.assertEqual((self.current/'input.rs').read_text(), 'old')
        for name, digest in self.before.items():
            self.assertEqual(r.sha(self.runtime/name), digest)

    def test_busy_journal_refused_before_intent(self):
        with closing(sqlite3.connect(self.runtime/'update-state/updates.sqlite')) as c:
            c.execute('UPDATE updates SET active=1')
            c.commit()
        with self.assertRaisesRegex(ValueError, 'not quiescent'):
            m.apply(self.plan)
        self.assertFalse((self.stage/'repair-intent.json').exists())

    def test_ready_application_refused_even_when_all_tasks_are_terminal(self):
        with closing(sqlite3.connect(self.runtime/'state/journal.sqlite')) as c:
            c.execute("INSERT INTO applications VALUES('ready')")
            c.commit()
        with self.assertRaisesRegex(ValueError, 'not quiescent'):
            m.apply(self.plan)
        self.assertFalse((self.stage/'repair-intent.json').exists())
        self.assertEqual((self.current/'input.rs').read_text(), 'old')

    def test_database_only_update_lease_blocks_apply_and_restore(self):
        def add_lease():
            with closing(sqlite3.connect(self.runtime/'state/journal.sqlite')) as db:
                db.execute('INSERT INTO worker_update_leases VALUES(1)')
                db.commit()

        add_lease()
        with self.assertRaisesRegex(ValueError, 'Active worker update lease'):
            m.apply(self.plan)
        self.assertFalse((self.stage/'repair-intent.json').exists())
        self.assertEqual((self.current/'input.rs').read_text(), 'old')
        with closing(sqlite3.connect(self.runtime/'state/journal.sqlite')) as db:
            db.execute('UPDATE worker_update_leases SET active=0')
            db.commit()
        m.apply(self.plan)
        add_lease()
        with self.assertRaisesRegex(ValueError, 'Active worker update lease'):
            m.restore(self.plan)
        self.assertFalse((self.stage/'repair-restored.json').exists())
        self.assertEqual((self.current/'input.rs').read_text(), 'new')

    def test_internal_journal_bound_inspection_is_not_a_standalone_receipt(self):
        self.inspection['kind'] = 'candidate_artifact_inspection'
        self.inspection['journalBound'] = True
        with self.assertRaisesRegex(ValueError, 'Standalone candidate file inspection'):
            m.prepare(self.runtime, self.target, self.candidate, self.inspection, self.stage)

    def test_mixed_source_inspection_refused(self):
        self.inspection['artifacts'][1]['descriptor']['build']['sourceCommit'] = 'c'*40
        with self.assertRaisesRegex(ValueError, 'source/role'):
            m.prepare(self.runtime, self.target, self.candidate, self.inspection, self.stage)


if __name__ == '__main__':
    unittest.main()
