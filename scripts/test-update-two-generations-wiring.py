"""Main33 wiring contracts; neither CLI parsing nor these DTOs execute Windows."""
import copy
import importlib.util
import inspect
from io import BytesIO
from pathlib import Path
import subprocess
import sys
import unittest
from zipfile import ZipFile


def load(name,file):
    spec=importlib.util.spec_from_file_location(name,Path(__file__).with_name(file))
    module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    return module


p=load('main33_wiring','update-two-generations-proof.py')


def boundaries():
    commands=[];files={}
    for name,selected,names in p.BOUNDARIES:
        commands.append(dict(name=name,arguments=['test','-p','winbridge-worker','--features','bundled-sqlite,update-validation',
            '--test',selected,'--locked','--offline','--','--test-threads=1','--nocapture'],log=name+'.log'))
        files[name+'.log']=('running '+str(len(names))+' tests\n'+''.join('test '+n+' ... ok\n' for n in names)
            +'test result: ok. '+str(len(names))+' passed; 0 failed; 0 ignored;\n').encode()
    command=dict(name='main33-production-refusal',arguments=['test','-p','winbridge-worker','--features','bundled-sqlite,update-validation',
        '--test','update_shutdown','--locked','--offline','--','--exact',p.REFUSAL_TEST,'--ignored','--test-threads=1','--nocapture'],log='refusal.log')
    commands.append(command)
    files['refusal.log']=('running 1 test\ntest '+p.REFUSAL_TEST+' ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored;\n').encode()
    return commands,files


class Wiring(unittest.TestCase):
    def test_resident_boundary_and_refusal_drivers_follow_the_producer(self):
        verifier = load('main33_verifier', 'verify-update-service-main-native.py')
        name = 'pending_receiver_data_require_original_resident_receipt_and_exact_unconfirmed_decision'
        for current in (False, True):
            archive = BytesIO()
            with ZipFile(archive, 'w') as source:
                source.writestr('winbridge/apps/update/src/journal/activation_finalization/tests.rs',
                                f'fn {name}() {{}}' if current else '')
                driver = 'Some(1)' if current else 'None'
                source.writestr('winbridge/crates/protocol/src/update/updater_compatibility.rs',
                                f'pub fn implemented_windows() -> Self {{\n'
                                f'    activation: {driver},\n'
                                f'    controller_confirmation: {driver},\n'
                                f'    desktop_update: {driver},\n'
                                f'}}\npub fn unavailable() -> Self {{}}\n')
            expected = ('journal::activation_finalization::tests::' + name,) if current else ()
            self.assertEqual(verifier.main33_resident_model_extra(archive), expected)
            self.assertEqual(verifier.main33_production_driver_contracts(archive),
                             (1, 1, 1) if current else (None, None, None))

    def test_startup_budgets_follow_the_coordinator_and_candidate_for_each_cycle(self):
        verifier = load('main33_verifier', 'verify-update-service-main-native.py')

        def archive(extended, default=480_000):
            buffer = BytesIO()
            with ZipFile(buffer, 'w') as source:
                policy = (f'pub const STARTUP_TIMEOUT_MS: u64 = {default:_};\n'
                          'pub const LEGACY_STARTUP_TIMEOUT_MS: u64 = 300_000;\n'
                          if extended else 'pub const STARTUP_TIMEOUT_MS: u64 = 240_000;\n')
                source.writestr('winbridge/apps/update/src/activation.rs', policy)
                markers = '"--activation-startup-support" STARTUP_BUDGET_MARKER' if extended else ''
                if default == 1_200_000:
                    markers += ' "--activation-startup-support-v2" STARTUP_BUDGET_MARKER_V2'
                source.writestr('winbridge/apps/worker/src/main.rs', markers)
            return buffer

        old, current = archive(False), archive(True)
        self.assertEqual(verifier.main33_startup_timeouts(current, old, old), (300000, 240000))
        self.assertEqual(verifier.main33_startup_timeouts(old, current, current), (240000, 480000))
        self.assertEqual(verifier.main33_startup_timeouts(current, current, current), (480000, 480000))

        latest = archive(True, 600_000)
        v2 = archive(True, 1_200_000)
        self.assertEqual(verifier.main33_startup_timeouts(latest, v2, v2), (600000, 1200000))
        self.assertEqual(verifier.main33_startup_timeouts(v2, latest, v2), (600000, 1200000))
        self.assertEqual(verifier.main33_startup_timeouts(v2, old, v2), (300000, 1200000))
        self.assertEqual(verifier.main33_startup_timeouts(current, latest, latest), (480000, 600000))
        self.assertEqual(verifier.main33_startup_timeouts(latest, old, latest), (300000, 600000))
        with self.assertRaises(ValueError):
            verifier.main33_startup_timeouts(archive(True, 600_001), latest, latest)

    def test_exact_preliminary_methods_and_independent_refusal(self):
        commands,files=boundaries();p.verify_two_generation_boundaries(commands,files)
        for index in range(len(commands)):
            with self.subTest(missing=commands[index]['name']),self.assertRaises(ValueError):
                p.verify_two_generation_boundaries(commands[:index]+commands[index+1:],files)
            with self.subTest(repeated=commands[index]['name']),self.assertRaises(ValueError):
                p.verify_two_generation_boundaries(commands+[commands[index]],files)
        for name,_,names in p.BOUNDARIES:
            filename=name+'.log'
            for bad in (files[filename]*2,files[filename].replace(names[0].encode(),b'other_test'),
                        files[filename].replace(b'0 ignored',b'1 ignored')):
                logs=dict(files,**{filename:bad})
                with self.subTest(name=name),self.assertRaises(ValueError):
                    p.verify_two_generation_boundaries(commands,logs)
        bad=copy.deepcopy(commands);bad[-1]['arguments'][11]=p.bootstrap.TEST
        with self.assertRaises(ValueError):
            p.verify_two_generation_boundaries(bad,files)

    def test_new_mode_is_explicit_and_all_legacy_defaults_remain_false(self):
        for name in ('run-update-service-main-native.py','verify-update-service-main-native.py'):
            module=load(name,name)
            for key in ('controller','lifetime','ready_loss','resident','finalization','keeper','bootstrap','two_generations'):
                self.assertIs(inspect.signature(module.main).parameters[key].default,False)

    def test_three_archive_cli_has_a_distinct_entry_and_legacy_rejects_it(self):
        for name in ('run-update-two-generations-main-native.py','verify-update-two-generations-main-native.py'):
            result=subprocess.run([sys.executable,str(Path(__file__).with_name(name)),'--help'],capture_output=True,text=True)
            self.assertEqual(result.returncode,0,result.stderr)
            self.assertIn('--second-target-archive SECOND_TARGET_ARCHIVE',result.stdout)
        for name in ('run-update-bootstrap-main-native.py','verify-update-bootstrap-main-native.py'):
            arguments=['--source-archive','unused','--target-archive','unused']
            if name.startswith('run-'):
                arguments+=['--cache-run','unused','--test-runtime-directory','unused','--controller-config','unused','--controller-binary','unused']
            else:
                arguments+=['--run-info','unused']
            result=subprocess.run([sys.executable,str(Path(__file__).with_name(name)),*arguments,'--second-target-archive','unused'],capture_output=True,text=True)
            self.assertEqual(result.returncode,2)
            self.assertIn('unrecognized arguments: --second-target-archive',result.stderr)


if __name__ == '__main__':
    unittest.main()
