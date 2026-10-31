"""SQLite timing with synthetic roles; never live admission or process evidence."""
import copy,importlib.util,re
from pathlib import Path
s=importlib.util.spec_from_file_location('sql_timing_base',Path(__file__).with_name('update-lifetime-spike-proof.py'))
b=importlib.util.module_from_spec(s);s.loader.exec_module(b)
need,decode,integer=b.need,b.decode,b.integer
MODES=()
TEST='journal::activation_finalization::tests::keeper_tests::known_bootstrap_fact_requires_original_owner_root_and_unstarted_supervisor'
PHASES=('transaction_opened','reservation_validated','commit_completed','known_commit_verified','trace_end')
SCOPE='SQLite reservation/known-commit timing with synthetic role history; no live admission or coordinator'
def text(raw):return re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]','',raw.decode('utf-8-sig'))
def selections(commands,files):
    need(len(commands)==1,'Exactly one SQL timing command required')
    c=commands[0]
    args=['test','-p','winbridge-update','--features','bundled-sqlite','--lib','--locked','--offline','--','--exact',TEST,'--test-threads=1','--nocapture']
    need(c['name']=='bootstrap-sql' and c['log']=='bootstrap-sql.log' and c['executable']=='cargo' and type(c['exitCode']) is int and c['exitCode']==0 and c['arguments']==args,'Wrong SQL command/test selection')
    log=text(files['bootstrap-sql.log'])
    need(len(re.findall(r'^test '+re.escape(TEST)+r' \.\.\.',log,re.M))==1 and len(re.findall(r'^running 1 test\s*$',log,re.M))==1 and len(re.findall(r'^test result:',log,re.M))==1 and 'test result: ok. 1 passed; 0 failed; 0 ignored;' in log,'SQL test missing, skipped or repeated')
def observations(raw,source):
    identities=[];events=[]
    for line in text(raw).splitlines():
        for marker,target in (('WinBridge bootstrap SQL build ',identities),('WinBridge activation timing ',events)):
            if marker in line:target.append(decode(line.split(marker,1)[1].encode()))
    need(len(identities)==1,'Compiled SQL test identity missing or repeated')
    identity=identities[0]
    need(set(identity)=={'buildId','version','sourceCommit','sourceManifestSha256','sourceDirty'} and identity['sourceDirty'] is False and identity['sourceCommit']==source['sourceCommit'] and identity['sourceManifestSha256']==source['manifestSha256'],'SQL test compiled from another/dirty source')
    need(all(type(identity[k]) is str and 0<len(identity[k])<=128 for k in ('version','buildId')),'Invalid compiled SQL build')
    return identity,events
def measurements(events):
    need(len(events)==3*len(PHASES),'Three complete SQL reservations must be measured')
    keys={'checkpoint','elapsedMs','event','fileIndex','operation','phase','previousPhase','processArtifactHashBytesDelta','processArtifactHashCallsDelta','processArtifactHashMsDelta','processId','remainingMs','schemaVersion','stepMs'}
    rows=[];pid=None
    for start in range(0,len(events),len(PHASES)):
        group=events[start:start+len(PHASES)];previous='begin';elapsed=0
        for event,phase in zip(group,PHASES):
            need(set(event)==keys and event['schemaVersion']==1 and type(event['schemaVersion']) is int and event['event']=='checkpoint' and event['operation']=='bootstrap_reservation_sql' and event['phase']==phase and event['previousPhase']==previous,'SQL timing sequence/scope differs')
            integer(event['processId'],2**32-1,1)
            if pid is None:pid=event['processId']
            need(event['processId']==pid and all(event[k] is None for k in ('checkpoint','fileIndex','remainingMs')),'SQL timing changed process or invented a grant/deadline')
            for k in ('elapsedMs','stepMs','processArtifactHashBytesDelta','processArtifactHashCallsDelta','processArtifactHashMsDelta'):integer(event[k])
            need(event['elapsedMs']>=elapsed and event['stepMs']<=event['elapsedMs'] and all(event[k]==0 for k in ('processArtifactHashBytesDelta','processArtifactHashCallsDelta','processArtifactHashMsDelta')),'Invalid SQL timing/counters; fixture has no physical hash callbacks')
            previous=phase;elapsed=event['elapsedMs']
        rows.append(dict(totalMs=elapsed,stepsMs={e['phase']:e['stepMs'] for e in group}))
    return rows
def audit(files,source,_base):
    need(set(files)=={'report.json','bootstrap-sql.log'},'Unknown/missing SQL timing files')
    selections(decode(files['report.json'])['commands'],files)
    build,events=observations(files['bootstrap-sql.log'],source);rows=measurements(events)
    changes=[(0,'elapsedMs',True),(1,'stepMs',-1),(2,'phase','known_commit_verified'),(3,'processId',0),(4,'operation','full_workflow')]
    bad_events=[]
    for index,key,value in changes:
        bad=copy.deepcopy(events);bad[index][key]=value;bad_events.append(bad)
    bad_events += [events[:-1],events+events]
    for bad in bad_events:
        try:measurements(bad)
        except (ValueError,KeyError,TypeError):continue
        raise ValueError('SQL reader accepted malformed timing observations')
    return dict(passed=True,scope=SCOPE,negativeAudits=len(bad_events),compiledBuild=build,reservationTimings=rows,syntheticRoleHistory=True,bootstrapCreationProved=False,liveAdmissionProved=False,updaterWorkflowProved=False)
