import csv
import json
import subprocess
import sys
import os
from types import SimpleNamespace
from unittest.mock import patch
from pathlib import Path
import tempfile
import unittest

import storage_audit as audit
import storage_review as retention


NOW = audit.timestamp('2026-12-31T22:31:27Z')
OLD = '2026-12-24T22:31:27.0000000Z'
NEW = '2026-12-31T12:00:00Z'
STAGE = '.winbridge/updater/staging/'


class Inventory(unittest.TestCase):
    def setUp(self):
        self.path = Path(self.enterContext(tempfile.TemporaryDirectory())) / 'inventory.csv'

    def write(self, *rows):
        with self.path.open('w', encoding='utf-8-sig', newline='') as out:
            writer = csv.writer(out)
            writer.writerow(['Path', 'Bytes', 'Created', 'Modified'])
            writer.writerows(rows)

    def test_whole_directory_cutoff_and_loose_files(self):
        self.write(((STAGE + 'Operator-1/a,b').replace('/', chr(92)), 9, OLD, OLD),
                   (STAGE + 'operator-2/b', 12, OLD, OLD),
                   (STAGE.upper() + 'OPERATOR-2/c', 0, NEW, OLD),
                   (STAGE + 'standard205-3/c', 3, OLD, NEW),
                   (STAGE + 'loose', 7, OLD, OLD))
        report = audit.audit(self.path, NOW)
        self.assertFalse(report['deletionAuthorized'])
        self.assertEqual(report['logicalBytes'], 31)
        stage = report['areas']['staging']
        self.assertEqual(stage['directories'], 3)
        self.assertEqual(stage['looseBytes'], 7)
        self.assertEqual(stage['olderWithoutObservedKeep']['7'], dict(directories=1, bytes=9))
        self.assertEqual(report['areas']['staging/operator-*']['bytes'], 21)
        self.assertNotIn('largest', stage)

    def test_nested_markers_case_and_bounded_output(self):
        self.write((STAGE + 'abc/.KEEP', 1, OLD, OLD),
                   (STAGE + 'abc/inner/.keep', 0, OLD, OLD),
                   (STAGE + 'DEF/inner/.keep', 8, OLD, OLD),
                   (STAGE + 'new/report', 2, OLD, '2027-01-01T00:00:00Z'))
        report = audit.audit(self.path, NOW, 'staging', 1)
        self.assertEqual(report['futureRows'], 1)
        stage = report['areas']['staging']
        self.assertEqual(stage['keep']['nestedOnly'], dict(directories=1, bytes=8))
        self.assertEqual(stage['keep']['direct'], dict(directories=1, bytes=1))
        self.assertEqual(stage['olderWithoutObservedKeep']['7']['directories'], 0)
        self.assertEqual([g['name'] for g in stage['largest']], ['def'])

    def test_csv_matches_direct_scan(self):
        root = self.path.parent / 'installation'
        files = [(STAGE + 'operator-id/task-checkpoint/data', 8),
                 (STAGE + 'standard205-id/target/output', 12),
                 (STAGE + 'standard205-id/.keep', 1),
                 ('cache/validation-v1/targets/tests/binary', 4), ('root-file', 2)]
        fixed = audit.timestamp('2039-01-01T00:00:00Z')
        for name, size in files:
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(b'x' * size)
            os.utime(path, (fixed.timestamp(), fixed.timestamp()))
        self.write(*[(name, size, fixed.isoformat().replace('+00:00', 'Z'),
                      fixed.isoformat().replace('+00:00', 'Z')) for name, size in files])
        live = audit.scan_tree(root, fixed)
        self.assertFalse(live.pop('scan')['partial'])
        self.assertEqual(live, audit.audit(self.path, fixed))
        self.assertEqual(live['stagingComponentBytes']['operator-*']['task-checkpoint'], 8)
        self.assertEqual(live['stagingComponentBytes']['standard205-*']['target'], 12)

    def test_target_age_uses_siblings_and_pins(self):
        self.write((STAGE + 'standard205-a/target/x', 9, OLD, OLD),
                   (STAGE + 'standard205-b/target/x', 7, OLD, OLD),
                   (STAGE + 'standard205-b/other', 1, OLD, NEW),
                   (STAGE + 'standard205-c/target/x', 11, OLD, OLD),
                   (STAGE + 'standard205-c/saved/.keep', 1, OLD, OLD))
        self.assertEqual(audit.audit(self.path, NOW)['standard205Targets'],
                         dict(runs=3, bytes=27, olderRunsWithoutKeep7d=1, targetBytesInThoseRuns=9))

    def test_shared_matches_names_only(self):
        root = self.path.parent / 'shared'
        (root / 'installed-updates' / 'id1').mkdir(parents=True)
        (root / 'standard205-id2').mkdir()
        (root / 'standard205-id2/data').write_bytes(b'123')
        (root / 'operator-extra').mkdir()
        (root / 'operator-extra/data').write_bytes(b'12')
        (root / 'operator-file').touch()
        self.write(*[(STAGE + name + '/file', 1, OLD, OLD) for name in
                     ('operator-id1', 'operator-extra', 'operator-file', 'standard205-id2')])
        compare = audit.audit(self.path, NOW, match_shared=root)['sharedComparison']
        self.assertEqual(compare['operator-*']['nameMatch']['directories'], 2)
        self.assertEqual(compare['operator-*']['noNameMatch']['directories'], 1)
        self.assertEqual(compare['standard205-*']['nameMatch']['directories'], 1)
        live = audit.scan_tree(root, NOW, shared=True)
        self.assertEqual(live['logicalBytes'], 5)
        self.assertEqual(live['areas']['standard205-*']['bytes'], 3)
        self.assertNotIn('staging', live['areas'])

    @unittest.skipIf(os.name == 'nt', 'POSIX link fixture')
    def test_symlink_and_special_file(self):
        root = self.path.parent / 'safe'
        root.mkdir()
        (root / 'ordinary').write_bytes(b'abc')
        (root / 'link').symlink_to(self.path.parent)
        os.mkfifo(root / 'pipe')
        with self.assertRaises(ValueError):
            audit.scan_tree(root / 'link')
        result = audit.scan_tree(root)
        self.assertTrue(result['scan']['partial'])
        self.assertEqual(result['scan']['skipped'], 2)
        self.assertNotIn('olderWithoutObservedKeep', result['areas']['root'])
        self.assertEqual(result['files'], 1)
        self.assertTrue(audit.linked(SimpleNamespace(st_mode=0, st_file_attributes=0x400)))

    def test_enumeration_failure_is_partial(self):
        with patch.object(os, 'scandir', side_effect=PermissionError):
            result = audit.scan_tree(self.path.parent)
        self.assertTrue(result['scan']['partial'])
        self.assertEqual(result['scan']['errors'], 1)
        self.assertFalse(result['deletionAuthorized'])

    def test_reject_partial_or_invalid_input(self):
        for rows in [[], [('a', 2, OLD)], [('a', -2, OLD, OLD)], [('../a', 2, OLD, OLD)],
                     [('a', 2, OLD, 'bad')], [('K:/a', 2, OLD, OLD)]]:
            self.write(*rows)
            with self.assertRaises(ValueError):
                audit.audit(self.path, NOW)
        self.path.write_text('Path,Bytes')
        with self.assertRaises(ValueError):
            audit.audit(self.path)


