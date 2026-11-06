"""Synthetic reader regressions; never Windows execution evidence."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest

s=importlib.util.spec_from_file_location('creation_reader',Path(__file__).with_name('update-keeper-creation-proof.py'))
p=importlib.util.module_from_spec(s);s.loader.exec_module(p)

def fixture():
    source=dict(sourceCommit='a'*40,manifestSha256='b'*64)
    identities={k:dict(processId=i,birth=str(i*100),hostId='c'*64,sessionId=1)
                for k,i in zip(('keeper','worker','created','rogue'),range(10,14))}
    e=dict(worker=dict(process=identities['worker']),keeper=dict(worker=identities['worker'],coordinator=identities['keeper']),
           preparedAtMs=100000,startupDeadlineAtMs=120000,sessionId='session',launchId='launch',tokenSha256='d'*64,
           image=dict(sha256='e'*64),updaterConfig=dict(sha256='f'*64),excludedJob='fixture-domain',predecessor=None)
    q=dict(action='attest',sessionId=e['sessionId'],launchId=e['launchId'],envelopeSha256='9'*64,tokenSha256=e['tokenSha256'])
    expected=dict(identities,bootstrap=e,command=q,ticketSha256='8'*64)
    evidence=dict(sessionId=e['sessionId'],launchId=e['launchId'],ticketSha256=expected['ticketSha256'],envelopeSha256=q['envelopeSha256'],
                  process=identities['created'],expiresAtMs=e['startupDeadlineAtMs'],image=e['image'],config=e['updaterConfig'],
                  excludedJob=e['excludedJob'],predecessor=None)
    rows=[dict(peerPid=identities['worker']['processId'],command=dict(action='probe'),result=dict(kind='available'))]
    rows += [dict(peerPid=identities[k]['processId'],command=q,
                  result=dict(kind='attested',evidence=evidence) if k=='created' else dict(kind='rejected',message='fixture refusal'))
             for k in ('keeper','worker','created','rogue')]
    proof=dict(schemaVersion=1,kind='keeper_creation_native_unit_proof',platform='windows',passed=True,
               build=dict(version='0.2.0',buildId='synthetic',sourceCommit=source['sourceCommit'],sourceManifestSha256=source['manifestSha256'],sourceDirty=False),
               syntheticRoleHistory=True,actualBridgeStartProved=False,mixedSdkWorkflowProved=False,**identities,
               client=dict(evidence=evidence,actualProcess=identities['created'],originObjectCurrent=True,updaterJournalRead=False),replies=rows,
               workerExitCode=0,createdExited=True,rogueExited=True,originalJobEmpty=True,domainJobEmpty=True,noUpdaterSql=True,
               windowsOpened=False,networkStarted=False,runtimeApplied=False,installedRuntimeApplied=False)
    log=f'running 1 test\ntest {p.TEST} ... WINBRIDGE_CREATION_SERVER='+json.dumps(expected)+'\nok\ntest result: ok. 1 passed; 0 failed; 0 ignored;\n'
    return copy.deepcopy(proof),source,copy.deepcopy(expected),log

class Reader(unittest.TestCase):
    def test_scope_and_all_negative_mutations(self):
        proof,source,_,log=fixture()
        result=p.audit({'report.json':b'{}','keeper-creation.log':log.encode(),'keeper-creation-proof.json':json.dumps(proof).encode()},source,None)
        self.assertEqual(result['negativeAudits'],30)
        self.assertTrue(result['originalCreationObservationProved'])
        self.assertFalse(result['productionBridgeStartProved'])
        self.assertFalse(result['freshSdk26AdmissionProved'])
    def test_each_peer_and_exact_attestation_is_required(self):
        proof,source,expected,_=fixture()
        for index,row in enumerate(proof['replies']):
            bad=copy.deepcopy(proof);bad['replies'][index]['peerPid']+=100
            with self.assertRaises(ValueError):p.verify(bad,source,expected)
            bad=copy.deepcopy(proof);bad['replies'][index]['result']=dict(kind='available')
            if row['command']['action']=='attest':
                with self.assertRaises(ValueError):p.verify(bad,source,expected)
    def test_exact_test_and_trace_cannot_be_replaced_or_duplicated(self):
        _,_,_,log=fixture()
        args=['test','-p','winbridge-update','--features','bundled-sqlite','--lib','--locked','--offline','--','--exact',p.TEST,'--ignored','--test-threads=1','--nocapture']
        command=dict(name='keeper-creation',log='keeper-creation.log',executable='cargo',exitCode=0,arguments=args)
        p.selection(command,log);p.trace(log)
        for bad in (log+log,log.replace('1 passed','0 passed'),log.replace(p.TEST,'another')):
            with self.assertRaises(ValueError):p.selection(command,bad)
        with self.assertRaises(ValueError):p.selection(dict(command,exitCode=False),log)
        with self.assertRaises(ValueError):p.selection(dict(command,arguments=[v for v in args if v!='--ignored']),log)
        with self.assertRaises(ValueError):p.trace(log+log)
    def test_original_deadline_cannot_be_extended(self):
        proof,source,expected,_=fixture()
        expected['bootstrap']['startupDeadlineAtMs']+=1
        proof['client']['evidence']['expiresAtMs']+=1
        for row in proof['replies']:
            if row['result']['kind']=='attested':row['result']['evidence']['expiresAtMs']=proof['client']['evidence']['expiresAtMs']
        with self.assertRaises(ValueError):p.verify(proof,source,expected)

if __name__=='__main__':unittest.main()
