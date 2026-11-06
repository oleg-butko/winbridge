"""SQL/OS lease proof only; no actual worker session or mixed-SDK workflow."""
import copy
import hashlib
import importlib.util
from pathlib import Path, PureWindowsPath
import re
import uuid

s=importlib.util.spec_from_file_location('fresh_sql_base',Path(__file__).with_name('update-lifetime-spike-proof.py'))
b=importlib.util.module_from_spec(s);s.loader.exec_module(b)
need,decode,integer=b.need,b.decode,b.integer
MODES=()
PREFIX='journal::migrating_owner::tests::'
OLD='actual_sdk25_reader_refuses_the_migrated_schema_without_changing_it'
MIGRATION=(
    'migration_and_acquisition_keep_one_os_lease_and_exact_retained_history',
    'current_schema_has_no_backup_or_migration_epoch_and_refuses_scope_schema_changes',
    'post_migration_and_owner_uncertainty_retain_the_original_barrier',
    'original_installation_is_rechecked_before_migration_and_before_owner_claim',
    'legacy_owner_claim_still_refuses_an_old_schema_without_epoch_mutation',
    'blank_missing_future_and_live_owner_never_migrate_or_initialize',
    'original_database_handle_denies_windows_replacement_until_owned_close',
)
ADMISSION=(
    'bridge_admission_atomically_binds_root_and_original_session_without_a_handoff_grant',
    'bridge_admission_failures_roll_back_both_root_and_session_and_keep_the_owner',
    'bridge_admission_rejects_wrong_original_bindings_and_expiry_before_root_effects',
)
BASE=['test','-p','winbridge-update','--features','bundled-sqlite','--lib']
TAIL=['--locked','--offline','--','--test-threads=1','--nocapture']
CASES=(
    ('fresh-migration',BASE+[PREFIX]+TAIL,tuple(PREFIX+n for n in MIGRATION)+(PREFIX+OLD,),7,1),
    ('fresh-admission',BASE+['journal::activation_finalization::tests::keeper_tests::bridge_admission_']+TAIL,
     tuple('journal::activation_finalization::tests::keeper_tests::'+n for n in ADMISSION),3,0),
    ('sdk25-refusal',BASE+['--locked','--offline','--','--exact',PREFIX+OLD,'--ignored','--test-threads=1','--nocapture'],(PREFIX+OLD,),1,0),
)

def path(value):
    need(type(value)is str,'Windows path required')
    return PureWindowsPath(value.removeprefix('\\\\?\\'))

def reference(r):
    need(set(r)=={'path','sha256','sourceCommit','sourceManifestSha256'},'Explicit SDK25 image/source pins required')
    p=path(r['path'])
    need(p.is_absolute() and '..' not in p.parts and p.is_relative_to(PureWindowsPath('K:/_proj-26/winbridge/workspaces/snapshot-fixture/workflow-validation'))
         and p.name=='winbridge-update.exe','Retained fixture SDK25 image required')
    for k,n in [('sha256',64),('sourceCommit',40),('sourceManifestSha256',64)]:
        need(type(r[k])is str and re.fullmatch('[0-9a-f]{'+str(n)+'}',r[k]),'Invalid SDK25 '+k)

def clean(raw):return re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]','',raw.decode('utf-8-sig'))

def selections(commands,files):
    need(len(commands)==3,'Exactly three SQL/refusal invocations required')
    for c,(name,args,names,passed,ignored) in zip(commands,CASES):
        need(c['name']==name and c['log']==name+'.log' and c['executable']=='cargo'
             and c['arguments']==args and type(c['exitCode'])is int and c['exitCode']==0,'Wrong fresh SQL test selection')
        log=clean(files[c['log']])
        need(sorted(re.findall(r'^test ([A-Za-z0-9_:]+) \.\.\.',log,re.M))==sorted(names)
             and re.findall(r'^running (\d+) tests?\s*$',log,re.M)==[str(len(names))]
             and len(re.findall(r'^test result:',log,re.M))==1
             and re.search(r'^test result: ok\. '+str(passed)+' passed; 0 failed; '+str(ignored)+' ignored;',log,re.M),
             'Missing/repeated/failed/ignored SQL experiment')
        if ignored:need(re.search(r'^test '+re.escape(PREFIX+OLD)+r' \.\.\. ignored,',log,re.M),'Old-image experiment must remain explicit')

