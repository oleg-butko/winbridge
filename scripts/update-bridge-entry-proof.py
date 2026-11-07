"""Actual owner function/thread retention; synthetic server/role/Start, no app abort."""
import copy
import importlib.util
from pathlib import Path
import re
import uuid

s=importlib.util.spec_from_file_location('entry_origin',Path(__file__).with_name('update-keeper-creation-proof.py'))
origin=importlib.util.module_from_spec(s);s.loader.exec_module(origin)
need,decode,integer,process=origin.need,origin.decode,origin.integer,origin.process
MODES=('bridge-entry',)
TEST='supervisor::keeper_launch::creation::tests::native::bridge_owner_entry_retains_original_pins_after_unknown_authorization_without_replay'
KIND='bridge_owner_entry_retention_native_unit_proof'
SCOPE='actual owner function/thread/pins/IPC retention; synthetic server/role/Start; forced owned fixture termination, not application abort or actual CLI launch'

def selection(command,log,*,name='bridge-entry',test=TEST):
    expected=['test','-p','winbridge-update','--features','bundled-sqlite','--lib','--locked','--offline','--','--exact',test,'--ignored','--test-threads=1','--nocapture']
    need(command['name']==name and command['log']==name+'.log' and command['executable']=='cargo'
         and type(command['exitCode']) is int and command['exitCode']==0 and command['arguments']==expected,'Wrong entry fixture selection')
    summaries=re.findall(r'^test result: ([^\r\n]+)',log,re.M)
    need(len(summaries)==1 and summaries[0].startswith('ok. 1 passed; 0 failed; 0 ignored;')
         and len(re.findall(r'^test '+re.escape(test)+r' \.\.\.',log,re.M))==1
         and re.search(r'^running 1 test\s*$',log,re.M),'Entry fixture must run exactly once')

