"""Test strict execution accounting for the schema26 model gate."""
import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('model_suite', Path(__file__).with_name('native-model-suite-proof.py'))
model = importlib.util.module_from_spec(spec)
spec.loader.exec_module(model)


class Execution(unittest.TestCase):
    def test_required_tests_run_and_only_the_declared_helper_is_ignored(self):
        log = (
            'running 3 tests\n'
            'test journal::finalization::new_regression ... ok\n'
            'test journal::finalization::older_regression ... ok\n'
            'test runtime::finalization::helper ... ignored, separate native child\n'
            'test result: ok. 2 passed; 0 failed; 1 ignored; 0 filtered out;\n')
        contract = dict(required=('journal::finalization::new_regression',),
                        ignored=('runtime::finalization::helper',))
        self.assertEqual(model.verify(log, 'finalization', **contract), dict(passed=2, ignored=1))
        bad_logs = [
            log + log,
            log.replace('new_regression', 'unrelated_regression'),
            log.replace('older_regression', 'new_regression'),
            log.replace('2 passed; 0 failed', '1 passed; 1 failed'),
            log.replace('running 3 tests', 'running 4 tests'),
            log.replace('1 ignored;', '0 ignored;'),
            log.replace('runtime::finalization::helper', 'runtime::finalization::other'),
            log.replace('older_regression ... ok', 'older_regression ... ignored'),
            log.replace('test journal::finalization::older_regression', 'test journal::unrelated'),
        ]
        for changed in bad_logs:
            with self.subTest(log=changed), self.assertRaises(ValueError):
                model.verify(changed, 'finalization', **contract)


if __name__ == '__main__':
    unittest.main()
