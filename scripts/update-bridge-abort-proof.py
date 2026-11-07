"""Actual authenticated abort intent; synthetic role/Start, no application cleanup."""
import copy
import importlib.util
from pathlib import Path
import uuid
s=importlib.util.spec_from_file_location('abort_entry',Path(__file__).with_name('update-bridge-entry-proof.py'))
entry=importlib.util.module_from_spec(s);s.loader.exec_module(entry)
need,decode,integer=entry.need,entry.decode,entry.integer
MODES=('bridge-abort',)
TEST='supervisor::keeper_launch::creation::tests::native::bridge_abort_intent_latches_only_original_peer_before_sql_without_replaying_authorization'
KIND='bridge_abort_intent_native_unit_proof'
SCOPE='actual original peer/owner entry abort intent interrupts pending authorization; synthetic role/Start/server; forced fixture termination, no application cleanup/lease release/closing owner fence'
def selection(command,log):entry.selection(command,log,name='bridge-abort',test=TEST)
def verify(p,source,expected):
    entry.verify(p,source,expected,abort_intent=True)
    a=p['abortIntent'];e=expected['bootstrap']
    need(set(a)=={'binding','requestWrites','firstAckObserved','pending','repeated','foreignPeer','negatives','changedCorrelationRejected','originalAuthorizationInterrupted','cleanupConfirmed','leaseReleaseConfirmed','closingOwnerFenceProved'},'Unknown/missing abort evidence')
    b=a['binding'];need(set(b)=={'requestId','sessionId','launchId','envelopeSha256'}
        and type(b['requestId'])is str and str(uuid.UUID(b['requestId']))==b['requestId']
        and b['sessionId']==e['sessionId'] and b['launchId']==e['launchId']
        and b['envelopeSha256']==expected['command']['envelopeSha256'],'Foreign abort binding')
    integer(a['requestWrites'],1,1)
    need(a['firstAckObserved']is False and a['changedCorrelationRejected']is True and a['originalAuthorizationInterrupted']is True
        and all(a[k]is False for k in ('cleanupConfirmed','leaseReleaseConfirmed','closingOwnerFenceProved')),'Unproved abort replay/cleanup/closure claim')
    response=dict(bridgeAbortVersion=1,requestId=b['requestId'],result=dict(kind='pending',binding=b))
    need(a['pending']==a['repeated']==response and type(a['pending']['bridgeAbortVersion'])is int,'Abort receipt changed or claims completion')
    need(a['foreignPeer']==dict(process=p['rogue'],rejected=True) and a['foreignPeer']['rejected']is True,'Foreign original-creator child accepted abort')
    negatives=[dict(case=k,rejected=True,originalAuthorizationStillPending=True) for k in ('observe_before_request','foreign_token','foreign_input')]
    need(a['negatives']==negatives and all(r[k]is True for r in a['negatives']for k in ('rejected','originalAuthorizationStillPending')),'Invalid frame interrupted original authorization or missing negative')
def audit(files,source,_base):
    log=files['bridge-abort.log'].decode('utf-8-sig');expected=entry.origin.trace(log)
    p=decode(files['bridge-abort-proof.json']);verify(p,source,expected)
    paths=[('kind','wrong'),('passed',False),('build/sourceDirty',True),('build/sourceCommit','0'*40),
           ('createdExited',False),('originalJobEmpty',False),('domainJobEmpty',False),('noUpdaterSql',False),
           ('actualOriginalWorkerSessionAuthorized',True),('actualBridgeStartProved',True),('applicationAbortProved',True),
           ('actualCliBinaryLaunched',True),('mixedSdkWorkflowProved',True),('runtimeApplied',True),('networkStarted',True),
           ('client/liveBeforeFixtureTermination',False),('client/inputPinsDenyWriteDelete',False),('client/termination','application_abort'),
           ('client/entryState/phase','serving'),('client/entryState/ownerThreadName','main'),('client/entryState/originalResourcesRetained',False),
           ('client/entryState/state/sqlAttempted',True),('client/entryState/state/newCommitObserved',True),
           ('client/entryState/state/abort/pending',False),('client/entryState/state/abort/resourcesRetained',False),('client/entryState/state/abort/cleanupConfirmed',True),
           ('client/entryState/state/originalAuthorization/confirmedCurrent',True),('authorizationServer/noRepeatObserved',False),
           ('abortIntent/binding/sessionId',str(uuid.uuid4())),('abortIntent/binding/requestId','bad'),
           ('abortIntent/requestWrites',2),('abortIntent/firstAckObserved',True),('abortIntent/pending/result/kind','completed'),
           ('abortIntent/repeated/requestId',str(uuid.uuid4())),('abortIntent/foreignPeer/rejected',False),
           ('abortIntent/negatives/0/originalAuthorizationStillPending',False),('abortIntent/negatives/1/rejected',False),
           ('abortIntent/negatives/2/case','foreign'),('abortIntent/changedCorrelationRejected',False),('abortIntent/originalAuthorizationInterrupted',False),
           ('abortIntent/cleanupConfirmed',True),('abortIntent/leaseReleaseConfirmed',True),('abortIntent/closingOwnerFenceProved',True)]
    for path,value in paths:
        bad=copy.deepcopy(p);parts=path.split('/');node=bad
        for part in parts[:-1]:node=node[int(part)]if isinstance(node,list)else node[part]
        last=int(parts[-1])if isinstance(node,list)else parts[-1];need(node[last]!=value,'No-op mutation');node[last]=value
        try:verify(bad,source,expected)
        except(ValueError,KeyError,TypeError):continue
        raise ValueError('Abort reader accepted '+path)
    return dict(passed=True,scope=SCOPE,negativeAudits=len(paths),originalPeerAbortIntentProved=True,
        originalWorkerActiveAuthorizationProved=False,productionBridgeStartProved=False,actualCliBinaryLaunchProved=False,
        mixedSdkWorkflowProved=False,applicationAbortProved=False,leaseReleaseProved=False,closingOwnerFenceProved=False)