def verify(p,source,expected,*,abort_intent=False):
    fields={'schemaVersion','kind','platform','passed','build','syntheticRoleHistory','actualBridgeStartProved','mixedSdkWorkflowProved',
            'keeper','worker','created','rogue','client','replies','workerExitCode','createdExited','rogueExited','originalJobEmpty','domainJobEmpty',
            'noUpdaterSql','windowsOpened','networkStarted','runtimeApplied','installedRuntimeApplied',
            'syntheticAuthorizationServer','actualOriginalWorkerSessionAuthorized','applicationAbortProved','actualCliBinaryLaunched','authorizationServer'}
    if abort_intent:fields.add('abortIntent')
    need(set(p)==fields,'Unknown/missing entry proof fields')
    integer(p['schemaVersion'],1,1);integer(p['workerExitCode'],0,0)
    need(p['kind']==('bridge_abort_intent_native_unit_proof' if abort_intent else KIND) and p['platform']=='windows','Wrong entry proof kind/platform')
    need(all(p[k] is True for k in ('passed','syntheticRoleHistory','syntheticAuthorizationServer','createdExited','rogueExited','originalJobEmpty','domainJobEmpty','noUpdaterSql'))
         and all(p[k] is False for k in ('actualBridgeStartProved','mixedSdkWorkflowProved','windowsOpened','networkStarted','runtimeApplied','installedRuntimeApplied',
                                         'actualOriginalWorkerSessionAuthorized','applicationAbortProved','actualCliBinaryLaunched')),'Unsupported entry scope/effects or unknown cleanup')
    b=p['build']
    need(set(b)=={'version','buildId','sourceCommit','sourceManifestSha256','sourceDirty'}
         and all(type(b[k]) is str and 0<len(b[k])<=128 for k in ('version','buildId'))
         and b['sourceCommit']==source['sourceCommit'] and b['sourceManifestSha256']==source['manifestSha256']
         and b['sourceDirty'] is False,'Wrong clean entry source')
    identities=[process(p[k]) for k in ('keeper','worker','created','rogue')]
    need(len({x[0] for x in identities})==4 and all(x[2:]==identities[0][2:] for x in identities)
         and all(int(x[1])>int(identities[0][1]) for x in identities[1:]),'Wrong actual entry process identities')
    need(all(p[k]==expected[k] for k in ('keeper','worker','created','rogue')),'Entry detached from independent server trace')
    e=expected['bootstrap'];q=expected['command']
    need(e['worker']['process']==p['worker'] and e['keeper']['worker']==p['worker'] and e['keeper']['coordinator']==p['keeper'],'Foreign original worker/keeper')
    for name in ('preparedAtMs','startupDeadlineAtMs'):integer(e[name],minimum=1)
    need(e['startupDeadlineAtMs']-e['preparedAtMs']==20000,'Startup renewed')
    for value in (expected['ticketSha256'],q['envelopeSha256'],q['tokenSha256']):need(type(value)is str and re.fullmatch('[0-9a-f]{64}',value),'Invalid digest')
    need(q==dict(action='attest',sessionId=e['sessionId'],launchId=e['launchId'],envelopeSha256=q['envelopeSha256'],tokenSha256=e['tokenSha256']),'Wrong original request')
    evidence=dict(sessionId=e['sessionId'],launchId=e['launchId'],ticketSha256=expected['ticketSha256'],envelopeSha256=q['envelopeSha256'],process=p['created'],
                  expiresAtMs=e['startupDeadlineAtMs'],image=e['image'],config=e['updaterConfig'],excludedJob=e['excludedJob'],predecessor=e['predecessor'])
    need(type(p['replies'])is list and len(p['replies'])==5,'Wrong creation observations')
    actual={}
    for row in p['replies']:
        need(set(row)=={'peerPid','command','result'},'Unknown reply fields');integer(row['peerPid'],2**32-1,1)
        key=(row['peerPid'],row['command']['action']);need(key not in actual,'Duplicate peer reply');actual[key]=row
        need(row['command']==(dict(action='probe') if key[1]=='probe' else q),'Changed peer request')
    need(set(actual)=={(p['worker']['processId'],'probe'),*((p[k]['processId'],'attest') for k in ('worker','keeper','created','rogue'))},'Wrong peer set')
    need(actual[(p['worker']['processId'],'probe')]['result']==dict(kind='available'),'Worker probe missing')
    need(actual[(p['created']['processId'],'attest')]['result']==dict(kind='attested',evidence=evidence),'Actual recorded entry not attested')
    for k in ('keeper','worker','rogue'):
        row=actual[(p[k]['processId'],'attest')]['result'];need(set(row)=={'kind','message'} and row['kind']=='rejected' and type(row['message'])is str and row['message'],'Foreign child accepted')
    client=p['client'];need(set(client)=={'actualProcess','entryState','liveBeforeFixtureTermination','inputPinsDenyWriteDelete','termination'}
        and client['actualProcess']==p['created'] and client['liveBeforeFixtureTermination']is True and client['inputPinsDenyWriteDelete']is True
        and client['termination']=='owned_fixture_drop_only_not_application_abort','Entry retention/fixture termination missing')
    event=client['entryState'];need(set(event)=={'schemaVersion','kind','phase','message','state','ownerThreadName','baselineDispatchAttempted','originalResourcesRetained','runtimeApplied','publicInstallEnabled'},'Unknown entry event')
    integer(event['schemaVersion'],1,1)
    need(event['kind']=='winbridge_bridge_owner' and event['phase']==('abort_pending' if abort_intent else 'admission_unconfirmed') and event['ownerThreadName']=='winbridge-bridge-owner'
         and type(event['message'])is str and 0<len(event['message'])<=1000 and event['baselineDispatchAttempted']is False
         and event['originalResourcesRetained']is True and event['runtimeApplied']is False and event['publicInstallEnabled']is False,'Wrong actual owner event')
    state=event['state'];state_fields={'sessionId','originalAuthorization','sqlAttempted','migration','openLeaseRetained','ownerRetained','newCommitObserved','existingObserved','reason',
                                       'readySent','handoffSent','handoff','action','readyBindAttempted','readyEndpointBound'}
    if abort_intent:
        state_fields.add('abort')
        need(state['abort']==dict(pending=True,resourcesRetained=True,cleanupConfirmed=False)
             and all(type(v)is bool for v in state['abort'].values()),'Abort intent lost its retained barrier')
    need(set(state)==state_fields,'Unknown actor state')
    need(state['sessionId']==e['sessionId'] and all(state[k] is None for k in ('migration','handoff','action'))
         and all(state[k] is False for k in ('sqlAttempted','openLeaseRetained','ownerRetained','newCommitObserved','existingObserved','readySent','handoffSent'))
         and state['readyBindAttempted']is True and state['readyEndpointBound']is True and type(state['reason'])is str and state['reason'],'Entry performed SQL or lost original phase')
    auth=state['originalAuthorization'];need(set(auth)=={'requestId','attempted','confirmedCurrent','sessionId','reason','updaterJournalRead'}
        and auth['attempted']is True and auth['confirmedCurrent']is False and auth['sessionId']==e['sessionId'] and auth['updaterJournalRead']is False
        and type(auth['reason'])is str and auth['reason'],'Unknown authorization outcome not held')
    need(type(auth['requestId'])is str and str(uuid.UUID(auth['requestId']))==auth['requestId'],'Wrong original nonce')
    server=p['authorizationServer'];need(set(server)=={'observations','sameNonce','syntheticAuthorizationServer','noRepeatObserved'}
        and all(server[k]is True for k in ('sameNonce','syntheticAuthorizationServer','noRepeatObserved')) and type(server['observations'])is list and len(server['observations'])==1,'Repeated/missing authorization request')
    row=server['observations'][0];need(set(row)=={'step','peerPid','requestId'} and row['peerPid']==p['created']['processId'] and row['requestId']==auth['requestId'],'Foreign authorization peer/nonce');integer(row['step'],0,0);integer(row['peerPid'],2**32-1,1)

