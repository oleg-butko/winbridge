"""Synthetic data vectors only; these tests never claim a Windows session."""
import copy
import importlib.util
from pathlib import Path
import unittest

spec=importlib.util.spec_from_file_location('session',Path(__file__).with_name('update-original-session-native-proof.py'))
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)

def fixture():
    source=dict(archiveName='winbridge-26.zip',archiveSha256='a'*64,manifestSha256='b'*64,sourceCommit='c'*40)
    candidate=dict(source=source,imageSha256='d'*64)
    build=dict(sourceCommit='e'*40,sourceManifestSha256='f'*64,sourceDirty=False,buildId='worker25')
    worker=dict(processId=10,birth='100',hostId='fixture',sessionId=1)
    children=[dict(worker,processId=n,birth=str(n*100))for n in (20,30)]
    config=dict(sha256='1'*64,bytes=100,fileIdentity='same-original-config')
    def creation(index):
        return dict(sessionId=f'session{index}',launchId=f'launch{index}',ticketSha256=str(index)*64,
                    envelopeSha256=str(index+2)*64,process=children[index-1],expiresAtMs=20000,
                    image=dict(sha256='d'*64,bytes=1000,fileIdentity=f'image{index}'),config=config,
                    excludedJob='worker-domain',predecessor=None)
    c1,c2=creation(1),creation(2)
    def abort(c):return dict(requestId='abort-'+c['sessionId'],sessionId=c['sessionId'],launchId=c['launchId'],envelopeSha256=c['envelopeSha256'])
    a1,a2=abort(c1),abort(c2)
    challenge1=dict(challengeId='challenge1',abort=a1,updater=children[0],subject=dict(kind='no_sql_attempt'))
    w1=dict(challengeSha256=m.digest('winbridge.bridge.abort.cleanup.v1\n',challenge1),observationId='one',observedAtMs=100,lease=None)
    first=dict(closingId='first',creation=c1,abort=a1,originalOwnerId='owner5',originalOwnerEpoch=5,
               originalJournalSchema=25,tokenSha256='2'*64,subject=dict(kind='no_sql_attempt',workerConfirmationSha256=m.digest('winbridge.bridge.abort.cleanup.v1\n',w1)))
    first_sha=m.digest('winbridge.keeper.bridge-closing.v1\n',first)
    opening=dict(before=dict(ownerId='owner5',ownerEpoch=5,journalSchema=25),phase='claimed',
                 current=dict(ownerId='owner7',ownerEpoch=7,journalSchema=26))
    challenge2=dict(challengeId='challenge2',closingId='second',abort=a2,creationSha256='3'*64,updater=children[1],updaterJournalSchema=26,opening=opening)
    w2=dict(challengeSha256=m.digest('winbridge.bridge.opening-cleanup.v2\n',challenge2),observationId='two',observedAtMs=200,
            worker=dict(process=worker,generation='worker25',build=build))
    second=dict(closingId='second',creation=c2,abort=a2,originalOwner=opening['before'],updaterJournalSchema=26,
                tokenSha256='4'*64,origin=dict(kind='reentry',previous=m.binding(first),previousReportSha256=first_sha,creationSha256='3'*64),
                subject=dict(kind='opened_without_admission',opening=opening,workerConfirmationSha256=m.digest('winbridge.bridge.opening-cleanup.v2\n',w2)))
    def observed(r,v):return dict(report=r,reportSha256=m.digest(f'winbridge.keeper.bridge-closing.v{v}\n',r),normalExitObserved=True,reason=None)
    steps=['bind_v1','start_v1','observe_start_v1','wait_guardian_v1','park_v1','abort_v1','observe_abort_v1',
           'prepare_cleanup_v1','observe_preparation_v1','confirm_cleanup_v1','observe_cleanup_v1','closing_v1','prepare_v2','start_v2',
           'observe_start_v2','wait_guardian_v2','authorize_v2','wait_sql_failure_signal','abort_v2',
           'observe_abort_v2','prepare_cleanup_v2','observe_preparation_v2','confirm_cleanup_v2','closing_v2']
    phases=[dict(step=a,next=b)for a,b in zip(steps,steps[1:]+['complete'])]
    v=dict(previousRequestKey='first',requestKey='second',registrationHeld=True,updaterJournalRead=False,
           sessionId=c2['sessionId'],previousAttempt=dict(closing=observed(first,1),files=dict(updaterDescriptor=dict(build=source.copy()))),
           openingClosing=observed(second,2),fixturePreviousWorkerConfirmation=w1,fixtureOpeningWorkerConfirmation=w2,
           openingCleanup=dict(challenge=challenge2))
    v['previousAttempt']['files']['updaterDescriptor']['build']=dict(sourceCommit=source['sourceCommit'],sourceManifestSha256=source['manifestSha256'],sourceDirty=False)
    r=dict(schemaVersion=1,kind='winbridge_original_session_validation',passed=True,sameOriginalSession=True,
           discoveryStubbed=True,fullWorkflowProved=False,publicInstallEnabled=False,windowsOpened=False,
           build=build,worker=worker,generation='worker25',triggerSha256='a'*64,v2=v,phases=phases)
    p=dict(report=r,source=source,imageSha256='d'*64,triggerSha256='a'*64,originalKeeperAlive=True,
           guardianMembershipCheckedBeforeAuthorization=True,actualNoAdmissionSignalObserved=True,
           firstRequest=dict(expected={},source=source,idempotencyKey='first'),reentryRequest=dict(expected={},source=source,idempotencyKey='second'),children=children,
           phaseFiles=[dict(step='abort_v1',v1=dict(authorization=dict(originalGrantHeld=False,fixture=dict(captureAttempted=True,parked=dict(validated=True,replySent=False,peerPid=20))))),
                       dict(step='confirm_cleanup_v1',v1=dict(fixtureCleanupObservation=dict(challenge=challenge1)))])
    return dict(ownedJobEmpty=True,sdk25FutureReaderRefused=True,legacyColdProofClaimed=False,publicInstallEnabled=False,fullWorkflowProved=False,originalSession=p),candidate,build

