"""Main32 actual Active-worker bootstrap. Second full updater workflow stays false."""
import copy
import importlib.util
import re
from pathlib import Path
s=importlib.util.spec_from_file_location('bootstrap_keeper_prefix',Path(__file__).with_name('update-activation-keeper-proof.py'))
k=importlib.util.module_from_spec(s);s.loader.exec_module(k)
s=importlib.util.spec_from_file_location('bootstrap_original_session',Path(__file__).with_name('update-original-session-proof.py'))
original_session=importlib.util.module_from_spec(s);s.loader.exec_module(original_session)
need,canonical=k.need,k.canonical
audit_auxiliary=k.audit_auxiliary
verify_worker_migration=k.verify_worker_migration
verify_activity=k.verify_activity
verify_resident_activity=k.verify_resident_activity
service,controller=k.service,k.controller
PROFILE='worker19-updater25'
KIND='activation_bootstrap_main_native_proof'
TEST='actual_active_worker_bootstraps_next_coordinator'

def profile_schemas(profile):
    need(type(profile) is str and profile==PROFILE,'Main32 requires explicit worker19/updater25')
    return 19,25

def verify_main_selection(command,log):
    need(command['arguments']==['test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--test','update_shutdown','--locked','--offline','--','--exact',TEST,'--ignored','--test-threads=1','--nocapture'],'Main32 test selection differs')
    log=re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]','',log)
    need(len(re.findall(r'^test '+re.escape(TEST)+r' \.\.\.',log,re.MULTILINE))==1 and re.search(r'^running 1 test\s*$',log,re.MULTILINE) and len(re.findall(r'^test result:',log,re.MULTILINE))==1 and 'test result: ok. 1 passed; 0 failed; 0 ignored;' in log,'Main32 test execution missing/repeated')

GUARD_TESTS={
    'bootstrap-launch-guards': ('bootstrap::launch::tests::', (
        'extended_window_is_frozen_in_v2_start_status_and_rejects_late_or_legacy_replies',
        'lost_start_reply_consumes_start_but_not_late_readonly_observation',
        'malformed_foreign_and_changed_budget_replies_never_reach_physical_queries',
        'physical_failure_never_publishes_created_and_original_process_cannot_change',
        'confirmation_is_scoped_idempotent_and_cannot_restart_a_terminal_attempt',
        'failure_unknown_and_preparing_are_observations_without_a_process_grant',
        'prepared_metadata_cannot_bypass_consuming_start_guards_or_sample_time_early')),
    'bootstrap-diagnostics-retention': ('bootstrap::diagnostic_tests::', (
        'a_later_failure_keeps_original_completed_phase_timings_bounded',)),
    'startup-existing-owner': ('journal::existing_owner::tests::', (
        'existing_owner_claim_keeps_physical_lock_epoch_and_fencing',
        'existing_owner_refuses_missing_blank_old_and_foreign_without_initialization',
        'existing_owner_refuses_wrong_scope_without_claiming',
        'existing_owner_rechecks_scope_and_schema_inside_claim_transaction',
        'existing_owner_checks_finalization_history_before_changing_epoch',
        'existing_owner_ignored_epoch_write_rolls_back_and_releases_lock',
        'existing_owner_refuses_non_wal_without_converting_it',
        'existing_owner_rechecks_wal_inside_claim_transaction')),
    'startup-coherent-snapshot': ('supervisor::tests::coherent_startup_snapshot_', (
        'keeps_current_file_checks_and_rejects_mixed_scope',)),
}

def verify_guard_tests(commands,files):
    for name,(selected,required) in GUARD_TESTS.items():
        matches=[c for c in commands if c['name']==name];need(len(matches)==1,'Missing/repeated Main32 guard group: '+name)
        command,=matches
        need(command['arguments']==['test','-p','winbridge-update','--features','bundled-sqlite,update-validation','--lib',selected,'--locked','--offline','--','--test-threads=1','--nocapture'],'Wrong Main32 guard selector')
        log=re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]','',files[command['log']].decode('utf-8-sig'))
        summaries=re.findall(r'^test result: ok\. (\d+) passed; 0 failed; 0 ignored;[^\r\n]*\r?$',log,re.M)
        names=re.findall(r'^test ([A-Za-z0-9_:]+) \.\.\.',log,re.M)
        runs=re.findall(r'^running (\d+) tests?\s*$',log,re.M)
        need(len(summaries)==len(runs)==1 and len(re.findall(r'^test result:',log,re.M))==1 and int(summaries[0])==int(runs[0])==len(names)==len(set(names)) and all(n.startswith(selected) for n in names) and all(selected+n in names for n in required),'Incomplete, duplicated, failed or ignored Main32 guard tests')