class RetentionReview(unittest.TestCase):
    def setUp(self):
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.csv = self.root / 'data.csv'

    def collect(self, rows):
        with self.csv.open('w', encoding='utf-8', newline='') as out:
            writer = csv.writer(out)
            writer.writerow(['Path', 'Bytes', 'Created', 'Modified'])
            for name, size, date in rows:
                writer.writerow([name, size, date, date])
        return retention.snapshot('csv', self.csv, NOW)

    def test_exclusive_groups_and_protected_state(self):
        snapshot = self.collect([
            (STAGE+'standard205-a/target/bin', 10, OLD),
            (STAGE+'standard205-a/report', 1, OLD),
            (STAGE+'standard205-b/target/test.sqlite-shm', 3, OLD),
            (STAGE+'standard205-c/target/bin', 7, OLD),
            (STAGE+'standard205-c/task.sqlite', 4, OLD),
            (STAGE+'standard205-d/target/bin', 5, OLD),
            (STAGE+'standard205-d/.keep', 0, OLD),
            (STAGE+'operator-2/task-checkpoint/s.sqlite', 1, OLD),
            ('runtime/update/id/exe', 2, OLD),
            ('runtime/state/tasks.db', 4, OLD),
            ('cache/validation-v1/targets/tests/debug/test.local.json', 8, OLD),
            ('cache/validation-v1/targets/runtime/file', 9, OLD)])
        r = retention.review(snapshot)
        self.assertEqual(r['files'], 12)
        self.assertEqual(r['logicalBytes'], 54)
        self.assertFalse(r['deletionAuthorized'])
        self.assertEqual(sum(g['bytes'] for g in r['decisions'].values()), 54)
        self.assertEqual(r['decisions']['target']['targetBytes'], 10)
        self.assertEqual(r['decisions']['target']['bytes'], 11)
        self.assertEqual(r['decisions']['cache']['bytes'], 9)
        self.assertEqual(r['decisions']['runtime']['groups'], 2)
        self.assertEqual(r['decisions']['operator']['groups'], 1)
        rows = retention.review(snapshot, 'state', top=5, targets_only=True)['largest']
        self.assertEqual([e['targetStateSeen'] for e in rows], [False, True])

    def test_local_state_markers_block_target_review(self):
        for marker in ('state.json', 'CONFIG.JSON', 'tasks.db-journal'):
            with self.subTest(marker=marker):
                data = self.collect([(STAGE + 'standard205-a/target/' + marker, 10, OLD)])
                result = retention.review(data, targets_only=True, top=1)
                self.assertEqual(set(result['decisions']), {'state'})
                self.assertTrue(result['largest'][0]['targetStateSeen'])

    def test_order_independent_pin_and_age(self):
        snapshot = self.collect([(STAGE+'standard205-a/target/bin', 10, OLD),
                                 (STAGE+'other/.keep', 0, OLD),
                                 (STAGE+'.keep', 0, NEW)])
        self.assertEqual(set(retention.review(snapshot)['decisions']), {'pin'})
        snapshot = self.collect([(STAGE+'standard205-a/target/bin', 10, OLD),
                                 (STAGE+'standard205-a/fresh', 1, NEW),
                                 (STAGE+'standard205-b/target/bin', 1, '2027-01-01T00:00:00Z')])
        self.assertEqual(set(retention.review(snapshot)['decisions']), {'recent', 'clock'})
        snapshot['scan']['errors'] = 1
        r = retention.review(snapshot, top=1)
        self.assertEqual(set(r['decisions']), {'incomplete'})
        self.assertIsNone(r['largest'][0]['ageDays'])
        self.assertTrue(r['partial'])

    def test_pin_families_and_nested_state(self):
        data = self.collect([('.winbridge/updater/archives/test-a/.keep', 0, OLD),
                             ('.winbridge/updater/archives/test-a/output', 32, OLD),
                             ('.winbridge/updater/archives/private/.keep', 2, OLD),
                             (STAGE+'other/nested/.keep', 1, OLD)])
        r = retention.review(data, 'pin')
        self.assertEqual(r['pinFamilies']['archives/test'], dict(groups=1, bytes=32))
        self.assertEqual(r['pinFamilies']['archives/other'], dict(groups=1, bytes=2))
        self.assertEqual(r['pinFamilies']['staging'], dict(groups=1, bytes=1))
        self.assertNotIn('private', json.dumps(r))

    def test_changes_and_pin_disappearance(self):
        before = self.collect([(STAGE+'a/.keep', 1, OLD), (STAGE+'b/file', 4, OLD)])
        after = self.collect([(STAGE+'a/file', 7, OLD), (STAGE+'c/.keep', 2, OLD)])
        diff = retention.compare(before, after, 1)
        for key in ('newGroups', 'absentGroups', 'newlyPinned', 'pinsNoLongerObserved'):
            self.assertEqual(diff[key], 1)
        self.assertEqual(diff['logicalBytesDelta'], 4)
        self.assertEqual(diff['largestChanges'][0]['deltaBytes'], 6)
        after['scan']['skipped'] = 1
        with self.assertRaises(ValueError):
            retention.compare(before, after, 1)

    def test_live_comparison_refuses_wrong_root(self):
        a = self.root / 'first'
        b = self.root / 'second'
        a.mkdir()
        b.mkdir()
        (a / 'delivery').mkdir()
        (a / 'delivery/x').write_bytes(b'data')
        os.utime(a / 'delivery/x', (0, 0))
        first = retention.snapshot('shared', a, NOW)
        self.assertEqual(retention.review(first)['logicalBytes'], 4)
        with self.assertRaises(ValueError):
            retention.compare(first, retention.snapshot('shared', b, NOW), 1)

    def test_malformed_index(self):
        data = self.collect([(STAGE+'a/file', 2, OLD)])
        data['entries'] *= 2
        with self.assertRaises(ValueError):
            retention.review(data)
        data['entries'].pop()
        data['entries'][0]['size'] = -1
        with self.assertRaises(ValueError):
            retention.review(data)

    def test_index_roundtrip_no_source_needed(self):
        self.collect([(STAGE+'a/report', 2, OLD), (STAGE+'b/report', 3, OLD)])
        index = self.root / 'index.json'
        command = [sys.executable, '-B', str(Path(retention.__file__))]
        create = [*command, '--csv', str(self.csv), '--as-of', '2026-12-31T22:31:27Z', '--save', str(index)]
        summary = subprocess.check_output(create)
        original = index.read_bytes()
        self.assertNotEqual(subprocess.run(create, capture_output=True).returncode, 0)
        self.assertEqual(index.read_bytes(), original)
        self.csv.unlink()
        query = [*command, '--index', str(index)]
        self.assertEqual(subprocess.check_output(query), summary)
        row = json.loads(subprocess.check_output([*query, '--contains', 'STAGING/A', '--top', '1']))
        self.assertEqual(row['logicalBytes'], 2)
        self.assertEqual(len(row['largest']), 1)
        self.assertNotEqual(subprocess.run([*query, '--apply'], capture_output=True).returncode, 0)
        self.assertNotEqual(subprocess.run([*command, '--scan', str(self.root), '--save',
                                            str(self.root / 'inside')], capture_output=True).returncode, 0)
        self.assertFalse((self.root / 'inside').exists())


if __name__ == '__main__':
    unittest.main()
