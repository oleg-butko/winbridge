"""Synthetic reader inputs only; these tests are not Windows execution evidence."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest
import uuid

def load(name,file):
    s=importlib.util.spec_from_file_location(name,Path(__file__).with_name(file));m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
p=load('closing_reader','update-bridge-closing-proof.py')
old=load('closing_abort_fixture','test-update-bridge-abort-proof.py')

def fixture():
    proof,source,expected,_=old.fixture();e=expected['bootstrap']
    e.update(originalJournalSchema=26,updaterJournalSchema=26,keeperOwnerId=str(uuid.uuid4()),keeperOwnerEpoch=3,
             updaterDescriptor=dict(role='updater',build=copy.deepcopy(proof['build'])))
    proof['kind']=p.KIND;proof['actualCliBinaryLaunched']=True;proof['updaterDescriptor']=copy.deepcopy(e['updaterDescriptor'])
    client=proof['client'];client['liveBeforeClosing']=client.pop('liveBeforeFixtureTermination');client['termination']='normal_cli_exit_after_direct_keeper_ack'
    creation=next(r['result']['evidence']for r in proof['replies']if r['result']['kind']=='attested')
    abort=proof['abortIntent']['binding']
    challenge=dict(challengeId=str(uuid.uuid4()),abort=copy.deepcopy(abort),updater=copy.deepcopy(proof['created']),subject=dict(kind='no_sql_attempt'))
    confirmation=dict(challengeSha256=p.digest(challenge,'winbridge.bridge.abort.cleanup.v1'),observationId=str(uuid.uuid4()),observedAtMs=120001,lease=None)
    report=dict(closingId=str(uuid.uuid4()),creation=copy.deepcopy(creation),abort=copy.deepcopy(abort),originalOwnerId=e['keeperOwnerId'],originalOwnerEpoch=3,
                originalJournalSchema=26,tokenSha256=e['tokenSha256'],subject=dict(kind='no_sql_attempt',workerConfirmationSha256=p.digest(confirmation,'winbridge.bridge.abort.cleanup.v1')))
    digest=p.digest(report,'winbridge.keeper.bridge-closing.v1')
    observation=dict(report=copy.deepcopy(report),reportSha256=digest,normalExitObserved=False,reason=None)
    normal=copy.deepcopy(observation);normal['normalExitObserved']=True
    binding=dict(sessionId=e['sessionId'],launchId=e['launchId'],ticketSha256=expected['ticketSha256'],envelopeSha256=expected['command']['envelopeSha256'],abortRequestId=abort['requestId'])
    trace=[]
    def row(role,cmd,result,lost=False):
        request=dict(keeperBridgeClosingVersion=1,requestId=str(uuid.uuid4()),binding=copy.deepcopy(e['keeper']),command=copy.deepcopy(cmd))
        response=dict(keeperBridgeClosingVersion=1,requestId=request['requestId'],result=copy.deepcopy(result))
        trace.append(dict(peerPid=proof[role]['processId'],request=request,response=response,ackLost=lost,receivedAtMs=120002+len(trace)))
    report_cmd=dict(kind='report',report=report);observe=dict(kind='observe',closing=binding,reportSha256=digest)
    row('created',report_cmd,dict(kind='status',observation=observation),True)
    row('worker',dict(observe,reportSha256=None),dict(kind='status',observation=observation))
    row('worker',report_cmd,dict(kind='rejected',message='Actual created child required'))
    row('rogue',report_cmd,dict(kind='rejected',message='Actual created child required'))
    row('created',observe,dict(kind='status',observation=observation))
    row('worker',observe,dict(kind='status',observation=normal))
    event=copy.deepcopy(client['entryState']);event.update(phase='sql_and_authority_retired',message=None)
    event['state']['sqlAndAuthorityRetired']=True
    event['state']['closing']=dict(closingId=report['closingId'],reportSha256=digest,reportIssued=True,keeperAcknowledged=True)
    worker=dict(observation=normal,challenge=challenge,confirmation=confirmation,workerConfirmAckObserved=True,workerConfirmed=dict(bridgeAbortVersion=1,requestId=abort['requestId'],result=dict(kind='worker_confirmed',confirmation=confirmation)),
                prepareWrites=1,confirmWrites=1,workerRelayReportRejected=True,siblingReport=dict(process=copy.deepcopy(proof['rogue']),rejected=True),syntheticWorkerConfirmation=True,futureUpdaterSqlRead=False)
    closing=dict(trace=copy.deepcopy(trace),worker=worker,createdExitCode=0,closingAckLossInjected=True,lateAfterStartupDeadline=True,
                 inputPinsReleasedByNormalExit=True,entryRetirementEvent=event,noCurrentDbOwnerClaim=True,keeperNextLaunchAllowed=False,normalEntryExitProved=True)
    proof['closing']=closing
    log='running 1 test\ntest '+p.TEST+' ... WINBRIDGE_CREATION_SERVER='+json.dumps(expected)+'\n'
    log+=''.join('WINBRIDGE_CLOSING_SERVER='+json.dumps(r)+'\n'for r in trace)
    log+='ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 100 filtered out; finished in 21.0s\n'
    files={'report.json':b'{}','bridge-closing-updater-build.log':b'Finished dev build', 'bridge-closing.log':log.encode(),
           'bridge-closing-proof.json':json.dumps(proof).encode(),'bridge-closing-entry-stderr.log':json.dumps(event).encode()}
    return proof,source,expected,trace,files

class ClosingProof(unittest.TestCase):
    def test_complete_source_bound_scope_and_every_negative_mutation(self):
        _,source,_,_,files=fixture();r=p.audit(files,source,None,updater_schema=26)
        self.assertTrue(r['normalEntryExitProved']);self.assertTrue(r['actualCliBinaryLaunchProved']);self.assertGreaterEqual(r['negativeAudits'],28)
        for key in ('productionBridgeStartProved','originalWorkerActiveAuthorizationProved','applicationAbortProved','sqlAbortClosureProved','closingOwnerNextLaunchProved','mixedSdkWorkflowProved'):self.assertFalse(r[key])
    def test_copied_report_missing_direct_ack_duplicate_report_and_wrong_peer_fail(self):
        proof,source,expected,trace,files=fixture();stderr=files['bridge-closing-entry-stderr.log'].decode()
        for fault in ('lost-trace','duplicate-report','changed-peer','changed-report','missing-cli-event','wrong-schema'):
            bad=copy.deepcopy(proof);rows=copy.deepcopy(trace);err=stderr;schema=26
            if fault=='lost-trace':rows=[]
            elif fault=='duplicate-report':rows.append(copy.deepcopy(rows[0]));bad['closing']['trace']=copy.deepcopy(rows)
            elif fault=='changed-peer':rows[0]['peerPid']=proof['worker']['processId'];bad['closing']['trace']=copy.deepcopy(rows)
            elif fault=='changed-report':bad['closing']['worker']['observation']['report']['originalOwnerEpoch']+=1
            elif fault=='missing-cli-event':err=''
            else:schema=25
            with self.subTest(fault=fault),self.assertRaises((ValueError,KeyError,TypeError)):
                p.verify(bad,source,expected,err,rows,updater_schema=schema)
    def test_exact_build_and_native_selection_and_no_extra_ignored_run(self):
        _,_,_,_,files=fixture()
        commands=[dict(name='bridge-closing-updater-build',log='bridge-closing-updater-build.log',executable='cargo',exitCode=0,
                       arguments=['build','-p','winbridge-update','--features',p.FEATURES,'--bin','winbridge-update','--locked','--offline']),
                  dict(name='bridge-closing',log='bridge-closing.log',executable='cargo',exitCode=0,
                       arguments=['test','-p','winbridge-update','--features',p.FEATURES,'--lib','--locked','--offline','--','--exact',p.TEST,'--ignored','--test-threads=1','--nocapture'])]
        p.selections(commands,files)
        for fault in ('missing-build','wrong-filter','no-run','ignored-coverage','bool-exit'):
            bad=copy.deepcopy(commands);f=copy.deepcopy(files)
            if fault=='missing-build':bad.pop(0)
            elif fault=='wrong-filter':bad[1]['arguments'].append('foreign')
            elif fault=='no-run':bad[1]['arguments'].append('--no-run')
            elif fault=='ignored-coverage':f['bridge-closing.log']=f['bridge-closing.log'].replace(b'1 passed',b'0 passed')
            else:bad[1]['exitCode']=False
            with self.subTest(fault=fault),self.assertRaises(ValueError):p.selections(bad,f)
if __name__=='__main__':unittest.main()
