"""Synthetic verifier fixtures, not evidence of Windows execution."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest

def load(name,file):
 s=importlib.util.spec_from_file_location(name,Path(__file__).with_name(file));m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
p=load('auth_reader','update-worker-authorization-proof.py');old=load('origin_fixture','test-update-keeper-creation-proof.py')
def fixture():
 proof,source,expected,log=old.fixture();e=expected['bootstrap']
 e.update(keeperOwnerId='00000000-0000-4000-8000-000000000001',keeperOwnerEpoch=3,originalJournalSchema=25)
 nonce='00000000-0000-4000-8000-000000000002'
 proof.update(kind=p.KIND,syntheticAuthorizationServer=True,actualOriginalWorkerSessionAuthorized=False,
  authorizationClient=dict(diagnostics=dict(requestId=nonce,attempted=True,confirmedCurrent=True,sessionId=e['sessionId'],reason=None,updaterJournalRead=False),
    evidence=dict(worker=e['worker'],creation=proof['client']['evidence'],keeperOwnerId=e['keeperOwnerId'],keeperOwnerEpoch=3,originalJournalSchema=25),
    lostAckRefused=True,changedOwnerReplyRefused=True,sameOriginalObservation=True,noUpdaterSql=True),
  authorizationServer=dict(observations=[dict(step=n,requestId=nonce,peerPid=proof['created']['processId']) for n in range(6)],sameNonce=True,syntheticAuthorizationServer=True))
 auth=dict(proof['authorizationClient']['diagnostics'],confirmedCurrent=False,reason='Unconfirmed original reply')
 state=dict(sessionId=e['sessionId'],originalAuthorization=auth,sqlAttempted=False,migration=None,openLeaseRetained=False,
            ownerRetained=False,newCommitObserved=False,existingObserved=False,reason='Authorization unconfirmed',readySent=False,handoffSent=False,readyBindAttempted=True,readyEndpointBound=True,handoff=None,action=None)
 proof['authorizationClient']['admissionPreflight']=dict(lostReply=copy.deepcopy(state),changedReply=copy.deepcopy(state),
   newCommitUnavailable=True,ownerLockAbsent=True,sameOriginalObject=True,noReadyFromCachedAuthorization=True,noHandoffFromCachedAuthorization=True,noControlFromCachedAuthorization=True,noDispatchFromCachedAuthorization=True)
 log=f'running 1 test\ntest {p.TEST} ... WINBRIDGE_CREATION_SERVER='+json.dumps(expected)+'\nok\ntest result: ok. 1 passed; 0 failed; 0 ignored;\n'
 return proof,source,expected,log
class Reader(unittest.TestCase):
 def test_exact_scope_and_66_negative_evidence_mutations(self):
  proof,source,_,log=fixture();r=p.audit({'report.json':b'{}','worker-authorization.log':log.encode(),'worker-authorization-proof.json':json.dumps(proof).encode()},source,None)
  self.assertEqual(r['negativeAudits'],66);self.assertTrue(r['opaqueAuthorizationClientProved']);self.assertFalse(r['originalWorkerActiveAuthorizationProved'])
 def test_new_nonce_cannot_be_hidden_by_correlated_client_fields(self):
  proof,source,expected,_=fixture();proof['authorizationClient']['diagnostics']['requestId']='00000000-0000-4000-8000-000000000003'
  with self.assertRaises(ValueError):p.verify(proof,source,expected)
 def test_fake_extra_authority_and_boolean_step_are_refused(self):
  proof,source,expected,_=fixture()
  for mutation in ('extra','bool','current-server'):
   bad=copy.deepcopy(proof)
   if mutation=='extra':bad['authorizationClient']['handoff']=True
   elif mutation=='bool':bad['authorizationServer']['observations'][0]['step']=False
   else:bad['actualOriginalWorkerSessionAuthorized']=True
   with self.assertRaises(ValueError):p.verify(bad,source,expected)
 def test_exact_ignored_fixture_selection(self):
  _,_,_,log=fixture();args=['test','-p','winbridge-update','--features','bundled-sqlite','--lib','--locked','--offline','--','--exact',p.TEST,'--ignored','--test-threads=1','--nocapture']
  c=dict(name='worker-authorization',log='worker-authorization.log',executable='cargo',exitCode=0,arguments=args);p.selection(c,log)
  for bad in (log+log,log.replace(p.TEST,'foreign'),log.replace('1 passed','0 passed')):
   with self.assertRaises(ValueError):p.selection(c,bad)
  with self.assertRaises(ValueError):p.selection(dict(c,exitCode=False),log)
if __name__=='__main__':unittest.main()
