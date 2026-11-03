"""Synthetic negative audits; never evidence of native timing or ownership."""
import copy
import importlib.util
from pathlib import Path
import unittest


def load(name, file):
    s = importlib.util.spec_from_file_location(name, Path(__file__).with_name(file))
    module = importlib.util.module_from_spec(s); s.loader.exec_module(module)
    return module


p = load('owner_reader', 'verify-journal-owner-profile.py')
base = load('historical_fixture', 'test-journal-startup-profile.py')


def fixture():
    report, proof, files, meta, pin = base.ReaderTests().fixture()
    for data in (report, proof):
        data.update(kind='disposable_journal_owner_profile', originalWriterOpened=False,
                    originalOwnerCreated=False, disposableCopiesOnly=True)
    report.update(writerOpened=True, ownerCreated=True)
    proof.update(supervisorAdvanced=False, installation=dict(schemaVersion=25, ownerEpoch=4, scopeSha256='a' * 64))
    for key in ('writerOpened', 'ownerCreated', 'physicalGrantCreated', 'snapshot'):
        proof.pop(key)
    proof['samples'] = [dict(round=i, operation=op, elapsedNs=10000 if op == p.OPERATIONS[0] else 5000,
                            prefixLoads=2 if op == p.OPERATIONS[0] else 1, ownerEpoch=5,
                            historyUnchanged=True, nativeLockReleased=True)
                        for i in range(3) for op in (p.OPERATIONS if i % 2 == 0 else p.OPERATIONS[::-1])]
    report['commands'][0]['arguments'][-4] = p.TEST
    report['commands'].insert(0, dict(executable='cargo', exitCode=0, log='journal-owner-guards.log',
        arguments=['test', '-p', 'winbridge-update', '--features', 'bundled-sqlite', '--lib', 'journal::existing_owner::tests::', '--locked', '--offline', '--', '--test-threads=1', '--nocapture']))
    files['journal-owner-guards.log'] = ('running 8 tests\n' + ''.join(
        'test journal::existing_owner::tests::' + name + ' ... ok\n' for name in p.GUARDS)
        + 'test result: ok. 8 passed; 0 failed; 0 ignored;\n').encode()
    files['journal-startup.log'] = files['journal-startup.log'].replace(base.p.TEST.encode(), p.TEST.encode())
    return report, proof, files, meta, pin


class ReaderTests(unittest.TestCase):
    def test_paired_result_never_claims_live_startup(self):
        result = p.validate(*fixture())
        self.assertEqual(result['medianReductionPercent'], 50)
        self.assertFalse(result['startupProved'])
        self.assertFalse(result['originalOwnerCreated'])

    def test_reference_build_effects_and_native_selection_remain_required(self):
        for change in (
            lambda a: a[0].update(originalWriterOpened=True),
            lambda a: a[1].update(originalOwnerCreated=True),
            lambda a: a[1].update(supervisorAdvanced=True),
            lambda a: a[1]['build'].update(sourceDirty=True),
            lambda a: a[0]['copiedFiles'][0].update(originalIdentity='other'),
            lambda a: a[1].update(databaseSha256='f' * 64),
            lambda a: a[0]['commands'][1]['arguments'].remove('--exact'),
            lambda a: a[2].update({'journal-owner-guards.log': a[2]['journal-owner-guards.log'] * 2}),
            lambda a: a[2].update({'journal-owner-guards.log': a[2]['journal-owner-guards.log'].replace(p.GUARDS[0].encode(), b'other')}),
            lambda a: a[2].update({'journal-startup.log': a[2]['journal-startup.log'] * 2}),
        ):
            args = fixture(); change(args)
            with self.assertRaises(ValueError):
                p.validate(*args)

    def test_paired_order_prefix_checks_fencing_and_cleanup_cannot_be_omitted(self):
        for key, value in (('round', True), ('operation', 'other'), ('elapsedNs', True), ('elapsedNs', 0),
                           ('prefixLoads', True), ('prefixLoads', 0), ('ownerEpoch', 4),
                           ('historyUnchanged', False), ('nativeLockReleased', False)):
            args = fixture(); args[1]['samples'][0][key] = value
            with self.subTest(key=key, value=value), self.assertRaises(ValueError):
                p.validate(*args)
        for change in (lambda s: s.pop(), lambda s: s.append(copy.deepcopy(s[0])), lambda s: s.reverse()):
            args = fixture(); change(args[1]['samples'])
            with self.assertRaises(ValueError):
                p.validate(*args)

    def test_slower_result_is_reported_without_fabricating_a_speedup(self):
        args = fixture()
        for sample in args[1]['samples']:
            if sample['operation'] == 'existing_owned':
                sample['elapsedNs'] = 20000
        self.assertEqual(p.validate(*args)['medianReductionPercent'], -100)


if __name__ == '__main__':
    unittest.main()