def verify_boundaries(commands, files, *, finalization_model_count=41, finalization_suite=None,
                      resident_peer_suite=None, resident_model_extra=()):
    # Main32 source25 adds bootstrap ledger tests and the deliberately ignored
    # owned child helper. Frozen Main30/31 keep their previous defaults.
    k.verify_boundaries(commands, files, finalization_model_count=finalization_model_count,
                        finalization_model_ignored=1, finalization_suite=finalization_suite,
                        resident_peer_suite=resident_peer_suite,
                        resident_model_extra=resident_model_extra)
    verify_guard_tests(commands,files)

def verify_creation(case,baseline,requested,b,*,before_key,keeper_alive_key,updater_schema=25):
    service.strict(b);controller.typed(b)
    r=b['report'];binding=case['activationKeeper']['first']['binding']
    need(all(b[x] is True for x in ('outsideOriginalJob','outsideTaskDomain','insideFixtureGuardian','bootstrapCreationProved',keeper_alive_key)),'Bootstrap creation scope differs')
    need(r['schemaVersion']==1 and r['kind']=='active_worker_bootstrap_validation' and r['passed'] is True and r['error'] is None and r['bootstrapCreationProved'] is True and r['updaterWorkflowProved'] is False and r['installedRuntimeApplied'] is False and r['windowsOpened'] is False,'Wrong bootstrap report scope')
    need(r['worker']==binding['worker'] and r['generation']==binding['generation'] and r['context']==binding['context'] and r['request']==b['request'] and r['request']['source']==requested and r['build']['sourceDirty'] is False and r['build']['sourceCommit']==baseline['sourceCommit'] and r['build']['sourceManifestSha256']==baseline['manifestSha256'],'Bootstrap was not performed by the original actual W1/target build')
    need(r['originalRetained'] is False and r['originalPhase'] is None and r['startAttempted'] is True,'Successful original driver did not finish')
    phases=r['phases'];names=['fresh_updater','prepare','admit','start','spawned','release_owner','ready_confirmed','handoff']
    need([p['name'] for p in phases]==names and all(type(p['elapsedMs']) is int and p['elapsedMs']>=0 for p in phases),'Bootstrap phases missing/repeated or timings invalid')
    values={p['name']:p['data'] for p in phases};sup=r['supervisor'];reservation=b['reservation'];intent=reservation['intent'];process=sup['process']
    if 'originalSession' in values['fresh_updater']:
        original_session.verify(values['fresh_updater']['originalSession'],r['worker'],r['generation'],r['context'],r['request'])
    build=intent['updaterBuild']
    need(set(build)=={'version','buildId','sourceCommit','sourceManifestSha256','sourceDirty'}
         and all(type(build[key]) is str and 0<len(build[key])<=128 for key in ('version','buildId'))
         and build['sourceDirty'] is False and build['sourceCommit']==requested['sourceCommit']
         and build['sourceManifestSha256']==requested['manifestSha256'],
         'Fresh updater build differs from the requested clean source')
    need(intent['previous']==binding and intent['update']['request']==r['request'] and intent['update']['phase']=='requested' and intent['update']['revision']==0 and reservation['supervisor']['spec']==sup['spec'],'Bootstrap reservation changed original keeper/new root/spec')
    expected=r['request']['expected'];old=case['activationKeeper'];receipt=case['activationFinalization']['record']['state']['receipt']
    need(expected['installationId']==old['before']['installationId'] and expected['scopeSha256']==old['before']['scopeSha256'] and expected['workerBuildId']==old['infoAfter']['build']['buildId'] and expected['workerConfigSha256']==receipt['compatibility']['workerConfigSha256'] and expected['baselineManifestSha256']==baseline['manifestSha256'],'Next request was not bound to actual loaded installation/config/source')
    need(intent['parentEpoch']==old['newOwner']['ownerEpoch']+1 and intent['preparedAtMs']>=intent['update']['acceptedAtMs']>=old['role']['updatedAtMs'] and sup['spec']['updateId']==intent['update']['updateId'] and sup['spec']['launchId']==intent['launchId'] and sup['spec']['excludedDomain']==intent['excludedDomain']['jobName'],'Next root/domain/timeline differs from the historical first prefix')
    need(sup['phase']=='active' and sup['revision']==3 and sup['spec']['parent']==binding['worker'] and process['processId'] not in (binding['worker']['processId'],binding['coordinator']['processId']) and process['hostId']==binding['worker']['hostId'] and process['sessionId']==binding['worker']['sessionId'],'Next coordinator process/role differs')
    need(b['image']['sha256']==intent['image']['sha256']==sup['spec']['imageSha256'] and b['image']['bytes']==intent['image']['bytes'] and intent['image']['fileIdentity']==sup['spec']['imageIdentity'],'Fresh helper image identity differs')
    start=values['start'];spawned=values['spawned'];ready=values['ready_confirmed']
    expiry=intent['preparedAtMs']+10000
    if 'startupDeadlineAtMs' in sup['spec']:
        expiry=sup['spec']['startupDeadlineAtMs']
        need(type(expiry) is int and expiry==intent['preparedAtMs']+20000
             and sup['spec']['acceptedAtMs']==intent['preparedAtMs'], 'Explicit fresh startup budget changed')
    need(start['phase']=='created' and start['process']==process and start['launchId']==sup['spec']['launchId'] and start['expiresAtMs']==expiry,'Keeper creation not bound to original ticket/budget')
    need(spawned['phase']=='spawned' and spawned['revision']==1 and spawned['process']==process and spawned['spec']==sup['spec'] and ready['phase']=='ready' and ready['revision']==2 and ready['spec']==sup['spec'] and ready['process']==process and ready['updatedAtMs']<start['expiresAtMs'],'Spawned/Ready did not preserve original physical process/startup budget')
    need(values['admit']=={'knownOriginalCommit':True} and values['release_owner']=={'writerClosed':True,'ownerReleased':True} and values['handoff']==sup and ready['ownerEpoch']==sup['ownerEpoch']==intent['parentEpoch']+1 and ready['ownerId']==sup['ownerId']!=intent['parentOwnerId'],'Known commit/writer close/owner handoff differs')
    before=b[before_key]
    need(before[0]['schemaVersion']==updater_schema and before[0]['ownerEpoch']==sup['ownerEpoch'] and before[1]==intent['update'],'Bootstrap changed the Requested root before effects')
    return sup,intent

