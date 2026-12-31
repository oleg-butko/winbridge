import csv
from pathlib import Path
import tempfile
import unittest

import storage_audit as audit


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

    def test_reject_partial_or_invalid_input(self):
        for rows in [[], [('a', 2, OLD)], [('a', -2, OLD, OLD)], [('../a', 2, OLD, OLD)],
                     [('a', 2, OLD, 'bad')], [('K:/a', 2, OLD, OLD)]]:
            self.write(*rows)
            with self.assertRaises(ValueError):
                audit.audit(self.path, NOW)
        self.path.write_text('Path,Bytes')
        with self.assertRaises(ValueError):
            audit.audit(self.path)


if __name__ == '__main__':
    unittest.main()
