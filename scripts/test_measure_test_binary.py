import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('measure', Path(__file__).with_name('measure-test-binary.py'))
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)


class TestTimingEvidence(unittest.TestCase):
    def test_selection_and_ignored_reason(self):
        self.assertEqual(m.selected_names('a::one: test\r\na::two: test\r\n'), {'a::one', 'a::two'})
        self.assertEqual(m.completion('test a::two ... ignored, native helper'), ('a::two', 'ignored'))
        self.assertIsNone(m.completion('test result: ok. 2 passed; 0 failed;'))

    def test_missing_duplicate_and_failure_cannot_pass(self):
        rows = [dict(name='a', status='ok')]
        for expected, actual, code in (({'a','b'}, rows, 0), ({'a'}, rows*2, 0),
                                      ({'a'}, rows, 1), ({'a'}, [dict(name='a',status='ignored')], 0)):
            with self.assertRaises(ValueError):
                m.validate(expected, actual, code)

    def test_complete_set_with_ignored_helpers(self):
        m.validate({'a','helper'}, [dict(name='a',status='ok'), dict(name='helper',status='ignored')], 0)


if __name__ == '__main__':
    unittest.main()