def verify(t,r,base,schema):
    reference(r);integer(schema,26,26)
    need(set(t)=={'schemaVersion','imagePath','imageSha256','queryPid','query','oldStatus','migration','current',
                 'refusalExitCode','refusal','refusalStdoutEmpty','retainedHistoryUnchanged','databaseBytesUnchanged',
                 'imageUnchanged','ownedCloseVerified','ownerReleased','mixedSdkWorkflowProved'},'Unknown SDK25 trace fields')
    integer(t['schemaVersion'],1,1);integer(t['queryPid'],2**32-1,1);integer(t['refusalExitCode'],1,1)
    need(path(t['imagePath'])==path(r['path']) and t['imageSha256']==r['sha256'],'Unpinned SDK25 image')
    need(all(t[k]is True for k in ('refusalStdoutEmpty','retainedHistoryUnchanged','databaseBytesUnchanged','imageUnchanged','ownedCloseVerified','ownerReleased'))
         and t['mixedSdkWorkflowProved']is False,'Side effects/cleanup/claim mismatch')
    q=t['query']
    need(set(q)=={'schemaVersion','kind','queryContract','descriptor','process','buildFlavor','updaterJournalSchema',
                 'keeperLaunchContract','sameSchemaBootstrapContract','futureSchemaBridgeContract'},'Unknown old support fields')
    for k,n in [('schemaVersion',1),('queryContract',1),('updaterJournalSchema',25)]:integer(q[k],n,n)
    need(q['kind']=='winbridge_updater_bootstrap_support' and q['buildFlavor']=='validation'
         and q['futureSchemaBridgeContract']is None,'Old SDK25 validation contracts changed')
    integer(q['keeperLaunchContract'],2,2);integer(q['sameSchemaBootstrapContract'],1,1)
    process=b.process(q['process'])
    need(q['process']['processId']==t['queryPid'] and process,'Actual query PID missing')
    d=q['descriptor'];build=d['build']
    need(set(d)=={'schemaVersion','kind','queryContract','role','targetOs','targetArch','build'}
         and type(d['schemaVersion'])is int and d['schemaVersion']==1
         and type(d['queryContract'])is int and d['queryContract']==1
         and d['kind']=='winbridge_artifact' and d['role']=='updater' and d['targetOs']=='windows' and d['targetArch']=='x86_64','Foreign old descriptor')
    need(set(build)=={'version','buildId','sourceCommit','sourceManifestSha256','sourceDirty'}
         and build['sourceDirty']is False and build['sourceCommit']==r['sourceCommit']
         and build['sourceManifestSha256']==r['sourceManifestSha256']
         and all(type(build[k])is str and 0<len(build[k])<=128 for k in ('version','buildId')),'Dirty/unpinned old build')
    old=t['oldStatus']
    need(set(old)=={'schemaVersion','kind','readOnly','runtimeApplied','info','update'}
         and type(old['schemaVersion'])is int and old['schemaVersion']==2 and old['kind']=='update_journal'
         and old['readOnly']is True and old['runtimeApplied']is None and old['update']is None,'SDK25 must successfully read25 first')
    a,c=old['info'],t['current']
    keys={'schemaVersion','installationId','scopeSha256','ownerEpoch','activeUpdateId','lastSequence'}
    need(set(a)==set(c)==keys,'Unknown journal header fields')
    for v,n in [(a,25),(c,26)]:
        integer(v['schemaVersion'],n,n);integer(v['ownerEpoch']);integer(v['lastSequence'],2,2)
        need(type(v['installationId'])is str and str(uuid.UUID(v['installationId']))==v['installationId'],'Invalid installation UUID')
        need(type(v['scopeSha256'])is str and re.fullmatch('[0-9a-f]{64}',v['scopeSha256']),'Invalid installation scope')
        need(v['activeUpdateId']is None,'An active root appeared')
    need(a['installationId']==c['installationId'] and a['scopeSha256']==c['scopeSha256']
         and c['ownerEpoch']==a['ownerEpoch']+2,'Migration/history/epoch mismatch')
    m=t['migration'];need(set(m)=={'fromSchema','toSchema','previousOwnerEpoch','ownerEpoch','backupPath'},'Unknown migration report fields')
    for k,n in [('fromSchema',25),('toSchema',26),('previousOwnerEpoch',a['ownerEpoch']),('ownerEpoch',c['ownerEpoch'])]:integer(m[k],n,n)
    backup=path(m['backupPath']);work=path(base).parent
    need(backup.is_relative_to(work/'lifetime-temp') and '..' not in backup.parts
         and re.fullmatch(r'updates-v25-[0-9]+-[0-9a-f-]{36}\.sqlite',backup.name),'Backup is outside isolated run')
    refusal=decode(t['refusal'])
    need(set(refusal)=={'schemaVersion','kind','message'} and type(refusal['schemaVersion'])is int and refusal['schemaVersion']==1
         and refusal['kind']=='error' and refusal['message']=='UnsupportedSchema: Unsupported update journal (schema 26); preserve it and use a compatible updater','Old SDK did not refuse future schema')

