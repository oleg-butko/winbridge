"""CLI contract isolation; these commands never open a controller connection."""
import importlib.util
import inspect
from pathlib import Path
import subprocess
import sys
import unittest
ROOT=Path(__file__).resolve().parent

class Wiring(unittest.TestCase):
    def test_parent5_requires_all_three_sources_and_an_explicit_candidate(self):
        for script in ['run-update-original-session-native.py','verify-update-original-session-native.py']:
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

    def test_legacy_runner_modes_stay_explicit_and_default_false(self):
        spec=importlib.util.spec_from_file_location('parent5_runner',ROOT/'run-update-service-main-native.py')
        module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
        for parameter in inspect.signature(module.main).parameters.values():
            self.assertIs(parameter.default,False,parameter.name)

if __name__=='__main__':unittest.main()
