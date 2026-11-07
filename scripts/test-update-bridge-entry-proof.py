"""Synthetic reader data only; not native entry execution evidence."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest

def load(name,file):
 s=importlib.util.spec_from_file_location(name,Path(__file__).with_name(file));m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
p=load('entry_reader','update-bridge-entry-proof.py');old=load('entry_origin_fixture','test-update-keeper-creation-proof.py')
def fixture():
 proof,source,expected,_=old.fixture();e=expected['bootstrap'];nonce='00000000-0000-4000-8000-000000000001'
 auth=dict(requestId=nonce,attempted=True,confirmedCurrent=False,sessionId=e['sessionId'],reason='Original reply unconfirmed',updaterJournalRead=False)
 state=dict(sessionId=e['sessionId'],originalAuthorization=auth,sqlAttempted=False,migration=None,openLeaseRetained=False,ownerRetained=False,newCommitObserved=False,existingObserved=False,
            reason='Original authorization refresh unconfirmed; no SQL',readySent=False,handoffSent=False,handoff=None,action=None,readyBindAttempted=True,readyEndpointBound=True)
 event=dict(schemaVersion=1,kind='winbridge_bridge_owner',phase='admission_unconfirmed',message='Original reply unconfirmed',state=state,ownerThreadName='winbridge-bridge-owner',
            baselineDispatchAttempted=False,originalResourcesRetained=True,runtimeApplied=False,publicInstallEnabled=False)
 proof.update(kind=p.KIND,syntheticAuthorizationServer=True,actualOriginalWorkerSessionAuthorized=False,applicationAbortProved=False,actualCliBinaryLaunched=False,
              authorizationServer=dict(observations=[dict(step=0,peerPid=proof['created']['processId'],requestId=nonce)],sameNonce=True,syntheticAuthorizationServer=True,noRepeatObserved=True),
              client=dict(actualProcess=proof['created'],entryState=event,liveBeforeFixtureTermination=True,inputPinsDenyWriteDelete=True,termination='owned_fixture_drop_only_not_application_abort'))
 log='running 1 test\ntest '+p.TEST+' ... WINBRIDGE_CREATION_SERVER='+json.dumps(expected)+'\nok\ntest result: ok. 1 passed; 0 failed; 0 ignored;\n'
 return proof,source,expected,log
class EntryReader(unittest.TestCase):
 def test_exact_scope_and_all_evidence_mutations(self):
  proof,source,_,log=fixture();r=p.audit({'bridge-entry.log':log.encode(),'bridge-entry-proof.json':json.dumps(proof).encode()},source,None)
  self.assertTrue(r['ownerEntryRetentionProved']);self.assertGreaterEqual(r['negativeAudits'],50)
  for key in ('actualCliBinaryLaunchProved','originalWorkerActiveAuthorizationProved','productionBridgeStartProved','applicationAbortProved','mixedSdkWorkflowProved'):self.assertFalse(r[key])
 def test_no_cold_state_or_successful_authorization_can_replace_original_unknown_outcome(self):
  proof,source,expected,_=fixture()
  for field,value in [('ownerRetained',True),('sqlAttempted',True),('handoff',{}),('newCommitObserved',True)]:
   bad=copy.deepcopy(proof);bad['client']['entryState']['state'][field]=value
   with self.assertRaises(ValueError):p.verify(bad,source,expected)
 def test_native_command_and_single_ignored_test_are_required(self):
  _,_,_,log=fixture();args=['test','-p','winbridge-update','--features','bundled-sqlite','--lib','--locked','--offline','--','--exact',p.TEST,'--ignored','--test-threads=1','--nocapture']
  command=dict(name='bridge-entry',log='bridge-entry.log',executable='cargo',arguments=args,exitCode=0);p.selection(command,log)
  for changed in (log+log,log.replace(p.TEST,'foreign'),log.replace('1 passed','0 passed')):
   with self.assertRaises(ValueError):p.selection(command,changed)
  with self.assertRaises(ValueError):p.selection(dict(command,exitCode=False),log)
 def test_marker_and_proof_are_independently_bound(self):
  proof,source,expected,_=fixture();changed=copy.deepcopy(expected);changed['created']['processId']+=1
  with self.assertRaises(ValueError):p.verify(proof,source,changed)
if __name__=='__main__':unittest.main()
