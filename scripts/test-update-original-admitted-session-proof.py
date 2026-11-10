"""Synthetic data-only admitted-mode vectors; never a native Windows proof."""
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import unittest

def load(name,file):
    spec=importlib.util.spec_from_file_location(name,Path(__file__).with_name(file))
    module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module);return module
m=load('admitted_reader','update-original-admitted-session-proof.py')
f=load('original_reader_fixture','test-update-original-session-native-proof.py')

def fixture():
    case,candidate,build=f.fixture();p=case['originalSession'];r=p['report'];v=r['v2']
    p['firstMode']=r['firstMode']='admitted_before_source';p['actualV1AdmissionObserved']=True
    first=v['previousAttempt']['closing'];a=first['report'];second=v['openingClosing'];b=second['report']
    uid='admitted-root';p['keeperBinding']=dict(launchId='original-keeper')
    root=dict(updateId=uid,revision=1,phase='failed_before_cutover',request=copy.deepcopy(p['firstRequest']),
              acceptedAtMs=50,updatedAtMs=90,reason='abort before Source')
    spec=dict(updateId=uid,ownerId='owner7',ownerEpoch=7,originalPhase='requested',
              sourceDigest=None,buildDigest=None,acceptedAtMs=60)
    intent=dict(schemaVersion=1,spec=spec,revision=0,phase='admitted',cleanupVerified=False,updatedAtMs=60,reason='intent')
    abort=dict(intent,revision=1,phase='completed',cleanupVerified=True,updatedAtMs=90,reason='complete')
    challenge=p['phaseFiles'][1]['v1']['fixtureCleanupObservation']['challenge']
    challenge['subject']=dict(kind='before_source',updateId=uid,ownerId='owner7',ownerEpoch=7,
                              updaterJournalSchema=26,intentSha256=m.digest('winbridge.bridge.abort.cleanup.v1\n',intent))
    w1=v['fixturePreviousWorkerConfirmation'];w1['challengeSha256']=m.digest('winbridge.bridge.abort.cleanup.v1\n',challenge)
    a['subject']=dict(kind='before_source_aborted',updateId=uid,ownerId='owner7',ownerEpoch=7,updaterJournalSchema=26,
        rootRecordSha256=m.digest('winbridge.bridge.abort.cleanup.v1\n',root),
        abortRecordSha256=m.digest('winbridge.bridge.abort.cleanup.v1\n',abort),
        workerConfirmationSha256=m.digest('winbridge.bridge.abort.cleanup.v1\n',w1))
    first['reportSha256']=m.digest('winbridge.keeper.bridge-closing.v1\n',a)
    b['origin']['previousReportSha256']=first['reportSha256'];b['originalOwner']=dict(ownerId='owner5',ownerEpoch=5,journalSchema=25)
    opening=b['subject']['opening'];opening['before']=dict(ownerId='owner7',ownerEpoch=7,journalSchema=26)
    opening['current']=dict(ownerId='owner8',ownerEpoch=8,journalSchema=26)
    w2=v['fixtureOpeningWorkerConfirmation'];w2['challengeSha256']=m.digest('winbridge.bridge.opening-cleanup.v2\n',v['openingCleanup']['challenge'])
    b['subject']['workerConfirmationSha256']=m.digest('winbridge.bridge.opening-cleanup.v2\n',w2)
    second['reportSha256']=m.digest('winbridge.keeper.bridge-closing.v2\n',b)
    v['attempt']=dict(observed=dict(currentOwner=dict(opening['before'],sqlClosing=copy.deepcopy(a))))
    authorization=p['phaseFiles'][0]['v1']['authorization'];authorization.update(originalGrantHeld=True,
        fixture=dict(captureAttempted=False,parked=None))
    steps=[x['step']for x in r['phases']];steps[4:5]=['authorize_v1','wait_admission_v1']
    r['phases']=[dict(step=a,next=b)for a,b in zip(steps,steps[1:]+['complete'])]
    admitted=dict(root,phase='requested',revision=0,reason=None,updatedAtMs=50)
    admission=dict(schemaVersion=1,ownerId='owner7',ownerEpoch=7,updater=a['creation']['process'],update=admitted,
        admittedAtMs=50,spec=dict(keeper=p['keeperBinding'],worker=dict(process=r['worker'],generation=r['generation'],build=build),
            sessionId=a['creation']['sessionId'],launchId=a['creation']['launchId'],envelopeSha256=a['creation']['envelopeSha256'],
            request=p['firstRequest'],preparedAtMs=10,startupDeadlineAtMs=a['creation']['expiresAtMs']))
    raw=json.dumps(admission,ensure_ascii=False,separators=(',',':'))
    data=dict(root=root,abort=abort,abortHistory=[intent,abort],admission=admission,rawAdmission=raw,
        rawAdmissionSha256=hashlib.sha256(raw.encode()).hexdigest(),oldRootsPreserved=True,newRootCount=1,
        sourceDispatched=False,readOnlyProjection=True,nativeGrantCreated=False)
    before=['original-root-rows'];after=before+['new-admitted-root-row']
    case['afterOwnedExit']=dict(updaterSchema=26,currentOwnerEpoch=8,currentOwnerId='owner8',rootRecordsUnchanged=False,
        previousRootRecordsUnchanged=True,workerRowsUnchanged=True,sdk25FutureReaderUsed=False,nativeGrantCreated=False,
        previousRootRows=before,rootRows=after,previousRootCount=1,rootCount=2,
        legacyRootRecordsSha256=hashlib.sha256(json.dumps(before,separators=(',',':')).encode()).hexdigest(),admittedRoot=data)
    return case,candidate,build

