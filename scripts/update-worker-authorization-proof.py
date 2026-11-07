"""Native opaque client/nonce/IPC observation. Synthetic authorization server."""
import copy
import importlib.util
from pathlib import Path
import re
import uuid

s=importlib.util.spec_from_file_location('authorization_origin',Path(__file__).with_name('update-keeper-creation-proof.py'))
origin=importlib.util.module_from_spec(s);s.loader.exec_module(origin)
need,decode,integer=origin.need,origin.decode,origin.integer
MODES=('worker-authorization',)
TEST='supervisor::keeper_launch::creation::tests::native::original_worker_authorization_preserves_nonce_pins_after_lost_or_changed_reply'
KIND='worker_bridge_authorization_client_native_unit_proof'
SCOPE='actual opaque client/pins/IPC/nonce; synthetic authorization server and role/Start history'

def selection(command,log):
    expected=['test','-p','winbridge-update','--features','bundled-sqlite','--lib','--locked','--offline','--','--exact',TEST,'--ignored','--test-threads=1','--nocapture']
    need(command['name']=='worker-authorization' and command['log']=='worker-authorization.log'
         and command['executable']=='cargo' and type(command['exitCode']) is int and command['exitCode']==0
         and command['arguments']==expected,'Wrong authorization client selection')
    summaries=re.findall(r'^test result: ([^\r\n]+)',log,re.M)
    need(len(summaries)==1 and summaries[0].startswith('ok. 1 passed; 0 failed; 0 ignored;')
         and len(re.findall(r'^test '+re.escape(TEST)+r' \.\.\.',log,re.M))==1
         and re.search(r'^running 1 test\s*$',log,re.M),'Authorization client fixture did not run exactly once')

def verify(p,source,expected):
    need(p['kind']==KIND and p['syntheticAuthorizationServer'] is True
         and p['actualOriginalWorkerSessionAuthorized'] is False,'Unsupported actual worker authorization claim')
    base=copy.deepcopy(p)
    for key in ('syntheticAuthorizationServer','actualOriginalWorkerSessionAuthorized','authorizationClient','authorizationServer'):
        del base[key]
    base['kind']='keeper_creation_native_unit_proof'
    origin.verify(base,source,expected)
    e=expected['bootstrap'];integer(e['keeperOwnerEpoch'],minimum=1);integer(e['originalJournalSchema'],2**31-1,1)
    client=p['authorizationClient'];server=p['authorizationServer']
    need(set(client)=={'diagnostics','evidence','lostAckRefused','changedOwnerReplyRefused','sameOriginalObservation','noUpdaterSql','admissionPreflight'}
         and all(client[k] is True for k in ('lostAckRefused','changedOwnerReplyRefused','sameOriginalObservation','noUpdaterSql')),
         'Opaque client did not reject unknown/foreign replies')
    d=client['diagnostics']
    need(set(d)=={'requestId','attempted','confirmedCurrent','sessionId','reason','updaterJournalRead'}
         and d['attempted'] is True and d['confirmedCurrent'] is True and d['updaterJournalRead'] is False
         and d['sessionId']==e['sessionId'] and d['reason'] is None,'Wrong original client state')
    need(type(d['requestId']) is str and str(uuid.UUID(d['requestId']))==d['requestId'],'Canonical original nonce required')
    evidence=dict(worker=e['worker'],creation=p['client']['evidence'],keeperOwnerId=e['keeperOwnerId'],
                  keeperOwnerEpoch=e['keeperOwnerEpoch'],originalJournalSchema=e['originalJournalSchema'])
    need(client['evidence']==evidence,'Authorization reply changed original owner/input/process')
    need(set(server)=={'observations','sameNonce','syntheticAuthorizationServer'}
         and server['sameNonce'] is True and server['syntheticAuthorizationServer'] is True,'Wrong server scope')
    preflight=client['admissionPreflight']
    need(set(preflight)=={'lostReply','changedReply','newCommitUnavailable','ownerLockAbsent','sameOriginalObject','noReadyFromCachedAuthorization','noHandoffFromCachedAuthorization','noControlFromCachedAuthorization','noDispatchFromCachedAuthorization'}
         and all(preflight[k] is True for k in ('newCommitUnavailable','ownerLockAbsent','sameOriginalObject','noReadyFromCachedAuthorization','noHandoffFromCachedAuthorization','noControlFromCachedAuthorization','noDispatchFromCachedAuthorization')),
         'Fresh admission requires the same original object and no SQL without refreshed authorization')
    for key in ('lostReply','changedReply'):
        state=preflight[key]
        need(set(state)=={'sessionId','originalAuthorization','sqlAttempted','migration','openLeaseRetained',
                         'ownerRetained','newCommitObserved','existingObserved','reason','readySent','handoffSent','readyBindAttempted','readyEndpointBound','handoff','action'}
             and state['sessionId']==e['sessionId'] and state['migration'] is None
             and state['handoff'] is None and state['action'] is None
             and state['readyBindAttempted'] is True and state['readyEndpointBound'] is True
             and all(state[k] is False for k in ('sqlAttempted','openLeaseRetained','ownerRetained',
                                               'newCommitObserved','existingObserved','readySent','handoffSent'))
             and type(state['reason']) is str and 0<len(state['reason'])<=1000,
             'Fresh admission read SQL or granted effects after unconfirmed authorization')
        auth=state['originalAuthorization']
        need(set(auth)==set(d) and auth['requestId']==d['requestId'] and auth['sessionId']==e['sessionId']
             and auth['attempted'] is True and auth['confirmedCurrent'] is False and auth['updaterJournalRead'] is False
             and type(auth['reason']) is str and 0<len(auth['reason'])<=1000,
             'Fresh admission reconstructed/rebound its original authorization')
    rows=server['observations'];need(type(rows) is list and len(rows)==6,'Six original client exchanges required')
    for step,row in enumerate(rows):
        need(set(row)=={'peerPid','requestId','step'},'Unknown authorization trace fields')
        integer(row['peerPid'],2**32-1,1);integer(row['step'],5)
        need(row['peerPid']==p['created']['processId'] and row['requestId']==d['requestId'] and row['step']==step,
             'Actual peer/nonce/order changed after unknown or changed reply')

