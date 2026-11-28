import importlib.util
from pathlib import Path
import unittest
import contextlib
import io
import json
import os
import tempfile
from types import SimpleNamespace
from unittest.mock import patch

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

@unittest.skipIf(os.name == 'nt', 'Local POSIX fake-executable harness')
class ProcessTests(unittest.TestCase):
    def check_pair(self, fail_paired, order=None):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory);groups=[]
            for name in ('updater-unit-tests','worker-update-control'):
                image=root/(name+'.py')
                image.write_text("#!/usr/bin/env python3\n"+'''import pathlib,sys,time
p=pathlib.Path(__file__)
if '--list' in sys.argv:
 print('a: test\\nb: test');sys.exit(0)
state=p.with_suffix('.count')
n=int(state.read_text())+1 if state.exists() else 1
state.write_text(str(n))
time.sleep(0.15 if p.stem=='worker-update-control' else 0.01)
if FAIL_PAIRED and n==2 and p.stem=='updater-unit-tests':
 print('running 2 tests\\ntest a ... FAILED');sys.exit(1)
print('running 2 tests\\ntest a ... ok\\ntest b ... ignored, helper\\ntest result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.1s')
p.with_suffix('.finished').write_text(str(n))
'''.replace('FAIL_PAIRED',str(fail_paired)))
                image.chmod(0o755)
                groups.append(dict(name=name,executable=str(image),sha256=m.digest(image),
                    arguments=[] if name=='updater-unit-tests' else ['update_control::tests'],
                    referenceResults={'a':'ok','b':'ignored'}))
            output=root/'result'
            plan=dict(cwd=str(root),groups=groups)
            if order is not None:plan['order']=order
            with patch.object(m.shutil,'disk_usage',return_value=SimpleNamespace(free=10*1024**3)),contextlib.redirect_stdout(io.StringIO()):
                if fail_paired:
                    with self.assertRaises(ValueError):m.experiment(plan,output)
                else:m.experiment(plan,output)
            report=json.loads((output/'report.json').read_text())
            self.assertEqual(report['passed'],not fail_paired)
            self.assertEqual((root/'worker-update-control.finished').read_text(),'2')
            if not fail_paired:
                self.assertEqual(len(report['stages']),2)
                self.assertEqual([r['mode'] for r in report['stages']],order or ['serial','paired'])
                self.assertEqual(report['stages'][0]['groups'][0]['results'],{'a':'ok','b':'ignored'})

    def test_serial_and_paired_use_same_complete_selection(self):self.check_pair(False)
    def test_paired_failure_waits_for_other_process(self):self.check_pair(True)
    def test_reversed_order(self):self.check_pair(False,['paired','serial'])

if __name__=='__main__':unittest.main()
