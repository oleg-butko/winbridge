"""Explicit Main33 composition. Two native cycles never imply production install."""
import copy
import importlib.util
from pathlib import Path
import re


def load(name, file):
    spec = importlib.util.spec_from_file_location(name, Path(__file__).with_name(file))
    module = importlib.util.module_from_spec(spec); spec.loader.exec_module(module)
    return module


bootstrap = load('two_bootstrap', 'update-activation-bootstrap-proof.py')
k = bootstrap.k
f = k.f
pipeline = load('two_pipeline', 'update-two-generations-pipeline-proof.py')
history = load('two_history', 'update-two-generations-history-proof.py')
queue = load('two_queue', 'update-two-generations-queue-proof.py')
sentinel = load('two_sentinel', 'update-two-generations-sentinel-proof.py')
support = load('two_production_refusal', 'validate-update-support-actor-native.py')
need = f.need
PROFILE = 'worker19-updater25'
KIND = 'activation_two_generations_main_native_proof'
TEST = 'actual_active_worker_completes_two_isolated_native_update_generations'
REFUSAL_TEST = 'candidate_support::actual_main_blocks_incompatible_production_drain_before_worker_effects'


def profile_schemas(profile):
    need(type(profile) is str and profile == PROFILE, 'Main33 requires explicit worker19/updater25')
    return 19, 25


def verify_selection(command, log, selected):
    need(command['arguments'] == ['test','-p','winbridge-worker','--features','bundled-sqlite,update-validation',
         '--test','update_shutdown','--locked','--offline','--','--exact',selected,'--ignored','--test-threads=1','--nocapture'], 'Main33 exact native selection differs')
    log = re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]', '', log)
    need(len(re.findall(r'^test '+re.escape(selected)+r' \.\.\.', log, re.M)) == 1
         and re.findall(r'^running (\d+) tests?\s*$', log, re.M) == ['1']
         and len(re.findall(r'^test result:', log, re.M)) == 1
         and re.search(r'^test result: ok\. 1 passed; 0 failed; 0 ignored;', log, re.M) is not None,
         'Main33 native test was absent/repeated/not successful')


def verify_main_selection(command, log):
    verify_selection(command, log, TEST)


def verify_production_refusal(proof, source, target, expected_root, positive_ids):
    support.verify(proof, source, target, expected_root, expected_schema=25, production=True, worker_schema=19)
    verify_production_refusal_cleanup(proof, positive_ids)
    return dict(productionRefusalVerified=True, legacyFallbackRefused=True, productionAdmissionPassed=False)


def verify_production_refusal_cleanup(proof, positive_ids):
    """Extra current-fixture cleanup facts, after the full support proof check."""
    worker = proof['beforeCleanup']['worker']['process']
    job = proof['ownedFixtureJob']
    need(sentinel.same(job, sentinel.identity(worker, job['jobName']))
         and job['jobName'].startswith('WinBridge-support-main-validation-')
         and f.uuid_string(job['jobName'][len('WinBridge-support-main-validation-'):])
         and all(proof[key] is True for key in ('ownedJobEmpty','originalMainExited','readersFinished')),
         'Separate refusal lacks exact original process/Job/reader cleanup')
    need(proof['beforeCleanup']['before']['update']['updateId'] not in positive_ids,
         'Production refusal reused the positive native journal operation')


def required_files(scope):
    need(f.uuid_string(scope),'Invalid explicit required-file scope')
    prefix = 'None-generation-'+scope+'-'
    stages = [prefix+stage+suffix for _,stage,*_ in pipeline.STAGES for suffix in ('.json','-intent.json','-sent.json')]
    barriers = [p+name for p in ('None-',prefix) for name in
        ('activation-state-before_release.json','activation-state-after_release.json','activation-writer-before-send.json')]
    sentinel_files = ['None-supervisor-stderr.log','None-sentinel-before-resume.json',
        'None-sentinel-before-second-workflow.json','None-sentinel-after-previous-keeper-exit.json',
        'None-sentinel-after-second-keeper.json','None-sentinel-after-main-guardian-cleanup.json',
        'None-sentinel-retired.json','None-main33-sentinel-runs.log','None-sentinel-stdout.log','None-sentinel-stderr.log']
    return tuple(stages+barriers+sentinel_files+['None-main33-build-stdout.bin','None-main33-build-stderr.bin',
        prefix+'previous-retirement.json','None-main33-queue-runs.log','main33-production-refusal-proof.json'])


