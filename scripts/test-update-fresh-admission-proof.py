import copy
import importlib.util
import json
from pathlib import Path
import unittest

s=importlib.util.spec_from_file_location('fresh_reader',Path(__file__).with_name('update-fresh-admission-proof.py'))
p=importlib.util.module_from_spec(s);s.loader.exec_module(p)

class FreshAdmission(unittest.TestCase):
    def fixture(self):
        base='K:/_proj-26/winbridge/workspaces/snapshot-fixture/workflow-validation/tmp-fresh/cases'
        reference=dict(path='K:/_proj-26/winbridge/workspaces/snapshot-fixture/workflow-validation/retained/archive/winbridge-update.exe',
                       sha256='a'*64,sourceCommit='b'*40,sourceManifestSha256='c'*64)
        old=dict(schemaVersion=25,installationId='00000000-0000-4000-8000-000000000001',scopeSha256='d'*64,
                 ownerEpoch=1,activeUpdateId=None,lastSequence=2)
        query=dict(schemaVersion=1,kind='winbridge_updater_bootstrap_support',queryContract=1,updaterJournalSchema=25,
                   buildFlavor='validation',keeperLaunchContract=None,sameSchemaBootstrapContract=None,futureSchemaBridgeContract=None,
                   process=dict(processId=123,birth='123456',hostId='e'*64,sessionId=1),
                   descriptor=dict(schemaVersion=1,kind='winbridge_artifact',queryContract=1,role='updater',targetOs='windows',targetArch='x86_64',
                                   build=dict(version='0.2.0',buildId='old',sourceCommit='b'*40,sourceManifestSha256='c'*64,sourceDirty=False)))
        trace=dict(schemaVersion=1,imagePath=reference['path'],imageSha256=reference['sha256'],queryPid=123,query=query,
                   oldStatus=dict(schemaVersion=2,kind='update_journal',readOnly=True,runtimeApplied=None,info=old,update=None),
                   current=dict(old,schemaVersion=26,ownerEpoch=3),
                   migration=dict(fromSchema=25,toSchema=26,previousOwnerEpoch=1,ownerEpoch=3,
                                  backupPath=str(p.path(base).parent/'lifetime-temp/temp/update-state/updates-v25-123-00000000-0000-4000-8000-000000000001.sqlite')),
                   refusalExitCode=1,refusal=json.dumps(dict(schemaVersion=1,kind='error',message='UnsupportedSchema: Unsupported update journal (schema 26); preserve it and use a compatible updater')),
                   refusalStdoutEmpty=True,retainedHistoryUnchanged=True,databaseBytesUnchanged=True,imageUnchanged=True,
                   ownedCloseVerified=True,ownerReleased=True,mixedSdkWorkflowProved=False)
        commands=[];files={}
        for name,args,names,passed,ignored in p.CASES:
            commands.append(dict(name=name,arguments=args,log=name+'.log',executable='cargo',exitCode=0))
            log='running '+str(len(names))+' tests\n'
            for n in names:log+='test '+n+' ... '+('ignored, explicit old exe required' if ignored and n==p.PREFIX+p.OLD else 'ok')+'\n'
            if name=='sdk25-refusal':log+='WinBridge SDK25 refusal trace '+json.dumps(trace)+'\n'
            files[name+'.log']=(log+f'test result: ok. {passed} passed; 0 failed; {ignored} ignored;\n').encode()
        files['report.json']=json.dumps(dict(commands=commands)).encode()
        return base,reference,trace,commands,files

    def test_exact_windows_selection_trace_and_negative_audits(self):
        base,r,t,c,f=self.fixture();result=p.audit(f,None,base,updater_schema=26,sdk25_reference=r)
        self.assertEqual(result['negativeAudits'],23)
        self.assertTrue(result['actualSdk25RefusalProved']);self.assertFalse(result['mixedSdkWorkflowProved'])
        for bad in [dict(t,schemaVersion=True),dict(t,extra=True),dict(t,queryPid=999)]:
            with self.assertRaises(ValueError):p.verify(bad,r,base,26)
        with self.assertRaises(ValueError):p.verify(t,r,base,27)

    def test_missing_repeated_foreign_ignored_and_boolean_success_are_refused(self):
        _,_,_,commands,files=self.fixture()
        for k,v in [('exitCode',False),('arguments',p.CASES[1][1])]:
            c=copy.deepcopy(commands);c[0][k]=v
            with self.assertRaises(ValueError):p.selections(c,files)
        for bad in [commands[:-1],commands+commands[:1]]:
            with self.assertRaises(ValueError):p.selections(bad,files)
        for bad in [files['fresh-migration.log']*2,files['fresh-migration.log'].replace(b'1 ignored',b'0 ignored'),
                    files['fresh-migration.log'].replace(p.MIGRATION[0].encode(),b'foreign_test')]:
            with self.assertRaises(ValueError):p.selections(commands,dict(files,**{'fresh-migration.log':bad}))

    def test_reference_scope_and_types_are_strict(self):
        _,r,_,_,_=self.fixture()
        for bad in [dict(r,path='K:/runtime/winbridge-update.exe'),dict(r,sha256=True),dict(r,sourceCommit='x'*40),dict(r,extra=True)]:
            with self.assertRaises(ValueError):p.reference(bad)

if __name__=='__main__':unittest.main()
