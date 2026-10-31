"""Main32 actual Active-worker bootstrap. Second full updater workflow stays false."""
import copy
import importlib.util
import re
from pathlib import Path
s=importlib.util.spec_from_file_location('bootstrap_keeper_prefix',Path(__file__).with_name('update-activation-keeper-proof.py'))
k=importlib.util.module_from_spec(s);s.loader.exec_module(k)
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

def verify_boundaries(commands,files):
    k.verify_boundaries(commands,files)

def verify_bootstrap(case,target):
    b=case['activationBootstrap'];r=b['report'];binding=case['activationKeeper']['first']['binding']
    need(all(b[x] is True for x in ('actualChildExited','outsideOriginalJob','outsideTaskDomain','insideFixtureGuardian','originalKeeperAlive','bootstrapCreationProved')) and b['secondUpdaterWorkflowProved'] is False,'Bootstrap cleanup/scope differs')
    need(r['schemaVersion']==1 and r['kind']=='active_worker_bootstrap_validation' and r['passed'] is True and r['error'] is None and r['bootstrapCreationProved'] is True and r['updaterWorkflowProved'] is False and r['installedRuntimeApplied'] is False and r['windowsOpened'] is False,'Wrong bootstrap report scope')
    need(r['worker']==binding['worker'] and r['generation']==binding['generation'] and r['context']==binding['context'] and r['request']==b['request'] and r['request']['source']==target and r['build']['sourceDirty'] is False and r['build']['sourceCommit']==target['sourceCommit'] and r['build']['sourceManifestSha256']==target['manifestSha256'],'Bootstrap was not performed by the original actual W1/target build')
    need(r['originalRetained'] is False and r['originalPhase'] is None and r['startAttempted'] is True,'Successful original driver did not finish')
    phases=r['phases'];names=['fresh_updater','prepare','admit','start','spawned','release_owner','ready_confirmed','handoff']
    need([p['name'] for p in phases]==names and all(type(p['elapsedMs']) is int and p['elapsedMs']>=0 for p in phases),'Bootstrap phases missing/repeated or timings invalid')
    values={p['name']:p['data'] for p in phases};sup=r['supervisor'];reservation=b['reservation'];intent=reservation['intent'];process=sup['process']
    need(intent['previous']==binding and intent['update']['request']==r['request'] and intent['update']['phase']=='requested' and intent['update']['revision']==0 and reservation['supervisor']['spec']==sup['spec'],'Bootstrap reservation changed original keeper/new root/spec')
    expected=r['request']['expected'];old=case['activationKeeper'];receipt=case['activationFinalization']['record']['state']['receipt']
    need(expected['installationId']==old['before']['installationId'] and expected['scopeSha256']==old['before']['scopeSha256'] and expected['workerBuildId']==old['infoAfter']['build']['buildId'] and expected['workerConfigSha256']==receipt['compatibility']['workerConfigSha256'] and expected['baselineManifestSha256']==target['manifestSha256'],'Next request was not bound to actual loaded installation/config/source')
    need(intent['parentEpoch']==old['newOwner']['ownerEpoch']+1 and intent['preparedAtMs']>=intent['update']['acceptedAtMs']>=old['role']['updatedAtMs'] and sup['spec']['updateId']==intent['update']['updateId'] and sup['spec']['launchId']==intent['launchId'] and sup['spec']['excludedDomain']==intent['excludedDomain']['jobName'],'Next root/domain/timeline differs from the historical first prefix')
    need(sup['phase']=='active' and sup['revision']==3 and sup['spec']['parent']==binding['worker'] and process['processId'] not in (binding['worker']['processId'],binding['coordinator']['processId']) and process['hostId']==binding['worker']['hostId'] and process['sessionId']==binding['worker']['sessionId'],'Next coordinator process/role differs')
    need(b['image']['sha256']==intent['image']['sha256']==sup['spec']['imageSha256'] and b['image']['bytes']==intent['image']['bytes'] and intent['image']['fileIdentity']==sup['spec']['imageIdentity'],'Fresh helper image identity differs')
    start=values['start'];spawned=values['spawned'];ready=values['ready_confirmed']
    need(start['phase']=='created' and start['process']==process and start['launchId']==sup['spec']['launchId'] and start['expiresAtMs']==intent['preparedAtMs']+10000,'Keeper creation not bound to original ticket/budget')
    need(spawned['phase']=='spawned' and spawned['revision']==1 and spawned['process']==process and spawned['spec']==sup['spec'] and ready['phase']=='ready' and ready['revision']==2 and ready['spec']==sup['spec'] and ready['process']==process and ready['updatedAtMs']<start['expiresAtMs'],'Spawned/Ready did not preserve original physical process/startup budget')
    need(values['admit']=={'knownOriginalCommit':True} and values['release_owner']=={'writerClosed':True,'ownerReleased':True} and values['handoff']==sup and ready['ownerEpoch']==sup['ownerEpoch']==intent['parentEpoch']+1 and ready['ownerId']==sup['ownerId']!=intent['parentOwnerId'],'Known commit/writer close/owner handoff differs')
    stopped=b['stopped'];after=b['after']
    need(stopped['phase']=='stopped' and stopped['revision']==sup['revision']+1 and stopped['spec']==sup['spec'] and stopped['process']==process and after[0]['schemaVersion']==25 and after[0]['ownerEpoch']==sup['ownerEpoch'] and after[1]['phase']=='requested' and after[1]['revision']==0 and after[1]['request']==r['request'],'Owned B stop or no-source-effects root differs')

def verify(proof,source,target,reservation):
    command=k.verify(proof,source,target,reservation,updater_schema=25,kind=KIND)
    verify_bootstrap(proof['cases'][0],target)
    return command

def audit(proof,source,target,reservation,*,profile=PROFILE):
    profile_schemas(profile);command=verify(proof,source,target,reservation)
    changes=[('secondUpdaterWorkflowProved',True),('actualChildExited',False),('outsideOriginalJob',False),('outsideTaskDomain',False),('insideFixtureGuardian',False),('originalKeeperAlive',False),('report/originalRetained',True),('report/startAttempted',False),('report/bootstrapCreationProved',False),('report/updaterWorkflowProved',True),('report/generation','other'),('report/worker/birth','1'),('report/request/idempotencyKey','changed'),('report/phases/0/elapsedMs',True),('report/phases/3/data/expiresAtMs',0),('report/phases/5/data/writerClosed',False),('report/phases/5/data/ownerReleased',False),('report/phases/6/data/ownerEpoch',0),('report/supervisor/process/processId',0),('reservation/intent/previous/selectionSha256','0'*64),('image/sha256','0'*64),('stopped/phase','active'),('after/1/phase','committed')]
    for path,value in changes:
        bad=copy.deepcopy(proof);node=bad['cases'][0]['activationBootstrap'];parts=path.split('/')
        for part in parts[:-1]:node=node[int(part)] if isinstance(node,list) else node[part]
        part=int(parts[-1]) if isinstance(node,list) else parts[-1]
        need(canonical(node[part])!=canonical(value),'No-op bootstrap mutation '+path);node[part]=value
        try:verify(bad,source,target,reservation)
        except (ValueError,KeyError,TypeError,AssertionError):pass
        else:raise ValueError('Bootstrap reader accepted mutation '+path)
    return {'commandId':command,'negativeAudits':len(changes),'bootstrapCreationProved':True,'secondUpdaterWorkflowProved':False}
