"""CLI contract isolation; these commands never open a controller connection."""
import importlib.util
import inspect
import json
import tempfile
from pathlib import Path
import subprocess
import sys
import unittest
ROOT=Path(__file__).resolve().parent

class Wiring(unittest.TestCase):
    def test_parent5_requires_all_three_sources_and_an_explicit_candidate(self):
        for script in ['run-update-original-session-native.py','run-update-original-admitted-session-native.py','verify-update-original-session-native.py']:
            result=subprocess.run([sys.executable,str(ROOT/script),'--help'],capture_output=True,text=True)
            self.assertEqual(result.returncode,0,result.stderr)
            self.assertIn('--second-target-archive SECOND_TARGET_ARCHIVE',result.stdout)
        result=subprocess.run([sys.executable,str(ROOT/'run-update-original-session-native.py'),
            '--mode','full','--source-archive','unused','--target-archive','unused',
            '--candidate-input','unused','--test-runtime-directory','unused',
            '--controller-config','unused','--controller-binary','unused'],capture_output=True,text=True)
        self.assertEqual(result.returncode,2)
        self.assertIn('--second-target-archive',result.stderr)

    def test_legacy_modes_reject_original_candidate_before_any_dispatch(self):
        for script in ['run-update-bootstrap-main-native.py','run-update-two-generations-main-native.py']:
            arguments=['--mode','full','--source-archive','unused','--target-archive','unused',
                '--test-runtime-directory','unused','--controller-config','unused','--controller-binary','unused']
            if 'two-generations'in script:arguments+=['--second-target-archive','unused']
            result=subprocess.run([sys.executable,str(ROOT/script),*arguments,'--candidate-input','unused'],capture_output=True,text=True)
            self.assertEqual(result.returncode,2)
            self.assertIn('unrecognized arguments: --candidate-input',result.stderr)

    def test_candidate_mode_is_checked_locally_and_duplicate_json_is_rejected(self):
        spec=importlib.util.spec_from_file_location('admitted_candidate_runner',ROOT/'run-update-service-main-native.py')
        module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/'candidate.json'
            path.write_text('{}')
            self.assertEqual(module.original_candidate(path,admitted=False),{})
            with self.assertRaises(ValueError):module.original_candidate(path,admitted=True)
            path.write_text(json.dumps({'firstMode':'admitted_before_source'}))
            self.assertEqual(module.original_candidate(path,admitted=True)['firstMode'],'admitted_before_source')
            with self.assertRaises(ValueError):module.original_candidate(path,admitted=False)
            for raw in ['{"firstMode":null}','{"firstMode":"admitted_before_source","firstMode":"no_sql_attempt"}',
                '{"source":{"sourceCommit":"first","sourceCommit":"second"}}','null','[]','x'*65537]:
                path.write_text(raw)
                with self.subTest(raw=raw[:50]),self.assertRaises(ValueError):module.original_candidate(path,admitted=False)

    def test_legacy_runner_modes_stay_explicit_and_default_false(self):
        spec=importlib.util.spec_from_file_location('parent5_runner',ROOT/'run-update-service-main-native.py')
        module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
        for parameter in inspect.signature(module.main).parameters.values():
            self.assertIs(parameter.default,False,parameter.name)

if __name__=='__main__':unittest.main()