class ProofTests(unittest.TestCase):
    def test_coherent_data_and_required_mutation_audit(self):
        case,candidate,build=fixture()
        result=m.audit(case,candidate,build)
        self.assertEqual(result['negativeAudits'],13)
        self.assertFalse(result['fullWorkflowProved'])

    def test_recomputed_wrong_lineage_or_current_epoch_is_rejected(self):
        for fault in ('lineage','epoch','image','worker'):
            case,candidate,build=copy.deepcopy(fixture())
            v=case['originalSession']['report']['v2'];r=v['openingClosing']['report']
            if fault=='lineage':r['origin']['previousReportSha256']='0'*64
            elif fault=='epoch':r['subject']['opening']['current']['ownerEpoch']=8
            elif fault=='image':r['creation']['image']['sha256']='0'*64
            else:v['fixtureOpeningWorkerConfirmation']['worker']['process']['birth']='changed'
            v['openingClosing']['reportSha256']=m.digest('winbridge.keeper.bridge-closing.v2\n',r)
            with self.subTest(fault=fault),self.assertRaises(ValueError):m.verify(case,candidate,build)

    def test_repeated_start_or_missing_guardian_wait_cannot_pass(self):
        for fault in ('repeat','omit','omit_prepare_v1','omit_prepare_v2'):
            case,candidate,build=fixture();phases=case['originalSession']['report']['phases']
            if fault=='repeat':phases.insert(1,copy.deepcopy(phases[1]))
            elif fault=='omit':phases.pop(3)
            else:phases[:]=[p for p in phases if p['step']!=('observe_preparation_v1' if fault=='omit_prepare_v1' else 'observe_preparation_v2')]
            with self.assertRaises(ValueError):m.verify(case,candidate,build)

if __name__=='__main__':unittest.main()
