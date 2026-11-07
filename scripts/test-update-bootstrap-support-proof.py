"""Observer regressions, not evidence of a Windows query."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest

s=importlib.util.spec_from_file_location('support_reader',Path(__file__).with_name('update-bootstrap-support-proof.py'))
p=importlib.util.module_from_spec(s);s.loader.exec_module(p)

def fixture():
    source=dict(sourceCommit='a'*40,manifestSha256='b'*64)
    d=dict(schemaVersion=1,kind='winbridge_artifact',queryContract=1,role='updater',targetOs='windows',targetArch='x86_64',
           build=dict(version='0.2.0',buildId='fixture',sourceDirty=False,sourceCommit=source['sourceCommit'],sourceManifestSha256=source['manifestSha256']))
    q=dict(schemaVersion=1,kind='winbridge_updater_bootstrap_support',queryContract=1,descriptor=d,
           process=dict(processId=11,birth='100',hostId='c'*64,sessionId=1),buildFlavor='standard',updaterJournalSchema=25,
           keeperLaunchContract=2,sameSchemaBootstrapContract=1,futureSchemaBridgeContract=None)
    other=copy.deepcopy(q);other['process'].update(processId=22,birth='200')
    i=dict(schemaVersion=1,kind='updater_bootstrap_support_inspection',image=dict(path=r'K:\fixture\winbridge-update.exe',bytes=100,
        sha256='d'*64,fileIdentity='1:2:3',querySupported=True),support=other,readOnly=True,cleanupVerified=True,journalBound=False)
    t=dict(schemaVersion=1,createdQueryPid=11,queryExitCode=0,query=q,inspection=i,cwdEntries=0,imageEntries=1)
    commands=[];files={}
    for name,args,names in [('bootstrap-support-build',p.BUILD,()),('bootstrap-support-model',p.MODEL,tuple('bootstrap_support::tests::'+n for n in p.MODEL_TESTS)),('bootstrap-support-cli',p.CLI,p.CLI_TESTS)]:
        commands.append(dict(name=name,arguments=args,executable='cargo',exitCode=0,log=name+'.log'))
        log=''
        if names:log=f'running {len(names)} tests\n'+''.join('test '+n+' ... ok\n' for n in names)+f'test result: ok. {len(names)} passed; 0 failed; 0 ignored;\n'
        if name.endswith('-cli'):log+='WinBridge bootstrap support trace '+json.dumps(t)+'\n'
        files[name+'.log']=log.encode()
    files['report.json']=json.dumps(dict(commands=commands)).encode()
    return t,source,commands,files

class Reader(unittest.TestCase):
    def test_complete_trace_and_all_mutations(self):
        _,source,_,files=fixture()
        r=p.audit(files,source,None,updater_schema=25)
        self.assertEqual(r['negativeAudits'],23)
        self.assertTrue(r['bootstrapQueryProved']);self.assertFalse(r['futureSchemaBridgeProved'])
        with self.assertRaises(ValueError):p.audit(files,source,None,updater_schema=26)

    def test_exact_selection_no_ignored_duplicate_or_replaced_tests(self):
        _,_,commands,files=fixture();p.selections(commands,files)
        for n in ('bootstrap-support-model','bootstrap-support-cli'):
            key=n+'.log'
            for raw in (files[key]*2,files[key].replace(b'0 ignored',b'1 ignored'),files[key].replace(b' ... ok',b'_foreign ... ok',1)):
                with self.subTest(name=n),self.assertRaises(ValueError):p.selections(commands,dict(files,**{key:raw}))
        with self.assertRaises(ValueError):p.selections(commands+commands[:1],files)
        bad=copy.deepcopy(commands);bad[-1]['arguments'].append('--ignored')
        with self.assertRaises(ValueError):p.selections(bad,files)

    def test_missing_repeated_and_duplicate_field_trace_refused(self):
        _,source,_,files=fixture();key='bootstrap-support-cli.log';raw=files[key]
        marker=b'WinBridge bootstrap support trace '
        trace=raw.split(marker)[1]
        for changed in (raw.split(marker)[0],raw+marker+trace,raw.replace(b'"schemaVersion": 1',b'"schemaVersion": 1,"schemaVersion": 1',1)):
            with self.assertRaises(ValueError):p.audit(dict(files,**{key:changed}),source,None,updater_schema=25)
        extra=dict(files,**{'unbound-proof.json':b'{}'})
        with self.assertRaises(ValueError):p.audit(extra,source,None,updater_schema=25)

if __name__=='__main__':unittest.main()
