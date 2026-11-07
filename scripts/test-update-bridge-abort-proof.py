"""Synthetic reader fixtures, never native abort or cleanup execution evidence."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest
def load(name,file):
    s=importlib.util.spec_from_file_location(name,Path(__file__).with_name(file));m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
p=load('abort_reader','update-bridge-abort-proof.py');old=load('abort_entry_fixture','test-update-bridge-entry-proof.py')
def fixture():
    proof,source,expected,log=old.fixture();e=expected['bootstrap']
    proof['kind']=p.KIND;event=proof['client']['entryState'];event['phase']='abort_pending'
    event['state']['abort']=dict(pending=True,resourcesRetained=True,cleanupConfirmed=False)
    b=dict(requestId='00000000-0000-4000-8000-000000000002',sessionId=e['sessionId'],launchId=e['launchId'],envelopeSha256=expected['command']['envelopeSha256'])
    response=dict(bridgeAbortVersion=1,requestId=b['requestId'],result=dict(kind='pending',binding=b))
    proof['abortIntent']=dict(binding=b,requestWrites=1,firstAckObserved=False,pending=copy.deepcopy(response),repeated=copy.deepcopy(response),
        foreignPeer=dict(process=proof['rogue'],rejected=True),
        negatives=[dict(case=k,rejected=True,originalAuthorizationStillPending=True)for k in ('observe_before_request','foreign_token','foreign_input')],
        changedCorrelationRejected=True,originalAuthorizationInterrupted=True,cleanupConfirmed=False,leaseReleaseConfirmed=False,closingOwnerFenceProved=False)
    return proof,source,expected,log.replace(old.p.TEST,p.TEST)
class AbortReader(unittest.TestCase):
    def test_scope_and_every_mutation(self):
        proof,source,_,log=fixture();r=p.audit({'bridge-abort.log':log.encode(),'bridge-abort-proof.json':json.dumps(proof).encode()},source,None)
        self.assertTrue(r['originalPeerAbortIntentProved']);self.assertGreaterEqual(r['negativeAudits'],40)
        for key in ('actualCliBinaryLaunchProved','originalWorkerActiveAuthorizationProved','productionBridgeStartProved','applicationAbortProved','leaseReleaseProved','closingOwnerFenceProved','mixedSdkWorkflowProved'):self.assertFalse(r[key])
    def test_missing_or_cold_receipt_cannot_replace_original_latch(self):
        proof,source,expected,_=fixture()
        for key in ('pending','repeated','foreignPeer','negatives'):
            bad=copy.deepcopy(proof);del bad['abortIntent'][key]
            with self.assertRaises(ValueError):p.verify(bad,source,expected)
        bad=copy.deepcopy(proof);bad['client']['entryState']['state']['abort']['cleanupConfirmed']=True
        with self.assertRaises(ValueError):p.verify(bad,source,expected)
    def test_exact_native_selection_and_independent_marker(self):
        proof,source,expected,log=fixture();args=['test','-p','winbridge-update','--features','bundled-sqlite','--lib','--locked','--offline','--','--exact',p.TEST,'--ignored','--test-threads=1','--nocapture']
        c=dict(name='bridge-abort',log='bridge-abort.log',executable='cargo',arguments=args,exitCode=0);p.selection(c,log)
        for bad in (log+log,log.replace(p.TEST,'foreign'),log.replace('1 passed','0 passed')):
            with self.assertRaises(ValueError):p.selection(c,bad)
        expected=copy.deepcopy(expected);expected['created']['processId']+=1
        with self.assertRaises(ValueError):p.verify(proof,source,expected)
if __name__=='__main__':unittest.main()