def audit(files,source,_base):
    log=files['bridge-entry.log'].decode('utf-8-sig');expected=origin.trace(log);p=decode(files['bridge-entry-proof.json']);verify(p,source,expected)
    paths=[('kind','wrong'),('schemaVersion',True),('workerExitCode',False),('passed',False),('build/sourceDirty',True),('build/sourceCommit','0'*40),
           ('createdExited',False),('rogueExited',False),('originalJobEmpty',False),('domainJobEmpty',False),('created/birth','0'),
           ('actualBridgeStartProved',True),('mixedSdkWorkflowProved',True),('syntheticRoleHistory',False),('syntheticAuthorizationServer',False),
           ('actualOriginalWorkerSessionAuthorized',True),('applicationAbortProved',True),('actualCliBinaryLaunched',True),('noUpdaterSql',False),
           ('runtimeApplied',True),('installedRuntimeApplied',True),('networkStarted',True),('windowsOpened',True),
           ('client/liveBeforeFixtureTermination',False),('client/inputPinsDenyWriteDelete',False),('client/termination','application_abort'),
           ('client/actualProcess/processId',1),('client/entryState/phase','serving'),('client/entryState/ownerThreadName','main'),
           ('client/entryState/originalResourcesRetained',False),('client/entryState/baselineDispatchAttempted',True),('client/entryState/runtimeApplied',True),('client/entryState/publicInstallEnabled',True),
           ('client/entryState/state/sqlAttempted',True),('client/entryState/state/ownerRetained',True),('client/entryState/state/newCommitObserved',True),
           ('client/entryState/state/migration',{}),('client/entryState/state/handoff',{}),('client/entryState/state/action',{}),
           ('client/entryState/state/readySent',True),('client/entryState/state/handoffSent',True),('client/entryState/state/readyEndpointBound',False),
           ('client/entryState/state/originalAuthorization/confirmedCurrent',True),('client/entryState/state/originalAuthorization/updaterJournalRead',True),
           ('authorizationServer/noRepeatObserved',False),('authorizationServer/observations/0/step',False),('authorizationServer/observations/0/peerPid',1),
           ('authorizationServer/observations/0/requestId',str(uuid.uuid4()))]
    cases=[]
    for path,value in paths:
        bad=copy.deepcopy(p);parts=path.split('/');node=bad
        for part in parts[:-1]:node=node[int(part)]if isinstance(node,list)else node[part]
        last=int(parts[-1])if isinstance(node,list)else parts[-1];need(node[last]!=value or type(node[last])is not type(value),'No-op mutation');node[last]=value;cases.append((path,bad))
    bad=copy.deepcopy(p);bad['authorizationServer']['observations']*=2;cases.append(('duplicate-request',bad))
    bad=copy.deepcopy(p);bad['client']['entryState']['newOwnerGrant']=True;cases.append(('unknown-grant',bad))
    for name,bad in cases:
        try:verify(bad,source,expected)
        except(ValueError,KeyError,TypeError):continue
        raise ValueError('Entry reader accepted '+name)
    return dict(passed=True,scope=SCOPE,negativeAudits=len(cases),ownerEntryRetentionProved=True,
                originalWorkerActiveAuthorizationProved=False,productionBridgeStartProved=False,actualCliBinaryLaunchProved=False,
                mixedSdkWorkflowProved=False,applicationAbortProved=False)
