"""Explicit Main33 composition. Two native cycles never imply production install."""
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
    f.service.verify_native_barriers(files, first['activationWriter'], source, scope=None)
    f.service.verify_native_barriers(files, second['activationWriter'], source, scope=uid)
    negative = pipeline.read_json(files, 'main33-production-refusal-proof.json')
    refusal_result = verify_production_refusal(negative, source, second_target,
        f.windows_path(reservation['runDirectory']).parent, {binding['updateId'], uid})
    return dict(kind='main33_independent_proof', profile=profile, finalizationCommandIds=[command1, command2],
        pipeline=pipeline_result, history=history_result, queue=queue_result, sentinel=sentinel_result,
        production=refusal_result, fullMain33=True, installedRuntimeApplied=False, windowsOpened=False)