def audit(files,source,_base):
    need(set(files)=={'report.json','worker-authorization.log','worker-authorization-proof.json'},'Unexpected authorization proof files')
    p=decode(files['worker-authorization-proof.json']);expected=origin.trace(files['worker-authorization.log'].decode('utf-8-sig'))
    verify(p,source,expected)
    cases=list(origin.mutations(p))
    for path,value in [('actualOriginalWorkerSessionAuthorized',True),('syntheticAuthorizationServer',False),
        ('authorizationClient/lostAckRefused',False),('authorizationClient/changedOwnerReplyRefused',False),
        ('authorizationClient/sameOriginalObservation',False),('authorizationClient/noUpdaterSql',False),
        ('authorizationClient/diagnostics/attempted',False),('authorizationClient/diagnostics/confirmedCurrent',False),
        ('authorizationClient/diagnostics/updaterJournalRead',True),('authorizationClient/diagnostics/requestId','bad'),
        ('authorizationClient/evidence/keeperOwnerEpoch',1),('authorizationClient/evidence/originalJournalSchema',999),
        ('authorizationServer/sameNonce',False),('authorizationServer/syntheticAuthorizationServer',False),
        ('authorizationClient/admissionPreflight/ownerLockAbsent',False),
        ('authorizationClient/admissionPreflight/sameOriginalObject',False),
        ('authorizationClient/admissionPreflight/newCommitUnavailable',False),
        ('authorizationClient/admissionPreflight/lostReply/sqlAttempted',True),
        ('authorizationClient/admissionPreflight/changedReply/originalAuthorization/confirmedCurrent',True),
        ('authorizationClient/admissionPreflight/changedReply/originalAuthorization/requestId',str(uuid.uuid4())),
        ('authorizationClient/admissionPreflight/lostReply/newCommitObserved',True),
        ('authorizationClient/admissionPreflight/changedReply/ownerRetained',True),
        ('authorizationClient/admissionPreflight/changedReply/readySent',True),
        ('authorizationClient/admissionPreflight/changedReply/handoffSent',True),
        ('authorizationClient/admissionPreflight/lostReply/readyBindAttempted',False),
        ('authorizationClient/admissionPreflight/changedReply/readyEndpointBound',False),
        ('authorizationClient/admissionPreflight/noReadyFromCachedAuthorization',False),
        ('authorizationClient/admissionPreflight/noHandoffFromCachedAuthorization',False),
        ('authorizationClient/admissionPreflight/noControlFromCachedAuthorization',False),
        ('authorizationClient/admissionPreflight/noDispatchFromCachedAuthorization',False),
        ('authorizationClient/admissionPreflight/lostReply/action',{'baselineApprovalHeld':True}),
        ('authorizationClient/admissionPreflight/lostReply/handoff',{'knownCommit':True})]:
        bad=copy.deepcopy(p);parts=path.split('/');node=bad
        for part in parts[:-1]:node=node[part]
        need(node[parts[-1]]!=value or type(node[parts[-1]]) is not type(value),'No-op authorization mutation '+path)
        node[parts[-1]]=value;cases.append((path,bad))
    for name in ('new-nonce','wrong-peer','duplicate-step','missing-exchange'):
        bad=copy.deepcopy(p);rows=bad['authorizationServer']['observations']
        if name=='new-nonce':rows[1]['requestId']=str(uuid.uuid4())
        elif name=='wrong-peer':rows[1]['peerPid']=p['worker']['processId']
        elif name=='duplicate-step':rows[1]['step']=0
        else:rows.pop()
        cases.append((name,bad))
    for name,bad in cases:
        try:verify(bad,source,expected)
        except (ValueError,KeyError,TypeError):continue
        raise ValueError('Authorization client reader accepted '+name)
    return dict(passed=True,scope=SCOPE,negativeAudits=len(cases),opaqueAuthorizationClientProved=True,
                freshAdmissionAuthorizationRefusalProved=True,
                originalWorkerActiveAuthorizationProved=False,productionBridgeStartProved=False,mixedSdkWorkflowProved=False)
