import importlib.util
from pathlib import Path
import unittest

s=importlib.util.spec_from_file_location('pair',Path(__file__).with_name('experiment-test-pair.py'))
m=importlib.util.module_from_spec(s);s.loader.exec_module(m)

class ResultsTests(unittest.TestCase):
    text='running 2 tests\ntest a ... ok\ntest b ... ignored, helper\ntest result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.0s\n'
    def test_complete(self):
        self.assertEqual(m.results(self.text,['a','b'],0),{'a':'ok','b':'ignored'})
    def test_nonzero_missing_duplicate_or_false_summary(self):
        for text,names,code in [(self.text,['a','b'],1),(self.text,['a','c'],0),
                (self.text.replace('test b','test a'),['a','b'],0),
                (self.text.replace('1 passed','2 passed'),['a','b'],0),
                (self.text+self.text,['a','b'],0),
                (self.text.replace('test a ... ok','test a ... FAILED'),['a','b'],0)]:
            with self.subTest(text=text,names=names,code=code):
                with self.assertRaises(ValueError):m.results(text,names,code)

if __name__=='__main__':unittest.main()
