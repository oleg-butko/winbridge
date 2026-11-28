import copy
import importlib.util
import json
from pathlib import Path
import unittest

root=Path(__file__).resolve().parent
s=importlib.util.spec_from_file_location('check',root/'check-updater.py');check=importlib.util.module_from_spec(s);s.loader.exec_module(check)
s=importlib.util.spec_from_file_location('prebuilt',root/'prebuilt-test-report.py');prebuilt=importlib.util.module_from_spec(s);s.loader.exec_module(prebuilt)

class PrebuiltReports(unittest.TestCase):
    def fixture(self,name):
        profile=json.loads(check.PROFILES.read_text())['modes']['updater-dev']
        spec=next(s for s in profile['tests'] if s['name']==name)
        target,filters=prebuilt.PAIRED[name];image='K:\\cache\\'+target+'.exe'
        command=dict(name=name,kind='prebuilt-libtest',compileCommand=name+'-compile',
            arguments=filters+['--test-threads=1'],exitCode=0,executable=image,imageSha256='a'*64,
            stdout=name+'.jsonl',stderr=name+'.log',testList=name+'.list.log',selectedTests=['a','b'],
            elapsedMs=100,testArrival=dict(startedMs=1,results=[dict(name='a',outcome='ok',atMs=10),dict(name='b',outcome='ignored',atMs=20)]))
        compile=dict(name=name+'-compile',executable='cargo.exe',arguments=spec['arguments']+['--no-run','--message-format=json'],exitCode=0,stdout=name+'-compile.jsonl')
        artifact=dict(reason='compiler-artifact',target=dict(name=target,kind=['lib']),profile=dict(test=True),executable=image)
        files={name+'.jsonl':b'running 2 tests\ntest a ... ok\ntest b ... ignored, helper\ntest result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.1s\n',name+'.log':b'',name+'.list.log':b'a: test\nb: test\n',
            name+'-compile.jsonl':(json.dumps(artifact)+'\n'+json.dumps(dict(reason='build-finished',success=True))).encode()}
        return command,compile,spec,files

    def test_valid(self):
        for name in prebuilt.PAIRED:prebuilt.verify(*self.fixture(name))

    def test_incomplete_or_changed_evidence_refused(self):
        for name in prebuilt.PAIRED:
            for fault in ('ignored','wrong-exe','compile-filter','compile-failed','bool-exit','missing-list','changed-list','duplicate-result','summary','backwards-clock','changed-artifact','duplicate-artifact','missing-finish'):
                command,compile,spec,files=self.fixture(name)
                if fault=='ignored':command['arguments'].append('--ignored')
                elif fault=='wrong-exe':command['executable']='K:\\other.exe'
                elif fault=='compile-filter':compile['arguments'].append('other')
                elif fault=='compile-failed':compile['exitCode']=1
                elif fault=='bool-exit':command['exitCode']=False
                elif fault=='missing-list':del files[command['testList']]
                elif fault=='changed-list':files[command['testList']]=b'a: test\nc: test\n'
                elif fault=='duplicate-result':files[command['stdout']]=files[command['stdout']].replace(b'test b ...',b'test a ...')
                elif fault=='summary':files[command['stdout']]=files[command['stdout']].replace(b'1 passed',b'2 passed')
                elif fault=='backwards-clock':command['testArrival']['results'][1]['atMs']=0
                else:
                    rows=[json.loads(l) for l in files[compile['stdout']].splitlines()]
                    if fault=='changed-artifact':rows[0]['executable']='K:\\other.exe'
                    elif fault=='duplicate-artifact':rows.insert(0,copy.deepcopy(rows[0]))
                    else:rows.pop()
                    files[compile['stdout']]='\n'.join(json.dumps(r) for r in rows).encode()
                with self.subTest(name=name,fault=fault),self.assertRaises(ValueError):prebuilt.verify(command,compile,spec,files)

    def test_other_profile_groups_and_compile_links_required(self):
        profile=json.loads(check.PROFILES.read_text())['modes']['updater-dev'];commands=[];files={}
        for spec in check.test_specs(profile,'windows'):
            if spec['name'] in prebuilt.PAIRED:
                command,compile,_,logs=self.fixture(spec['name']);commands.extend([compile,command]);files.update(logs)
            else:
                args=spec['arguments']+['--message-format=json']
                if '--no-run' not in args:args+=['--','--test-threads=1']
                commands.append(dict(name=spec['name'],arguments=args,exitCode=0))
        check.verify_test_selections(commands,profile,parallel=True,files=files)
        with self.assertRaises(ValueError):check.verify_test_selections(commands,profile)
        for name in prebuilt.PAIRED:
            changed=[c for c in commands if c['name']!=name+'-compile']
            with self.assertRaises(ValueError):check.verify_test_selections(changed,profile,parallel=True,files=files)

if __name__=='__main__':unittest.main()
