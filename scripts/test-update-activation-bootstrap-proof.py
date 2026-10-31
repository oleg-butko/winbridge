"""Synthetic reader checks, never proof of native bootstrap creation."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest
import uuid
def load(name,file):
    s=importlib.util.spec_from_file_location(name,Path(__file__).with_name(file));m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
p=load('bootstrap_reader','update-activation-bootstrap-proof.py')
base=load('bootstrap_prefix_fixture','test-update-activation-keeper-proof.py')
def fixture():
    proof,source,target,reservation=base.fixture(updater_schema=25,worker_config_sha256='8'*64);proof['kind']=p.KIND
    case,=proof['cases'];old=case['activationKeeper'];binding=old['first']['binding'];receipt=case['activationFinalization']['record']['state']['receipt']
    uid,launch,owner,child_owner=[str(uuid.uuid4()) for _ in range(4)];at=old['role']['updatedAtMs']+100
    request=dict(contractVersion=1,idempotencyKey='synthetic-next',source=target,expected=dict(installationId=old['before']['installationId'],scopeSha256=old['before']['scopeSha256'],workerBuildId=old['infoAfter']['build']['buildId'],workerConfigSha256=receipt['compatibility']['workerConfigSha256'],baselineManifestSha256=target['manifestSha256']))
    root=dict(updateId=uid,request=request,phase='requested',revision=0,acceptedAtMs=at,updatedAtMs=at,reason=None)
    spec=dict(updateId=uid,launchId=launch,parent=copy.deepcopy(binding['worker']),imageSha256='b'*64,imageIdentity='runtime-image',excludedDomain='fixture-domain')
    process=dict(binding['worker'],processId=99999,birth='99999');epoch=old['newOwner']['ownerEpoch']+1
    def record(phase,revision,offset,owned=False):
        return dict(schemaVersion=1,spec=spec,phase=phase,revision=revision,process=process,ownerEpoch=epoch+1 if owned else None,ownerId=child_owner if owned else None,updatedAtMs=at+offset)
    intent=dict(previous=binding,update=root,launchId=launch,parentOwnerId=owner,parentEpoch=epoch,preparedAtMs=at,image=dict(sha256='b'*64,bytes=10,fileIdentity='runtime-image'),excludedDomain=dict(jobName='fixture-domain'))
    ledger=dict(intent=intent,supervisor=dict(spec=spec))
    start=dict(phase='created',process=process,launchId=launch,expiresAtMs=at+10000)
    active=record('active',3,6,True)
    values=[dict(queried=True),dict(phase='files_prepared'),dict(knownOriginalCommit=True),start,record('spawned',1,2),dict(writerClosed=True,ownerReleased=True),record('ready',2,5,True),active]
    names=['fresh_updater','prepare','admit','start','spawned','release_owner','ready_confirmed','handoff']
    report=dict(schemaVersion=1,kind='active_worker_bootstrap_validation',passed=True,error=None,worker=binding['worker'],generation=binding['generation'],context=binding['context'],request=request,build=dict(sourceDirty=False,sourceCommit=target['sourceCommit'],sourceManifestSha256=target['manifestSha256']),originalRetained=False,originalPhase=None,startAttempted=True,phases=[dict(name=n,elapsedMs=1,data=d) for n,d in zip(names,values)],supervisor=active,bootstrapCreationProved=True,updaterWorkflowProved=False,installedRuntimeApplied=False,windowsOpened=False)
    case['activationBootstrap']=dict(report=report,request=request,image=dict(sha256='b'*64,bytes=10),reservation=ledger,stopped=record('stopped',4,7,True),after=[dict(schemaVersion=25,ownerEpoch=epoch+1),root],originalKeeperAlive=True,actualChildExited=True,outsideOriginalJob=True,outsideTaskDomain=True,insideFixtureGuardian=True,bootstrapCreationProved=True,secondUpdaterWorkflowProved=False)
    return json.loads(json.dumps(proof)),source,target,reservation
class Reader(unittest.TestCase):
    def test_explicit25_prefix_and_negative_audits(self):
        proof,source,target,reservation=fixture();r=p.audit(proof,source,target,reservation)
        self.assertEqual(r['negativeAudits'],23);self.assertFalse(r['secondUpdaterWorkflowProved'])
    def test_profiles_remain_explicit(self):
        self.assertEqual(p.profile_schemas(p.PROFILE),(19,25))
        with self.assertRaises(ValueError):p.profile_schemas('worker19-updater24')
        with self.assertRaises(ValueError):p.k.profile_schemas(p.PROFILE)
        proof,source,target,reservation=fixture()
        with self.assertRaises(ValueError):p.k.verify(proof,source,target,reservation)
    def test_exact_selection_and_no_repeated_execution(self):
        args=['test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--test','update_shutdown','--locked','--offline','--','--exact',p.TEST,'--ignored','--test-threads=1','--nocapture']
        command=dict(arguments=args);log='running 1 test\ntest '+p.TEST+' ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored;\n'
        p.verify_main_selection(command,log)
        for bad in (log+log,log.replace('running 1 test','running 2 tests'),log.replace(p.TEST,'another')):
            with self.assertRaises(ValueError):p.verify_main_selection(command,bad)
if __name__=='__main__':unittest.main()
