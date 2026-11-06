"""Check effective CLI selection and fail-closed full-scenario admission."""
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
loader = importlib.util.spec_from_file_location('updater_check', ROOT/'scripts/check-updater.py')
check = importlib.util.module_from_spec(loader)
loader.loader.exec_module(check)


class UpdaterDevelopmentChecks(unittest.TestCase):
    def test_default_command_selects_only_worker_updater_and_helpers(self):
        result = subprocess.run([sys.executable, str(ROOT/'scripts/check-updater.py'), '--dry-run'],
                                check=True, capture_output=True, text=True)
        plan = json.loads(result.stdout)
        self.assertEqual(plan['mode'], 'updater-dev')
        self.assertEqual(plan['components'], ['worker','updater','fixture'])
        self.assertFalse(plan['desktop'])
        self.assertFalse(plan['endToEndUpdateValidated'])
        self.assertEqual({x['executable'] for x in plan['commands']}, {'cargo'})
        for row in plan['commands']:
            self.assertNotIn('--workspace', row['arguments'])
            self.assertNotIn('winbridge-controller', row['arguments'])
            self.assertNotIn('winbridge-desktop', row['arguments'])
        self.assertEqual({r['name'] for r in plan['commands']},
                         {'build','updater-unit-tests','worker-update-control','worker-runtime-startup','updater-bootstrap-support-cli'})

    def test_stateless_bootstrap_cli_is_selected_for_daily_and_windows_full_checks(self):
        for mode,platform in (('updater-dev','local'),('updater-dev','windows'),('full','windows')):
            with self.subTest(mode=mode,platform=platform):
                plan=check.plan(mode,platform)
                query,=[row for row in plan['commands'] if row['name']=='updater-bootstrap-support-cli']
                args=query['arguments']
                self.assertEqual(query['executable'],'cargo')
                self.assertEqual(args[:3],['test','-p','winbridge-update'])
                self.assertEqual(args[5:],['--test','bootstrap_support_cli','--locked','--offline'])
                self.assertNotIn('--ignored',args)
                self.assertNotIn('--no-run',args)

    def test_full_is_explicit_and_adds_whole_workspace_and_ui(self):
        plan = check.plan('full','local')
        self.assertFalse(plan['desktop'])
        self.assertTrue(plan['desktopRequiredOnWindows'])
        self.assertIn('--workspace',plan['commands'][0]['arguments'])
        self.assertIn('build:ui', [r['name'] for r in plan['commands']])
        self.assertFalse(plan['endToEndUpdateValidated'])

    def test_full_main_scenario_rejects_default_before_reading_inputs_or_connecting(self):
        result = subprocess.run([sys.executable, str(ROOT/'scripts/run-update-service-main-native.py'),
            '--source-archive','nonexistent','--target-archive','nonexistent',
            '--test-runtime-directory','nonexistent','--controller-config','nonexistent',
            '--controller-binary','nonexistent'],capture_output=True,text=True)
        self.assertEqual(result.returncode,2)
        self.assertIn('requires --mode full', result.stderr)
        self.assertNotIn('FileNotFoundError', result.stderr)

    def test_unknown_acceptance_cannot_trigger_a_second_submission(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d)/'run-info.json'
            path.write_text(json.dumps({'taskId':None}))
            with self.assertRaisesRegex(ValueError,'Acceptance unknown'):
                check.observe(path)


if __name__ == '__main__':
    unittest.main()
