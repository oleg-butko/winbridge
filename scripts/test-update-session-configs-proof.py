import importlib.util,json,unittest
from pathlib import Path
s=importlib.util.spec_from_file_location('config_reader',Path(__file__).with_name('update-session-configs-proof.py'))
p=importlib.util.module_from_spec(s);s.loader.exec_module(p)

class ConfigReader(unittest.TestCase):
    def test_exact_windows_units_and_corruptions(self):
        log=('running 3 tests\n'+''.join('test bootstrap::configs::tests::'+t+' ... ok\n' for t in p.TESTS)
             +'test result: ok. 3 passed; 0 failed; 0 ignored;\n').encode()
        command=dict(name='session-configs',log='session-configs.log',executable='cargo',arguments=p.ARGS,exitCode=0)
        files={'report.json':json.dumps(dict(commands=[command])).encode(),'session-configs.log':log}
        result=p.audit(files,None,None)
        self.assertEqual(result['negativeAudits'],6)
        self.assertTrue(result['configurationPinsProved'])
        self.assertFalse(result['originalWorkerSessionProved'])
        with self.assertRaises(ValueError):p.audit(dict(files,**{'extra.log':b''}),None,None)
        with self.assertRaises(ValueError):p.selections([command],dict(files,**{'session-configs.log':log.replace(p.TESTS[0].encode(),b'foreign_test')}))

if __name__=='__main__':unittest.main()
