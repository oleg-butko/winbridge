"""Synthetic reader checks, never proof of native bootstrap creation."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest
from unittest import mock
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
    spec=dict(updateId=uid,launchId=launch,parent=copy.deepcopy(binding['worker']),imageSha256='b'*64,imageIdentity='runtime-image',excludedDomain='fixture-domain',acceptedAtMs=at,startupDeadlineAtMs=at+20000)
    process=dict(binding['worker'],processId=99999,birth='99999');epoch=old['newOwner']['ownerEpoch']+1
    def record(phase,revision,offset,owned=False):
        return dict(schemaVersion=1,spec=spec,phase=phase,revision=revision,process=process,ownerEpoch=epoch+1 if owned else None,ownerId=child_owner if owned else None,updatedAtMs=at+offset)
    intent=dict(previous=binding,update=root,launchId=launch,parentOwnerId=owner,parentEpoch=epoch,preparedAtMs=at,image=dict(sha256='b'*64,bytes=10,fileIdentity='runtime-image'),excludedDomain=dict(jobName='fixture-domain'))
    ledger=dict(intent=intent,supervisor=dict(spec=spec))
    intent['updaterBuild']=dict(version='0.2.0',buildId='synthetic-B-helper',sourceDirty=False,
        sourceCommit=target['sourceCommit'],sourceManifestSha256=target['manifestSha256'])
    start=dict(phase='created',process=process,launchId=launch,expiresAtMs=at+20000)
    active=record('active',3,6,True)
    values=[dict(queried=True),dict(phase='files_prepared'),dict(knownOriginalCommit=True),start,record('spawned',1,2),dict(writerClosed=True,ownerReleased=True),record('ready',2,5,True),active]
    names=['fresh_updater','prepare','admit','start','spawned','release_owner','ready_confirmed','handoff']
    report=dict(schemaVersion=1,kind='active_worker_bootstrap_validation',passed=True,error=None,worker=binding['worker'],generation=binding['generation'],context=binding['context'],request=request,build=dict(sourceDirty=False,sourceCommit=target['sourceCommit'],sourceManifestSha256=target['manifestSha256']),originalRetained=False,originalPhase=None,startAttempted=True,phases=[dict(name=n,elapsedMs=1,data=d) for n,d in zip(names,values)],supervisor=active,bootstrapCreationProved=True,updaterWorkflowProved=False,installedRuntimeApplied=False,windowsOpened=False)
    stopped=record('stopped',4,7,True);stopped['reason']='Explicit supervisor Stop before effects'
    after=copy.deepcopy(root);after.update(phase='failed_before_cutover',revision=1,updatedAtMs=at+7,reason=stopped['reason'])
    case['activationBootstrap']=dict(report=report,request=request,image=dict(sha256='b'*64,bytes=10),reservation=ledger,stopped=stopped,beforeStop=[dict(schemaVersion=25,ownerEpoch=epoch+1),root],after=[dict(schemaVersion=25,ownerEpoch=epoch+1),after],originalKeeperAlive=True,actualChildExited=True,outsideOriginalJob=True,outsideTaskDomain=True,insideFixtureGuardian=True,bootstrapCreationProved=True,secondUpdaterWorkflowProved=False)
    return json.loads(json.dumps(proof)),source,target,reservation
class Reader(unittest.TestCase):
    def test_explicit_startup_deadline_is_typed_frozen_and_not_a_renewal(self):
        for value in (None, True, '20000', 0):
            args=fixture();case=args[0]['cases'][0]
            case['activationBootstrap']['report']['supervisor']['spec']['startupDeadlineAtMs']=value
            with self.subTest(value=value),self.assertRaises((ValueError,KeyError)):
                p.verify(*args)
        args=fixture();b=args[0]['cases'][0]['activationBootstrap']
        b['report']['supervisor']['spec'].pop('startupDeadlineAtMs')
        with self.assertRaises(ValueError):p.verify(*args)

    def test_fresh_helper_must_match_requested_source_and_be_clean(self):
        for corruption in ('missing','old_source','old_manifest','dirty','untyped_build'):
            proof,source,target,reservation=fixture()
            intent=proof['cases'][0]['activationBootstrap']['reservation']['intent']
            if corruption=='missing': del intent['updaterBuild']
            if corruption=='old_source': intent['updaterBuild']['sourceCommit']=source['sourceCommit']
            if corruption=='old_manifest': intent['updaterBuild']['sourceManifestSha256']=source['manifestSha256']
            if corruption=='dirty': intent['updaterBuild']['sourceDirty']=True
            if corruption=='untyped_build': intent['updaterBuild']['buildId']=True
            with self.subTest(corruption=corruption),self.assertRaises((ValueError,KeyError)):
                p.verify(proof,source,target,reservation)
    def test_consuming_guard_groups_require_names_counts_and_single_execution(self):
        commands=[];files={}
        for name,(selected,required) in p.GUARD_TESTS.items():
            args=['test','-p','winbridge-update','--features','bundled-sqlite,update-validation','--lib',selected,'--locked','--offline','--','--test-threads=1','--nocapture']
            commands.append(dict(name=name,arguments=args,log=name+'.log'))
            # Nocapture diagnostics may interrupt the printed test-name line.
            log=f'running {len(required)} tests\n'+''.join('test '+selected+n+' ... diagnostic\nok\n' for n in required)+f'test result: ok. {len(required)} passed; 0 failed; 0 ignored;\n'
            files[name+'.log']=log.encode()
        p.verify_guard_tests(commands,files)
        count=len(p.GUARD_TESTS[commands[0]['name']][1])
        for edit in ('duplicate','selector','missing_name','repeated_execution','ignored','count'):
            bad=copy.deepcopy(commands);logs=dict(files);name=commands[0]['log']
            if edit=='duplicate':bad.append(copy.deepcopy(bad[0]))
            if edit=='selector':bad[0]['arguments'].append('--ignored')
            if edit=='missing_name':logs[name]=logs[name].replace(b'prepared_metadata_cannot_bypass_consuming_start_guards_or_sample_time_early',b'other')
            if edit=='repeated_execution':logs[name]*=2
            if edit=='ignored':logs[name]=logs[name].replace(b'0 ignored',b'1 ignored')
            if edit=='count':logs[name]=logs[name].replace(f'{count} passed'.encode(),f'{count+1} passed'.encode())
            with self.assertRaises(ValueError):p.verify_guard_tests(bad,logs)
        # Additional tests under the same source-bound selector are included,
        # rather than turning a correct expanded suite into count drift.
        logs=dict(files);name=commands[0]['log'];selected=p.GUARD_TESTS[commands[0]['name']][0]
        logs[name]=logs[name].replace(f'running {count} tests'.encode(),f'running {count+1} tests'.encode()).replace(b'test result:',('test '+selected+'future_extension ... ok\ntest result:').encode()).replace(f'{count} passed'.encode(),f'{count+1} passed'.encode())
        p.verify_guard_tests(commands,logs)

    def test_main32_finalization_count_is_explicit_without_changing_legacy_defaults(self):
        f=p.k.f;commands=[];files={}
        definitions=[('finalization-model-ledger','winbridge-update','finalization',41,False),('finalization-v29-mailbox','winbridge-worker','update_control::tests::finalization_v29_cannot_adopt_saved_data_and_old_views_keep_their_shape',1,True),('finalization-reply-budget','winbridge-worker','local_service::lifetime::finalization_reply_wait_tests::accepted_v8_reply_outlives_generic_ipc_deadline_without_a_second_delivery',1,True),('finalization-known-seal-bounds','winbridge-worker','local_service::lifetime::finalization_mailbox::continuation_tests::',1,False)]
        helper='runtime_replacement::physical::activation_files::activation_process::finalization::keeper::predecessor_tests::predecessor_wait_helper'
        for name,package,selected,count,exact in definitions:
            args=['test','-p',package,'--features','bundled-sqlite,update-validation','--lib',selected,'--locked','--offline','--']+(['--exact'] if exact else [])+['--test-threads=1','--nocapture']
            commands.append(dict(name=name,arguments=args,log=name+'.log'))
            ignored=1 if name=='finalization-model-ledger' else 0
            files[name+'.log']=((f'test {helper} ... ignored, owned helper\n' if ignored else '')+f'test result: ok. {count} passed; 0 failed; {ignored} ignored;\n').encode()
        with mock.patch.object(f.resident,'verify_boundaries'):
            f.verify_boundaries(commands,files,finalization_model_count=41,finalization_model_ignored=1)
            with self.assertRaises(ValueError):f.verify_boundaries(commands,files)
            expanded=dict(files);expanded['finalization-model-ledger.log']=expanded['finalization-model-ledger.log'].replace(b'41 passed',b'42 passed')
            f.verify_boundaries(commands,expanded,finalization_model_count=42,finalization_model_ignored=1)
            with self.assertRaises(ValueError):f.verify_boundaries(commands,expanded,finalization_model_count=41,finalization_model_ignored=1)
            with self.assertRaises(ValueError):f.verify_boundaries(commands,files,finalization_model_count=42,finalization_model_ignored=1)
            logs=dict(files);logs['finalization-model-ledger.log']=logs['finalization-model-ledger.log'].replace(helper.encode(),b'unknown_helper')
            with self.assertRaises(ValueError):f.verify_boundaries(commands,logs,finalization_model_count=41,finalization_model_ignored=1)

    def test_explicit25_prefix_and_negative_audits(self):
        proof,source,target,reservation=fixture();r=p.audit(proof,source,target,reservation)
        self.assertEqual(r['negativeAudits'],32);self.assertFalse(r['secondUpdaterWorkflowProved'])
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
