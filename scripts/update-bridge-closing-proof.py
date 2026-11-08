"""Direct keeper closing/normal CLI exit. Synthetic role and worker confirmation."""
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import uuid

spec=importlib.util.spec_from_file_location('closing_origin',Path(__file__).with_name('update-keeper-creation-proof.py'))
origin=importlib.util.module_from_spec(spec);spec.loader.exec_module(origin)
need,decode,integer,process=origin.need,origin.decode,origin.integer,origin.process
MODES=('bridge-closing',)
TEST='supervisor::keeper_launch::creation::tests::native::bridge_abort_closing_reports_once_and_releases_entry_pins_on_normal_exit'
KIND='bridge_abort_closing_native_unit_proof'
FEATURES='winbridge-worker/bundled-sqlite,winbridge-worker/update-validation,winbridge-update/bundled-sqlite,winbridge-update/update-validation'
SCOPE='actual updater CLI/direct created-child keeper report/lost ACK/normal exit/input pin release; synthetic role/Start/worker confirmation; no SQL or mixed-SDK workflow'

def digest(value,domain):
    raw=json.dumps(value,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
    return hashlib.sha256(domain.encode()+b'\n'+raw).hexdigest()

def canonical_uuid(value):
    return type(value)is str and str(uuid.UUID(value))==value

def selections(commands,files):
    need(len(commands)==2,'Exactly build and native closing commands required')
    build,test=commands
    for c in commands:need(c['executable']=='cargo' and type(c['exitCode'])is int and c['exitCode']==0,'Native command failed')
    need(build['name']=='bridge-closing-updater-build' and build['log']==build['name']+'.log'
         and build['arguments']==['build','-p','winbridge-update','--features',FEATURES,'--bin','winbridge-update','--locked','--offline'],'Wrong real updater build')
    need(test['name']=='bridge-closing' and test['log']=='bridge-closing.log'
         and test['arguments']==['test','-p','winbridge-update','--features',FEATURES,'--lib','--locked','--offline','--','--exact',TEST,'--ignored','--test-threads=1','--nocapture'],'Wrong closing fixture selector')
    log=files[test['log']].decode('utf-8-sig')
    summaries=re.findall(r'^test result: ([^\r\n]+)',log,re.M)
    need(len(summaries)==1 and summaries[0].startswith('ok. 1 passed; 0 failed; 0 ignored;')
         and len(re.findall(r'^test '+re.escape(TEST)+r' \.\.\.',log,re.M))==1
         and re.search(r'^running 1 test\s*$',log,re.M),'Closing fixture did not execute exactly once')

def verify(p,source,expected,stderr,trace,*,updater_schema):
    fields={'schemaVersion','kind','platform','passed','build','syntheticRoleHistory','actualBridgeStartProved','mixedSdkWorkflowProved',
            'keeper','worker','created','rogue','client','replies','workerExitCode','createdExited','rogueExited','originalJobEmpty','domainJobEmpty',
            'noUpdaterSql','windowsOpened','networkStarted','runtimeApplied','installedRuntimeApplied','syntheticAuthorizationServer',
            'actualOriginalWorkerSessionAuthorized','applicationAbortProved','actualCliBinaryLaunched','authorizationServer','abortIntent','closing','updaterDescriptor'}
    need(set(p)==fields,'Unknown/missing closing proof fields')
    integer(p['schemaVersion'],1,1);integer(p['workerExitCode'],0,0)
    need(p['kind']==KIND and p['platform']=='windows','Wrong closing proof kind/platform')
    need(all(p[k]is True for k in ('passed','syntheticRoleHistory','syntheticAuthorizationServer','createdExited','rogueExited','originalJobEmpty','domainJobEmpty','noUpdaterSql','actualCliBinaryLaunched'))
         and all(p[k]is False for k in ('actualBridgeStartProved','mixedSdkWorkflowProved','windowsOpened','networkStarted','runtimeApplied','installedRuntimeApplied','actualOriginalWorkerSessionAuthorized','applicationAbortProved')),'Unsupported closing scope/unknown cleanup')
    build=p['build']
    need(build['sourceCommit']==source['sourceCommit'] and build['sourceManifestSha256']==source['manifestSha256'] and build['sourceDirty']is False,'Wrong clean native source')
    ids=[process(p[k])for k in ('keeper','worker','created','rogue')]
    need(len({x[0]for x in ids})==4 and all(x[2:]==ids[0][2:]for x in ids)
         and all(int(x[1])>int(ids[0][1])for x in ids[1:]),'Not four actual original process identities')
    need(all(p[k]==expected[k]for k in ('keeper','worker','created','rogue')),'Detached original process trace')
    e=expected['bootstrap'];q=expected['command']
    need(e['worker']['process']==p['worker'] and e['keeper']['worker']==p['worker'] and e['keeper']['coordinator']==p['keeper'],'Foreign original keeper/worker')
    need(type(e['originalJournalSchema'])is int and type(e['updaterJournalSchema'])is int
         and e['originalJournalSchema']==e['updaterJournalSchema']==updater_schema,'Wrong source-bound schema, no mixed proof')
    need(type(e['preparedAtMs'])is int and type(e['startupDeadlineAtMs'])is int
         and e['startupDeadlineAtMs']-e['preparedAtMs']==20000,'Original startup budget changed')
    need(p['updaterDescriptor']==e['updaterDescriptor'] and p['updaterDescriptor']['role']=='updater'
         and p['updaterDescriptor']['build']['sourceCommit']==source['sourceCommit']
         and p['updaterDescriptor']['build']['sourceManifestSha256']==source['manifestSha256']
         and p['updaterDescriptor']['build']['sourceDirty']is False,'CLI image detached from the frozen source')
    creation=dict(sessionId=e['sessionId'],launchId=e['launchId'],ticketSha256=expected['ticketSha256'],envelopeSha256=q['envelopeSha256'],process=p['created'],
                  expiresAtMs=e['startupDeadlineAtMs'],image=e['image'],config=e['updaterConfig'],excludedJob=e['excludedJob'],predecessor=e['predecessor'])
    need(type(p['replies'])is list and len(p['replies'])==5,'Wrong original creation peer observations')
    rows={}
    for row in p['replies']:
        need(set(row)=={'peerPid','command','result'},'Unknown creation reply fields');integer(row['peerPid'],2**32-1,1)
        key=(row['peerPid'],row['command']['action']);need(key not in rows,'Repeated creation peer');rows[key]=row
        need(row['command']==(dict(action='probe')if key[1]=='probe'else q),'Changed creation correlation')
    need(set(rows)=={(p['worker']['processId'],'probe'),*((p[k]['processId'],'attest')for k in ('keeper','worker','created','rogue'))},'Wrong creator peer set')
    need(rows[(p['created']['processId'],'attest')]['result']==dict(kind='attested',evidence=creation)
         and rows[(p['worker']['processId'],'probe')]['result']==dict(kind='available'),'No original created-child attestation')
    for role in ('keeper','worker','rogue'):need(rows[(p[role]['processId'],'attest')]['result']['kind']=='rejected','Noncreated peer attested')
    client=p['client']
    need(set(client)=={'actualProcess','entryState','liveBeforeClosing','inputPinsDenyWriteDelete','termination'}
         and client['actualProcess']==p['created'] and client['liveBeforeClosing']is True and client['inputPinsDenyWriteDelete']is True
         and client['termination']=='normal_cli_exit_after_direct_keeper_ack','Forced cleanup cannot prove normal closure')
    initial=client['entryState']
    need(initial['phase']=='abort_pending' and initial['ownerThreadName']=='winbridge-bridge-owner'
         and all(initial['state'][k]is False for k in ('sqlAttempted','ownerRetained','openLeaseRetained','newCommitObserved','existingObserved'))
         and initial['originalResourcesRetained']is True and initial['runtimeApplied']is False and initial['publicInstallEnabled']is False,'No held original no-SQL entry')
    auth=p['authorizationServer'];need(auth['sameNonce']is True and auth['noRepeatObserved']is True and auth['syntheticAuthorizationServer']is True
        and len(auth['observations'])==1 and auth['observations'][0]['peerPid']==p['created']['processId'],'Original authorization replayed')
    a=p['abortIntent'];abort=a['binding']
    need(abort['sessionId']==e['sessionId'] and abort['launchId']==e['launchId'] and abort['envelopeSha256']==q['envelopeSha256'] and canonical_uuid(abort['requestId']),'Foreign abort binding')
    integer(a['requestWrites'],1,1)
    need(a['originalAuthorizationInterrupted']is True and a['firstAckObserved']is False and a['changedCorrelationRejected']is True
         and a['foreignPeer']==dict(process=p['rogue'],rejected=True) and a['foreignPeer']['rejected']is True
         and all(a[k]is False for k in ('cleanupConfirmed','leaseReleaseConfirmed','closingOwnerFenceProved')),'Abort intent cannot claim cleanup/next owner')
    pending=dict(bridgeAbortVersion=1,requestId=abort['requestId'],result=dict(kind='pending',binding=abort))
    need(a['pending']==a['repeated']==pending,'Original abort pending/lost ACK observation changed')
    integer(a['pending']['bridgeAbortVersion'],1,1);integer(a['repeated']['bridgeAbortVersion'],1,1)
    negatives=[dict(case=k,rejected=True,originalAuthorizationStillPending=True)for k in ('observe_before_request','foreign_token','foreign_input')]
    need(a['negatives']==negatives and all(n[k]is True for n in a['negatives']for k in ('rejected','originalAuthorizationStillPending')),'Missing original invalid-frame authorization guards')
    need(auth['observations'][0]['requestId']==initial['state']['originalAuthorization']['requestId']
         and type(auth['observations'][0]['step'])is int and auth['observations'][0]['step']==0,'Original authorization nonce/step changed')
    closing=p['closing']
    need(set(closing)=={'trace','worker','createdExitCode','closingAckLossInjected','lateAfterStartupDeadline','inputPinsReleasedByNormalExit','entryRetirementEvent','noCurrentDbOwnerClaim','keeperNextLaunchAllowed','normalEntryExitProved'},'Unknown closing result fields')
    integer(closing['createdExitCode'],0,0)
    need(all(closing[k]is True for k in ('closingAckLossInjected','lateAfterStartupDeadline','inputPinsReleasedByNormalExit','noCurrentDbOwnerClaim','normalEntryExitProved'))
         and closing['keeperNextLaunchAllowed']is False,'Unproved exit/pin release or V1 relaunch')
    worker=closing['worker'];integer(worker['prepareWrites'],1,1);integer(worker['confirmWrites'],1,1)
    need(worker['workerRelayReportRejected']is True and worker['syntheticWorkerConfirmation']is True and worker['futureUpdaterSqlRead']is False
         and worker['siblingReport']==dict(process=p['rogue'],rejected=True) and worker['siblingReport']['rejected']is True,'Relayed/copied report minted closure')
    challenge=worker['challenge'];confirmation=worker['confirmation']
    need(challenge['abort']==abort and challenge['updater']==p['created'] and canonical_uuid(challenge['challengeId'])
         and challenge['subject']==dict(kind='no_sql_attempt'),'No-SQL challenge invented a DB owner')
    need(confirmation['challengeSha256']==digest(challenge,'winbridge.bridge.abort.cleanup.v1') and canonical_uuid(confirmation['observationId'])
         and confirmation['observationId']!=challenge['challengeId'] and confirmation['lease']is None,'Foreign no-SQL worker confirmation')
    integer(confirmation['observedAtMs'],minimum=e['startupDeadlineAtMs'])
    need(type(worker['workerConfirmAckObserved'])is bool,'Worker confirmation ACK observation must be typed')
    if worker['workerConfirmAckObserved']:
        integer(worker['workerConfirmed']['bridgeAbortVersion'],1,1)
        need(worker['workerConfirmed']==dict(bridgeAbortVersion=1,requestId=abort['requestId'],result=dict(kind='worker_confirmed',confirmation=confirmation)),'Worker confirmation receipt changed')
    else:
        need(worker['workerConfirmed']is None,'Unknown ACK cannot construct a response receipt')
    observation=worker['observation'];report=observation['report']
    need(set(report)=={'closingId','creation','abort','originalOwnerId','originalOwnerEpoch','originalJournalSchema','tokenSha256','subject'},'Unknown direct report fields')
    need(report['creation']==creation and report['abort']==abort and report['originalOwnerId']==e['keeperOwnerId']
         and report['originalOwnerEpoch']==e['keeperOwnerEpoch'] and report['originalJournalSchema']==updater_schema
         and report['tokenSha256']==e['tokenSha256'] and canonical_uuid(report['closingId'])
         and report['subject']==dict(kind='no_sql_attempt',workerConfirmationSha256=digest(confirmation,'winbridge.bridge.abort.cleanup.v1')),'Wrong direct report/historical owner or invented current owner')
    report_hash=digest(report,'winbridge.keeper.bridge-closing.v1')
    need(type(observation['normalExitObserved'])is bool and observation==dict(report=report,reportSha256=report_hash,normalExitObserved=True,reason=None),'Normal exit/immutable report was not observed')
    need(closing['trace']==trace and type(trace)is list and trace,'Closing detached from independent receiver trace')
    binding=dict(sessionId=e['sessionId'],launchId=e['launchId'],ticketSha256=expected['ticketSha256'],envelopeSha256=q['envelopeSha256'],abortRequestId=abort['requestId'])
    counts=dict(report=0,child_observe=0,worker_observe=0,worker_relay=0,sibling_relay=0)
    for row in trace:
        need(set(row)=={'peerPid','request','response','ackLost','receivedAtMs'},'Unknown closing receiver fields')
        integer(row['peerPid'],2**32-1,1);integer(row['receivedAtMs'],minimum=e['startupDeadlineAtMs'])
        req,res=row['request'],row['response'];cmd=req['command'];peer=row['peerPid']
        need(set(req)=={'keeperBridgeClosingVersion','requestId','binding','command'} and set(res)=={'keeperBridgeClosingVersion','requestId','result'},'Unknown closing frame fields')
        integer(req['keeperBridgeClosingVersion'],1,1);integer(res['keeperBridgeClosingVersion'],1,1)
        need(req['keeperBridgeClosingVersion']==res['keeperBridgeClosingVersion']==1 and canonical_uuid(req['requestId'])
             and res['requestId']==req['requestId'] and req['binding']==e['keeper'],'Foreign closing protocol/peer scope')
        if cmd['kind']=='report':
            need(cmd==dict(kind='report',report=report),'Closing Report changed')
            if peer==p['created']['processId']:
                counts['report']+=1;need(row['ackLost']is True and res['result']==dict(kind='status',observation=dict(report=report,reportSha256=report_hash,normalExitObserved=False,reason=None)),'Original report not retained before lost ACK')
            else:
                key='worker_relay'if peer==p['worker']['processId']else'sibling_relay';counts[key]+=1
                need(peer in (p['worker']['processId'],p['rogue']['processId']) and row['ackLost']is False and res['result']['kind']=='rejected','Nonoriginal Report accepted')
        else:
            need(cmd['kind']=='observe' and cmd['closing']==binding and row['ackLost']is False,'Changed closing observation/ACK')
            if peer==p['created']['processId']:
                counts['child_observe']+=1;need(cmd['reportSha256']==report_hash,'Child adopted unissued report')
            else:
                need(peer==p['worker']['processId'] and cmd['reportSha256']in (None,report_hash),'Foreign closing observer/digest');counts['worker_observe']+=1
            value=res['result'];need(value['kind']=='status','Original closing observation failed')
            if value['observation']is not None:
                o=value['observation'];need(o['report']==report and o['reportSha256']==report_hash and type(o['normalExitObserved'])is bool and o['reason']is None,'Closing snapshot changed')
    need(counts['report']==counts['worker_relay']==counts['sibling_relay']==1 and counts['child_observe']>=1 and counts['worker_observe']>=1,'Missing/repeated original report/lost ACK or negative peers')
    events=[decode(line.encode())for line in stderr.splitlines()if line.startswith('{')]
    event=closing['entryRetirementEvent'];need(event in events and event['kind']=='winbridge_bridge_owner' and event['phase']=='sql_and_authority_retired'
        and event['ownerThreadName']=='winbridge-bridge-owner' and event['runtimeApplied']is False and event['publicInstallEnabled']is False,'Missing actual CLI retirement diagnostic')
    state=event['state'];need(state['sqlAttempted']is False and state['ownerRetained']is False and state['openLeaseRetained']is False
        and state['sqlAndAuthorityRetired']is True and state['closing']==dict(closingId=report['closingId'],reportSha256=report_hash,reportIssued=True,keeperAcknowledged=True),'Entry exited before SAME direct ACK or hid a SQL scope')


def audit(files,source,_base,*,updater_schema):
    need(set(files)=={'report.json','bridge-closing-updater-build.log','bridge-closing.log','bridge-closing-proof.json','bridge-closing-entry-stderr.log'},'Unexpected closing evidence files')
    log=files['bridge-closing.log'].decode('utf-8-sig');expected=origin.trace(log)
    trace=[decode(line.split('WINBRIDGE_CLOSING_SERVER=',1)[1].encode())for line in log.splitlines()if 'WINBRIDGE_CLOSING_SERVER='in line]
    stderr=files['bridge-closing-entry-stderr.log'].decode('utf-8-sig');proof=decode(files['bridge-closing-proof.json'])
    verify(proof,source,expected,stderr,trace,updater_schema=updater_schema)
    mutations=[('kind','wrong'),('passed',False),('build/sourceDirty',True),('createdExited',False),('originalJobEmpty',False),
               ('actualCliBinaryLaunched',False),('applicationAbortProved',True),('mixedSdkWorkflowProved',True),('noUpdaterSql',False),
               ('client/termination','owned_fixture_drop'),('client/inputPinsDenyWriteDelete',False),('authorizationServer/noRepeatObserved',False),
               ('closing/createdExitCode',False),('closing/createdExitCode',1),('closing/inputPinsReleasedByNormalExit',False),
               ('closing/normalEntryExitProved',False),('closing/keeperNextLaunchAllowed',True),('closing/worker/workerRelayReportRejected',False),
               ('closing/worker/siblingReport/rejected',False),('closing/worker/prepareWrites',2),('closing/worker/confirmWrites',2),
               ('closing/worker/observation/normalExitObserved',False),('closing/worker/observation/reportSha256','0'*64),
               ('closing/worker/challenge/subject/kind','before_source'),('closing/worker/confirmation/lease',{}),
               ('closing/worker/futureUpdaterSqlRead',True),('closing/entryRetirementEvent/state/sqlAndAuthorityRetired',False),
               ('closing/entryRetirementEvent/state/closing/keeperAcknowledged',False)]
    for path,value in mutations:
        bad=copy.deepcopy(proof);node=bad;parts=path.split('/')
        for name in parts[:-1]:node=node[name]
        need(node[parts[-1]]!=value or type(node[parts[-1]])is not type(value),'No-op closing mutation')
        node[parts[-1]]=value
        try:verify(bad,source,expected,stderr,trace,updater_schema=updater_schema)
        except(ValueError,KeyError,TypeError,AssertionError):continue
        raise ValueError('Closing reader accepted '+path)
    return dict(passed=True,scope=SCOPE,negativeAudits=len(mutations),normalEntryExitProved=True,actualCliBinaryLaunchProved=True,
                originalWorkerActiveAuthorizationProved=False,productionBridgeStartProved=False,applicationAbortProved=False,
                sqlAbortClosureProved=False,closingOwnerNextLaunchProved=False,mixedSdkWorkflowProved=False)