def verify(proof, source, target, second_target, reservation, files, retirement, marker_sha256, *, profile=PROFILE):
    profile_schemas(profile)
    need(proof['secondTarget'] == second_target
         and len({pin['sourceCommit'] for pin in (source, target, second_target)}) == 3
         and len({pin['manifestSha256'] for pin in (source, target, second_target)}) == 3, 'Require three distinct immutable source pins')
    command1 = k.verify(proof, source, target, reservation, updater_schema=25, kind=KIND, generation=k.Generation.FIRST)
    command2 = k.verify(proof, source, second_target, reservation, updater_schema=25, kind=KIND, generation=k.Generation.SECOND)
    need(command1 != command2, 'Two cycles reused a finalization command')
    first, = proof['cases']; second = first['secondWorkflow']
    binding = first['activationKeeper']['first']['binding']
    uid = second['activationKeeper']['first']['binding']['updateId']
    bootstrap.verify_creation(first, target, second_target, second['bootstrap'],
                              before_key='beforeEffects', keeper_alive_key='originalKeeperAliveAtHandoff')
    need('activationBootstrap' not in first and 'stopped' not in second['bootstrap']
         and 'remainingNativeAdmissionAndReaderChecks' not in second, 'Main32 explicit Stop/incomplete Main33 cannot pass as two workflows')
    worker_image = first['activationFinalization']['record']['state']['receipt']['compatibility']['identity']['image']
    pipeline_result = pipeline.verify(second, binding, worker_image['sha256'], target, second_target, reservation, files)
    history_result = history.verify(first, second, target, second_target, files)
    queue_result = queue.verify(second, binding, first['activationKeeper']['infoAfter']['build'],
        reservation['runtimeDirectory'], str(f.windows_path(reservation['runDirectory'])/'None'/'bootstrap-fixture'),
        files['None-main33-queue-runs.log'])
    sentinel_result = sentinel.verify(first, second, reservation, marker_sha256, retirement, files)
    for case, scope in ((first,None),(second,uid)):
        prefix = 'None-' if scope is None else 'None-generation-'+scope+'-'
        for name in ('activation-state-before_release.json','activation-state-after_release.json','activation-writer-before-send.json'):
            pipeline.read_json(files,prefix+name)  # Reject duplicate/private fields before the legacy factual checker.
        f.service.verify_native_barriers(files, case['activationWriter'], source, scope=scope)
    negative = pipeline.read_json(files, 'main33-production-refusal-proof.json')
    refusal_result = verify_production_refusal(negative, source, second_target,
        f.windows_path(reservation['runDirectory']).parent, {binding['updateId'], uid})
    return dict(kind='main33_independent_proof', profile=profile, finalizationCommandIds=[command1, command2],
        pipeline=pipeline_result, history=history_result, queue=queue_result, sentinel=sentinel_result,
        production=refusal_result, fullMain33=True, installedRuntimeApplied=False, windowsOpened=False)