class AdmittedProof(unittest.TestCase):
    def test_coherent_data_covers_new_mode_and_twenty_eight_mutations(self):
        result=m.audit(*fixture());self.assertEqual(result['negativeAudits'],28)
        self.assertEqual(result['actualOwnerLineage'],[5,7,8]);self.assertFalse(result['fullWorkflowProved'])

    def test_legacy_default_never_accepts_admitted_predecessor_and_reverse(self):
        with self.assertRaises(ValueError):m.base.verify(*fixture())
        with self.assertRaises(ValueError):m.verify(*f.fixture())
        for field in ['firstMode','actualV1AdmissionObserved']:
            case,candidate,build=fixture();del case['originalSession'][field]
            with self.assertRaises(ValueError):m.verify(case,candidate,build)

    def test_rehashed_wrong_rows_and_current_owner_still_fail(self):
        for fault in ['owner','root','admission','intent','history']:
            case,candidate,build=fixture();p=case['originalSession'];v=p['report']['v2'];data=case['afterOwnedExit']['admittedRoot']
            if fault=='owner':
                opening=v['openingClosing']['report']['subject']['opening'];opening['before']['ownerEpoch']=5
                w=v['fixtureOpeningWorkerConfirmation'];w['challengeSha256']=m.digest('winbridge.bridge.opening-cleanup.v2\n',v['openingCleanup']['challenge'])
                v['openingClosing']['report']['subject']['workerConfirmationSha256']=m.digest('winbridge.bridge.opening-cleanup.v2\n',w)
                v['openingClosing']['reportSha256']=m.digest('winbridge.keeper.bridge-closing.v2\n',v['openingClosing']['report'])
            elif fault=='root':data['root']['request']=dict(data['root']['request'],idempotencyKey='another')
            elif fault=='admission':
                data['admission']['spec']['launchId']='another';data['rawAdmission']=json.dumps(data['admission'])
                data['rawAdmissionSha256']=hashlib.sha256(data['rawAdmission'].encode()).hexdigest()
            elif fault=='intent':data['abortHistory'][0]['reason']='foreign intent'
            else:data['abortHistory'][0]['revision']=1
            with self.subTest(fault=fault),self.assertRaises(ValueError):m.verify(case,candidate,build)

    def test_grant_and_timeline_cannot_be_relabelled_as_parked_no_sql(self):
        for fault in ['parked','skip_wait','repeat_grant']:
            case,candidate,build=fixture();p=case['originalSession']
            if fault=='parked':p['phaseFiles'][0]['v1']['authorization']['originalGrantHeld']=False
            elif fault=='skip_wait':p['report']['phases'][:]=[x for x in p['report']['phases']if x['step']!='wait_admission_v1']
            else:p['report']['phases'].insert(5,copy.deepcopy(p['report']['phases'][4]))
            with self.subTest(fault=fault),self.assertRaises(ValueError):m.verify(case,candidate,build)

    def test_rehashed_raw_admission_keeps_strict_nested_json_contract(self):
        for prefix in ('"ownerEpoch":5,', '"extra":1.0,', '"extra":NaN,', '"token":"private",'):
            case,candidate,build=fixture();data=case['afterOwnedExit']['admittedRoot']
            raw='{'+prefix+data['rawAdmission'][1:]
            # Recompute both exposed projections, so rejection cannot merely
            # come from a stale checksum or raw/projection inequality.
            data['rawAdmission']=raw;data['rawAdmissionSha256']=hashlib.sha256(raw.encode()).hexdigest()
            data['admission']=json.loads(raw)
            with self.subTest(prefix=prefix),self.assertRaises(ValueError):m.verify(case,candidate,build)

if __name__=='__main__':unittest.main()