def verify_bootstrap(case,target):
    b=case['activationBootstrap']
    need(b['actualChildExited'] is True and b['secondUpdaterWorkflowProved'] is False,'Bootstrap cleanup/scope differs')
    sup,intent=verify_creation(case,target,target,b,before_key='beforeStop',keeper_alive_key='originalKeeperAlive')
    process=sup['process']
    stopped=b['stopped'];before=b['beforeStop'];after=b['after']
    need(before[0]['schemaVersion']==25 and before[0]['ownerEpoch']==sup['ownerEpoch'] and before[1]==intent['update'],'Bootstrap changed the Requested root before explicit Stop')
    expected=copy.deepcopy(intent['update']);expected.update(phase='failed_before_cutover',revision=1,updatedAtMs=after[1]['updatedAtMs'],reason=stopped['reason'])
    need(type(after[1]['revision']) is int and type(expected['updatedAtMs']) is int and expected['updatedAtMs']>=before[1]['updatedAtMs'] and type(stopped['reason']) is str and bool(stopped['reason']),'Stop timestamp/reason differs')
    need(stopped['phase']=='stopped' and stopped['revision']==sup['revision']+1 and stopped['spec']==sup['spec'] and stopped['process']==process and after[0]['schemaVersion']==25 and after[0]['ownerEpoch']==sup['ownerEpoch'] and after[1]==expected,'Owned B stop or pre-cutover failure root differs')

def verify(proof,source,target,reservation):
    command=k.verify(proof,source,target,reservation,updater_schema=25,kind=KIND)
    verify_bootstrap(proof['cases'][0],target)
    return command

def audit(proof,source,target,reservation,*,profile=PROFILE):
    profile_schemas(profile);command=verify(proof,source,target,reservation)
    changes=[('secondUpdaterWorkflowProved',True),('actualChildExited',False),('outsideOriginalJob',False),('outsideTaskDomain',False),('insideFixtureGuardian',False),('originalKeeperAlive',False),('report/originalRetained',True),('report/startAttempted',False),('report/bootstrapCreationProved',False),('report/updaterWorkflowProved',True),('report/generation','other'),('report/worker/birth','1'),('report/request/idempotencyKey','changed'),('report/phases/0/elapsedMs',True),('report/phases/3/data/expiresAtMs',0),('report/phases/5/data/writerClosed',False),('report/phases/5/data/ownerReleased',False),('report/phases/6/data/ownerEpoch',0),('report/supervisor/process/processId',0),('reservation/intent/previous/selectionSha256','0'*64),('image/sha256','0'*64),('stopped/phase','active'),('beforeStop/1/phase','committed'),('beforeStop/1/revision',1),('after/1/phase','requested'),('after/1/revision',0),('after/1/revision',True),('after/1/updateId','other'),('after/1/request/idempotencyKey','other'),('after/1/acceptedAtMs',0),('after/1/reason','other'),('after/1/updatedAtMs',True)]
    for path,value in changes:
        bad=copy.deepcopy(proof);node=bad['cases'][0]['activationBootstrap'];parts=path.split('/')
        for part in parts[:-1]:node=node[int(part)] if isinstance(node,list) else node[part]
        part=int(parts[-1]) if isinstance(node,list) else parts[-1]
        need(canonical(node[part])!=canonical(value),'No-op bootstrap mutation '+path);node[part]=value
        try:verify(bad,source,target,reservation)
        except (ValueError,KeyError,TypeError,AssertionError):pass
        else:raise ValueError('Bootstrap reader accepted mutation '+path)
    return {'commandId':command,'negativeAudits':len(changes),'bootstrapCreationProved':True,'secondUpdaterWorkflowProved':False}