def audit(files,_source,base,*,updater_schema,sdk25_reference):
    need(set(files)=={'report.json',*(n+'.log' for n,_,_,_,_ in CASES)},'Unexpected SQL proof files')
    commands=decode(files['report.json'])['commands'];selections(commands,files)
    marker='WinBridge SDK25 refusal trace '
    rows=[line.split(marker,1)[1] for line in clean(files['sdk25-refusal.log']).splitlines() if marker in line]
    need(len(rows)==1,'Actual SDK25 refusal trace missing/repeated')
    t=decode(rows[0]);verify(t,sdk25_reference,base,updater_schema)
    changes=[('queryPid',0),('refusalExitCode',True),('imageSha256','0'*64),('imagePath','K:/foreign/winbridge-update.exe'),
             ('query/updaterJournalSchema',26),('query/descriptor/build/sourceDirty',True),('query/descriptor/build/sourceCommit','0'*40),
             ('query/keeperLaunchContract',None),('query/sameSchemaBootstrapContract',None),('query/futureSchemaBridgeContract',1),
             ('query/descriptor/targetOs','linux'),('query/process/processId',1),('oldStatus/readOnly',False),
             ('oldStatus/info/schemaVersion',26),('current/schemaVersion',25),('current/ownerEpoch',0),
             ('migration/ownerEpoch',0),('migration/backupPath','K:/foreign/updates.sqlite'),('refusal','{}'),
             ('refusalStdoutEmpty',False),('databaseBytesUnchanged',False),('retainedHistoryUnchanged',False),
             ('imageUnchanged',False),('ownedCloseVerified',False),('ownerReleased',False),('mixedSdkWorkflowProved',True)]
    for field,value in changes:
        bad=copy.deepcopy(t);node=bad;parts=field.split('/')
        for part in parts[:-1]:node=node[part]
        need(type(node[parts[-1]])!=type(value) or node[parts[-1]]!=value,'No-op SQL mutation')
        node[parts[-1]]=value
        try:verify(bad,sdk25_reference,base,updater_schema)
        except (ValueError,KeyError,TypeError):continue
        raise ValueError('Accepted SQL mutation '+field)
    return dict(passed=True,migrationUnderOneLeaseProved=True,atomicAdmissionSqlProved=True,actualSdk25RefusalProved=True,
                originalWorkerSessionProved=False,mixedSdkWorkflowProved=False,negativeAudits=len(changes),
                oldBuild=t['query']['descriptor']['build'],refusalTraceSha256=hashlib.sha256(rows[0].encode()).hexdigest())
