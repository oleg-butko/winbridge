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
fixtures = load('main33_fixture', 'update-native-test-fixtures.py')


class Admission(unittest.TestCase):
    def test_entire_coherent_graph_without_mocks_and_all_corruption_audits(self):
        values = list(fixtures.two_generations())
        # Real ready manifests also include optional build diagnostics. An audit
        # must require its 48 factual inputs, not every unrelated log file.
        values[5]['optional-build-diagnostics.log'] = b'optional diagnostic\n'
        result = p.audit(*values)
        self.assertTrue(result['fullMain33'])
        self.assertEqual(result['negativeAudits'],95)
        self.assertEqual(len(set(result['finalizationCommandIds'])),2)
        self.assertTrue(result['production']['legacyFallbackRefused'])
        self.assertFalse(result['production']['productionAdmissionPassed'])
        self.assertFalse(result['installedRuntimeApplied'])

    def test_duplicate_barrier_fields_and_coherently_rebound_shutdown_refused(self):
        values = list(fixtures.two_generations())
        name = 'None-activation-state-before_release.json'
        values[5][name] = b'{"schemaVersion":1,'+values[5][name][1:]
        with self.assertRaises(ValueError):
            p.verify(*values)
        values = list(fixtures.two_generations()); second = values[0]['cases'][0]['secondWorkflow']
        second['beforeReplacement']['root']['request']['source'] = values[2]
        with self.assertRaises(ValueError):
            p.verify(*values)

    def test_separate_support_ledger_passes_all_existing_policy_audits(self):
        values = fixtures.two_generations()
        negative = p.pipeline.read_json(values[5],'main33-production-refusal-proof.json')
        count = p.support.audit(negative,values[1],values[3],p.f.windows_path(values[4]['runDirectory']).parent,
                               expected_schema=25,production=True,worker_schema=19)
        self.assertEqual(count,38)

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
