"""Data-only audit of genuine admitted V1 owner7 closing then SAME V2 claim8.

Rows and JSON never create a native grant. Legacy no-SQL verification stays strict.
"""
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
s=importlib.util.spec_from_file_location('admitted_original',Path(__file__).with_name('update-original-session-native-proof.py'))
base=importlib.util.module_from_spec(s);s.loader.exec_module(base)
trace=base.trace
need=base.need
digest=base.digest
TEST='actual_parent5_original_session_closes_admitted_v1_then_reenters_from_owner7'
profile_schemas=base.profile_schemas

def verify(case,candidate,worker_build):
    base.verify_admitted(case,candidate,worker_build)
    current = case['originalSession']['report']['v2']['openingClosing']['report']['subject']['opening']['current']
    return verify_admitted_rows(case,worker_build,current)


def verify_admitted_rows(case,worker_build,current):
    p=case['originalSession'];r=p['report'];v=r['v2'];cold=case['afterOwnedExit'];data=cold['admittedRoot']
    first=v['previousAttempt']['closing']['report'];subject=first['subject'];uid=subject['updateId']
    root,abort,history,admission=[data[k]for k in ('root','abort','abortHistory','admission')]
    need(cold['updaterSchema']==26 and cold['currentOwnerEpoch']==current['ownerEpoch']
         and cold['currentOwnerId']==current['ownerId']
         and cold['rootRecordsUnchanged']is False and cold['previousRootRecordsUnchanged']is True
         and cold['workerRowsUnchanged']is True and cold['sdk25FutureReaderUsed']is False
         and cold['nativeGrantCreated']is False,'Admitted case substituted the no-SQL final state')
    before,after=cold['previousRootRows'],cold['rootRows']
    need(type(before)is list and before and all(type(x)is str for x in before+after)
         and len(before)==cold['previousRootCount'] and len(after)==cold['rootCount']==len(before)+1
         and len(set(before))==len(before) and len(set(after))==len(after) and set(before)<set(after)
         and hashlib.sha256(json.dumps(before,ensure_ascii=False,separators=(',',':')).encode()).hexdigest()==cold['legacyRootRecordsSha256'],
         'Previous root byte-prefix changed or V1 created the wrong number of roots')
    need(data['oldRootsPreserved']is True and data['newRootCount']==1
         and data['sourceDispatched']is False and data['readOnlyProjection']is True
         and data['nativeGrantCreated']is False,'Rows were treated as authority or Source effects')
    need(root['updateId']==uid and root['phase']=='failed_before_cutover'
         and root['request']==p['firstRequest'] and type(root['revision'])is int and root['revision']>0
         and digest('winbridge.bridge.abort.cleanup.v1\n',root)==subject['rootRecordSha256'],
         'Closing does not bind the actual failed V1 root')
    spec=abort['spec']
    need(abort['phase']=='completed' and abort['cleanupVerified']is True and spec['updateId']==uid
         and spec['ownerId']==subject['ownerId'] and spec['ownerEpoch']==7
         and spec['sourceDigest']is None and spec['buildDigest']is None and spec.get('candidateDigest')is None
         and digest('winbridge.bridge.abort.cleanup.v1\n',abort)==subject['abortRecordSha256'],
         'V1 abort does not bind its actual owner7 before Source')
    need(type(history)is list and 1<=len(history)<=6 and history[-1]==abort
         and all(type(row['revision'])is int and row['revision']==i and row['spec']==spec for i,row in enumerate(history)),
         'Abort intent/current history was dropped, spliced or rebound')
    preparations=[x for x in p['phaseFiles']if x['step']=='confirm_cleanup_v1'];need(len(preparations)==1,'Cleanup preparation missing')
    challenge=preparations[0]['v1']['fixtureCleanupObservation']['challenge']
    need(any(digest('winbridge.bridge.abort.cleanup.v1\n',row)==challenge['subject']['intentSha256']for row in history),
         'Worker challenge did not confirm an actual abort intent receipt')
    raw=data['rawAdmission'];need(type(raw)is str and hashlib.sha256(raw.encode()).hexdigest()==data['rawAdmissionSha256']
         and trace.parse_json(raw.encode())==admission,'Raw admission row changed independently of its SHA or strict JSON contract')
    spec=admission['spec'];creation=first['creation'];accepted=admission['update']
    need(admission['schemaVersion']==1 and admission['ownerId']==subject['ownerId'] and admission['ownerEpoch']==7
         and admission['updater']==creation['process'] and accepted['updateId']==uid
         and accepted['phase']=='requested' and accepted['revision']==0 and accepted['reason']is None
         and accepted['request']==root['request']==spec['request'] and accepted['acceptedAtMs']==root['acceptedAtMs']
         and accepted['updatedAtMs']==accepted['acceptedAtMs']
         and spec['keeper']==p['keeperBinding'] and spec['worker']['process']==r['worker']
         and spec['worker']['generation']==r['generation'] and spec['worker']['build']==worker_build
         and spec['sessionId']==creation['sessionId'] and spec['launchId']==creation['launchId']
         and spec['envelopeSha256']==creation['envelopeSha256'] and spec['startupDeadlineAtMs']==creation['expiresAtMs']
         and spec['preparedAtMs']<=admission['admittedAtMs']<spec['startupDeadlineAtMs']
         and accepted['acceptedAtMs']<=admission['admittedAtMs'],
         'Admission detached from its original request/worker/keeper/actual child/commit')
    lineage=[5,7] if current['ownerEpoch']==7 else [5,7,8]
    return dict(admittedPredecessorScenario=True,actualOwnerLineage=lineage,originalRootCount=len(before),
                addedV1Roots=1,readOnlyFutureRows=True,fullWorkflowProved=False,publicInstallEnabled=False)

def audit(case,candidate,worker_build):
    result=verify(case,candidate,worker_build);shared=base.audit_admitted(case,candidate,worker_build)
    result['negativeAudits']=shared['negativeAudits']+audit_admitted_rows(case,lambda changed:verify(changed,candidate,worker_build))
    return result


def audit_admitted_rows(case,verify_case):
    wrong_epoch = 8 if case['afterOwnedExit']['currentOwnerEpoch'] == 7 else 7
    changes=[('previousRootRecordsUnchanged',False),('currentOwnerEpoch',wrong_epoch),('currentOwnerId','foreign'),
        ('rootCount',0),('rootRows',[]),('previousRootRows',[]),('workerRowsUnchanged',False),
        ('admittedRoot/root/phase','requested'),('admittedRoot/abort/cleanupVerified',False),
        ('admittedRoot/abort/spec/sourceDigest','0'*64),('admittedRoot/abortHistory',[]),
        ('admittedRoot/admission/ownerEpoch',5),('admittedRoot/admission/spec/launchId','foreign'),
        ('admittedRoot/rawAdmissionSha256','0'*64),('admittedRoot/sourceDispatched',True)]
    for path,value in changes:
        bad=copy.deepcopy(case);node=bad['afterOwnedExit'];parts=path.split('/')
        for key in parts[:-1]:node=node[key]
        need(node[parts[-1]]!=value,'No-op admitted audit '+path);node[parts[-1]]=value
        try:verify_case(bad)
        except (ValueError,KeyError,TypeError,IndexError):continue
        raise ValueError('Admitted reader accepted mutation '+path)
    return len(changes)
