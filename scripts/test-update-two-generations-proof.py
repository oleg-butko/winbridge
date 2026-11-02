"""Main33 admission boundaries; completed Main32 never supplies a second cycle."""
import importlib.util
import copy
from pathlib import Path
import unittest


def load(name, file):
    spec = importlib.util.spec_from_file_location(name, Path(__file__).with_name(file))
    module = importlib.util.module_from_spec(spec); spec.loader.exec_module(module)
    return module


p = load('two_generations_reader', 'update-two-generations-proof.py')
base = load('main32_fixture', 'test-update-activation-bootstrap-proof.py')


class Admission(unittest.TestCase):
    def test_separate_refusal_requires_original_job_root_exit_and_readers(self):
        worker = dict(processId=10, birth='1000', sessionId=1, hostId='fixture-host')
        name = 'WinBridge-support-main-validation-11111111-1111-4111-8111-111111111111'
        value = dict(beforeCleanup=dict(worker=dict(process=worker), before=dict(update=dict(updateId='22222222-2222-4222-8222-222222222222'))),
                     ownedFixtureJob=p.sentinel.identity(worker, name), ownedJobEmpty=True, originalMainExited=True, readersFinished=True)
        p.verify_production_refusal_cleanup(value, {'33333333-3333-4333-8333-333333333333'})
        for key, bad in (('ownedJobEmpty', False), ('originalMainExited', 1), ('readersFinished', False),
                         ('ownedFixtureJob', dict(value['ownedFixtureJob'], creationTime=1001)),
                         ('ownedFixtureJob', dict(value['ownedFixtureJob'], jobName='foreign'))):
            edited = copy.deepcopy(value); edited[key] = bad
            with self.subTest(key=key), self.assertRaises(ValueError):
                p.verify_production_refusal_cleanup(edited, set())
        with self.assertRaises(ValueError):
            p.verify_production_refusal_cleanup(value, {'22222222-2222-4222-8222-222222222222'})

    def test_three_pins_and_both_completed_prefixes_are_required(self):
        proof, source, target, reservation = base.fixture()
        c = dict(sourceCommit='6'*40, manifestSha256='7'*64)
        with self.assertRaises(KeyError):
            p.verify(proof, source, target, c, reservation, {}, {}, 'a'*64)
        proof['secondTarget'] = c
        with self.assertRaises(ValueError):
            p.verify(proof, source, target, c, reservation, {}, {}, 'a'*64)
        proof['kind'] = p.KIND
        # Even a correctly scoped first prefix cannot replace the absent W2.
        with self.assertRaises(KeyError):
            p.verify(proof, source, target, c, reservation, {}, {}, 'a'*64)
        for pin in (source, target):
            proof['secondTarget'] = pin
            with self.assertRaises(ValueError):
                p.verify(proof, source, target, pin, reservation, {}, {}, 'a'*64)

    def test_exact_single_execution_of_both_declared_scenarios(self):
        for selected in (p.TEST, p.REFUSAL_TEST):
            args = ['test','-p','winbridge-worker','--features','bundled-sqlite,update-validation',
                '--test','update_shutdown','--locked','--offline','--','--exact',selected,'--ignored','--test-threads=1','--nocapture']
            log = 'running 1 test\ntest '+selected+' ... progress\nok\ntest result: ok. 1 passed; 0 failed; 0 ignored;\n'
            p.verify_selection(dict(arguments=args), log, selected)
            for bad in (log+log, log.replace('running 1 test', 'running 2 tests'),
                        log.replace(selected, p.bootstrap.TEST), log.replace('1 passed', '0 passed'), log.replace('0 ignored', '1 ignored')):
                with self.assertRaises(ValueError):
                    p.verify_selection(dict(arguments=args), bad, selected)
            for bad in (args+['--skip',selected], args[:-1], [x.replace(selected,p.bootstrap.TEST) for x in args]):
                with self.assertRaises(ValueError):
                    p.verify_selection(dict(arguments=bad), log, selected)

    def test_no_inferred_or_legacy_profile(self):
        self.assertEqual(p.profile_schemas(p.PROFILE), (19,25))
        for profile in (True, None, 'auto', 'worker19-updater24'):
            with self.assertRaises(ValueError):
                p.profile_schemas(profile)


if __name__ == '__main__':
    unittest.main()
