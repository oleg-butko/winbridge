"""Synthetic reader tests, never Windows timing evidence."""
import copy,importlib.util,json,unittest
from pathlib import Path
s=importlib.util.spec_from_file_location('sql_timing',Path(__file__).with_name('update-bootstrap-sql-proof.py'))
p=importlib.util.module_from_spec(s);s.loader.exec_module(p)
def fixture():
    source=dict(sourceCommit='a'*40,manifestSha256='b'*64)
    build=dict(version='0.2.0',buildId='fixture',sourceCommit=source['sourceCommit'],sourceManifestSha256=source['manifestSha256'],sourceDirty=False)
    events=[]
    for _ in range(3):
        previous='begin'
        for index,phase in enumerate(p.PHASES):
            events.append(dict(schemaVersion=1,event='checkpoint',operation='bootstrap_reservation_sql',phase=phase,previousPhase=previous,elapsedMs=index,stepMs=int(index>0),processId=42,remainingMs=None,fileIndex=None,checkpoint=None,processArtifactHashCallsDelta=0,processArtifactHashBytesDelta=0,processArtifactHashMsDelta=0))
            previous=phase
    args=['test','-p','winbridge-update','--features','bundled-sqlite','--lib','--locked','--offline','--','--exact',p.TEST,'--test-threads=1','--nocapture']
    command=dict(executable='cargo',name='bootstrap-sql',log='bootstrap-sql.log',exitCode=0,arguments=args)
    log='running 1 test\nWinBridge bootstrap SQL build '+json.dumps(build)+'\n'+''.join('WinBridge activation timing '+json.dumps(e)+'\n' for e in events)+f'test {p.TEST} ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored;\n'
    return dict({'report.json':json.dumps(dict(commands=[command])).encode(),'bootstrap-sql.log':log.encode()}),source
class Reader(unittest.TestCase):
    def test_exact_three_transactions_and_seven_negative_audits(self):
        files,source=fixture();r=p.audit(files,source,None)
        self.assertEqual(len(r['reservationTimings']),3);self.assertEqual(r['negativeAudits'],7)
        self.assertFalse(r['liveAdmissionProved']);self.assertFalse(r['updaterWorkflowProved'])
    def test_foreign_build_or_repeated_or_skipped_test_is_refused(self):
        files,source=fixture();log=files['bootstrap-sql.log']
        for raw in (log.replace(b'"sourceDirty": false',b'"sourceDirty": true'),log+log,log.replace(b'1 passed',b'0 passed')):
            bad=dict(files);bad['bootstrap-sql.log']=raw
            with self.assertRaises(ValueError):p.audit(bad,source,None)
        with self.assertRaises(ValueError):p.audit(files,dict(source,sourceCommit='0'*40),None)
    def test_bool_exit_and_fabricated_deadline_or_hash_are_refused(self):
        files,source=fixture();report=json.loads(files['report.json']);report['commands'][0]['exitCode']=False
        with self.assertRaises(ValueError):p.selections(report['commands'],files)
        _,events=p.observations(files['bootstrap-sql.log'],source)
        for key,value in [('remainingMs',3000),('elapsedMs',False),('processArtifactHashCallsDelta',1),('processId',99)]:
            bad=copy.deepcopy(events);bad[1][key]=value
            with self.assertRaises(ValueError):p.measurements(bad)
if __name__=='__main__':unittest.main()