def audit(proof, source, target, second_target, reservation, files, retirement, marker_sha256, *, profile=PROFILE):
    """Re-run the entire graph after deliberate corruptions, never Windows RPC."""
    args = (proof,source,target,second_target,reservation,files,retirement,marker_sha256)
    result = verify(*args,profile=profile)
    changes = [
        ('kind',bootstrap.KIND), ('installedRuntimeApplied',True), ('secondTarget/sourceCommit',source['sourceCommit']),
        ('cases/0/activationFinalization/taskEffect','ACTIVE\nACTIVE\n'),
        ('cases/0/activationKeeper/first/originalCustodyHeld',False),
        ('cases/0/secondWorkflow/activationKeeper/first/workerAlive',False),
        ('cases/0/secondWorkflow/activationKeeper/actualNewOwnerAcquired',False),
        ('cases/0/secondWorkflow/activationFinalization/releaseCommandCount',2),
        ('cases/0/secondWorkflow/activationFinalization/taskEffect','ACTIVE\nACTIVE\n'),
        ('cases/0/secondWorkflow/activationFinalization/configWriteSucceeded',False),
        ('cases/0/secondWorkflow/activationFinalization/record/state/receipt/authority/epoch',0),
        ('cases/0/secondWorkflow/afterOwnedExit/originalWorkerExited',False),
        ('cases/0/secondWorkflow/afterOwnedExit/automaticColdLaunchCount',1),
        ('cases/0/secondWorkflow/activationWriter/workerAuthorityBefore/epoch',0),
        ('cases/0/secondWorkflow/activationWriter/preservedRowsAfter/sha256','0'*64),
        ('cases/0/secondWorkflow/activationWriter/normalHistory/0/output',[]),
        ('cases/0/secondWorkflow/activationWriter/normalHistory/0/task/status','cancelled'),
        ('cases/0/secondWorkflow/oldAuthorityRefused',False),
        ('cases/0/secondWorkflow/previousRetirement/originalActivationJobEmpty',False),
        ('cases/0/secondWorkflow/previousRetirement/observedAtMs',0),
        ('cases/0/secondWorkflow/previousKeeperExit/outputIncomplete',True),
        ('cases/0/secondWorkflow/previousWorkerExited',False),
        ('cases/0/secondWorkflow/bootstrap/outsideOriginalJob',False),
        ('cases/0/secondWorkflow/bootstrap/originalKeeperAliveAtHandoff',False),
        ('cases/0/secondWorkflow/bootstrap/report/startAttempted',False),
        ('cases/0/secondWorkflow/bootstrap/report/phases/3/data/expiresAtMs',0),
        ('cases/0/secondWorkflow/queue/outputAfterW2',[]),
        ('cases/0/secondWorkflow/queue/duplicateAfterW2/response/task/status','cancelled'),
        ('cases/0/secondWorkflow/queue/updaterResumedUserQueue',True),
        ('cases/0/secondWorkflow/admissionPolicy/productionAdmissionPassed',True),
        ('cases/0/secondWorkflow/admissionPolicy/v19DecisionAbsentBeforeNativeDrain',False),
        ('cases/0/secondWorkflow/support/candidateSupport/assessment/blockers',[]),
        ('cases/0/secondWorkflow/build/build/cleanupVerified',False),
        ('cases/0/secondWorkflow/sentinelRetirement/readersFinished',False),
    ]
    def replace(root,path,value):
        node = root; parts = path.split('/')
        for part in parts[:-1]:
            node = node[int(part)] if isinstance(node,list) else node[part]
        key = int(parts[-1]) if isinstance(node,list) else parts[-1]
        need(f.canonical(node[key]) != f.canonical(value),'No-op Main33 audit: '+path)
        node[key] = value
    def rejected(values,label):
        try:
            verify(*values,profile=profile)
        except (ValueError,KeyError,TypeError,IndexError):
            return
        raise ValueError('Main33 reader accepted corruption: '+label)
    for path,value in changes:
        bad = list(args); bad[0] = copy.deepcopy(proof); replace(bad[0],path,value)
        rejected(bad,path)
    file_changes = [
        ('None-main33-queue-runs.log',b''), ('None-main33-build-stderr.bin',b'forged compiler output'),
        ('None-sentinel-stdout.log',b''), ('None-supervisor-stderr.log',b''),
    ]
    for name,value in file_changes:
        need(files[name] != value,'No-op Main33 file audit: '+name)
        bad = list(args); bad[5] = dict(files,**{name:value}); rejected(bad,name)
    refusal_changes = [('ownedJobEmpty',False),('originalMainExited',False),('readersFinished',False),
        ('beforeCleanup/compatible/legacyFallbackRejected',False),('beforeCleanup/compatible/beginDrainCount',1),
        ('record/result/assessment/blockers',[])]
    for path,value in refusal_changes:
        negative = pipeline.read_json(files,'main33-production-refusal-proof.json'); replace(negative,path,value)
        bad = list(args); bad[5] = dict(files,**{'main33-production-refusal-proof.json':f.canonical(negative)})
        rejected(bad,'separate production refusal/'+path)
    missing = required_files(proof['cases'][0]['secondWorkflow']['activationKeeper']['first']['binding']['updateId'])
    for name in missing:
        bad = list(args); bad[5] = dict(files); del bad[5][name]
        rejected(bad,'missing '+name)
    for path,value in (('executionBodyCompleted',False),('jobNames',retirement['jobNames'][:-1]),('newActivationPermit',True)):
        bad = list(args); bad[6] = copy.deepcopy(retirement); replace(bad[6],path,value)
        rejected(bad,'retirement/'+path)
    return dict(result,negativeAudits=len(changes)+len(file_changes)+len(refusal_changes)+len(missing)+3)
