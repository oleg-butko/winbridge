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
helper = load('two_helper', 'update-two-generations-helper-proof.py')
support = load('two_production_refusal', 'validate-update-support-actor-native.py')
need = f.need
PROFILE = 'worker19-updater25'
PROFILES = {PROFILE: (19, 25), 'worker19-updater26': (19, 26), 'worker19-updater27-desktop': (19, 27), 'worker19-updater27-headless': (19, 27)}
KIND = 'activation_two_generations_main_native_proof'
TEST = 'actual_active_worker_completes_two_isolated_native_update_generations'
REFUSAL_TEST = 'candidate_support::actual_main_blocks_incompatible_production_drain_before_worker_effects'
verify_worker_migration = f.verify_worker_migration
audit_auxiliary = f.audit_auxiliary
verify_activity = f.verify_activity


def profile_schemas(profile):
    need(type(profile) is str and profile in PROFILES, 'Main33 requires an explicit reviewed worker/updater profile')
    return PROFILES[profile]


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


FINALIZATION_PREFIX = 'journal::activation_finalization::tests::'
ABORT_PREFIX = FINALIZATION_PREFIX + 'keeper_tests::handoff_tests::abort_cleanup_sql_tests::'
SCHEMA26_MODELS = {
    'required': (
        FINALIZATION_PREFIX + 'completion_tests::desktop_result_changes_only_when_the_durable_active_fact_changes',
        ABORT_PREFIX + 'original_cleanup_retirement_publication_failure_retains_writer_and_retries_only_the_report',
        ABORT_PREFIX + 'retiring_publication_requires_the_exact_latest_terminal_root_and_is_idempotent',
    ),
    'ignored': (
        'runtime_replacement::physical::activation_files::activation_process::finalization::keeper::predecessor_tests::predecessor_wait_helper',
        FINALIZATION_PREFIX + 'keeper_tests::opening_retirement_tests::original_no_admission_retirement_retains_same_busy_sqlite_writer_and_outside_lease',
        FINALIZATION_PREFIX + 'keeper_tests::opening_retirement_tests::original_failed_opening_retirement_preserves_migration_receipt_without_claiming_again',
        FINALIZATION_PREFIX + 'keeper_tests::opening_retirement_tests::original_opening_retirement_refuses_changed_report_history_and_unresolved_transaction',
        ABORT_PREFIX + 'reentry_preflight_tests::genuine_prefix_tests::genuine_sdk25_parent5_migrates_admits_aborts_and_reenters_owner8_without_rewriting_selection',
        ABORT_PREFIX + 'reentry_preflight_tests::genuine_prefix_tests::genuine_sdk25_parent5_opening_failure_observes_same_migration6_or_claim7_without_admission_or_unlock',
    ),
}

SCHEMA27_PEERS = {
    'required': (
        'local_peer::process_tests::both_pipe_directions_observe_distinct_original_processes_despite_payload_pid',
        'local_peer::windows_tests::accepted_named_pipe_authenticates_the_real_client_pid',
    ),
    'ignored': ('local_peer::process_tests::client_peer_helper',),
}


def verify_boundaries(commands, files, *, profile=PROFILE, resident_model_extra=()):
    # Main33 includes the existing-owner finalization-history regression added
    # in 3cd19c3. Frozen Main32 keeps its original 41-test expectation.
    _, updater_schema = profile_schemas(profile)
    bootstrap.verify_boundaries(
        commands, files, finalization_model_count=42,
        finalization_suite=SCHEMA26_MODELS if updater_schema in (26, 27) else None,
        resident_peer_suite=SCHEMA27_PEERS if updater_schema == 27 else None,
        resident_model_extra=resident_model_extra)
    verify_two_generation_boundaries(commands,files)
    if profile == 'worker19-updater27-headless':
        for name,selected,count in (
                ('headless-actor-admission','supervisor::desktop::tests::',6),
                ('headless-snapshot-admission','journal::desktop_exit::tests::headless_snapshot_requires_original_supervisor_owner_and_no_desktop_history',1)):
            matches = [c for c in commands if c['name'] == name]
            need(len(matches) == 1, 'Missing/repeated native headless admission selector')
            command, = matches
            need(command['arguments'] == ['test','-p','winbridge-update','--features','bundled-sqlite,update-validation','--lib',selected,'--locked','--offline','--','--test-threads=1','--nocapture'], 'Wrong headless admission selector')
            log = files[command['log']].decode('utf-8-sig')
            need(re.findall(r'test result: ok\. ([0-9]+) passed; 0 failed; 0 ignored;',log) == [str(count)], 'Native headless admission tests did not execute')


BOUNDARIES = (
    ('main33-bootstrap-retirement','update_bootstrap_retirement',(
        'failed_before_start_does_not_invent_a_second_activation_job',
        'missing_supervisor_cannot_hide_a_started_or_unknown_creation',
        'malformed_or_foreign_report_is_not_a_no_start_fact',
        'known_exit_before_ready_preserves_spawned_scope_without_inventing_active',
        'foreign_or_unknown_exit_never_supplies_cleanup_scope')),
    ('main33-isolated-support-profile','update_native_support',(
        'isolated_report_keeps_all_production_blockers_without_a_permit',
        'isolated_report_rejects_wrong_source_schema_flavor_and_fabricated_readiness')),
    ('main33-generation-binding','update_fixture_context',(
        'private_client_binds_both_origins_to_the_confirmed_generation',
        'foreign_nonce_launch_and_unconfirmed_metadata_never_create_a_client',
        'generation_keeps_legacy_outputs_and_separates_later_effects_without_serializing_nonce',
        'generation_cannot_fall_back_to_another_client_or_turn_update_id_into_a_path')),
    ('main33-process-queue','fixture_gate',(
        'gate_refuses_existing_release_started_and_pending_markers_without_overwriting',
        'gate_finishes_under_user_pause_and_reopen_deduplicates_without_a_second_process')),
)


def verify_two_generation_boundaries(commands,files):
    for name, selected, required in BOUNDARIES:
        count = len(required)
        rows = [c for c in commands if c['name'] == name]
        need(len(rows) == 1,'Missing/repeated Main33 boundary: '+name)
        command, = rows
        need(command['arguments'] == ['test','-p','winbridge-worker','--features','bundled-sqlite,update-validation',
             '--test',selected,'--locked','--offline','--','--test-threads=1','--nocapture'], 'Wrong Main33 boundary selector: '+name)
        log = re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]', '', files[command['log']].decode('utf-8-sig'))
        need(len(re.findall(r'^test result:',log,re.M)) == 1
             and re.search(r'^test result: ok\. '+str(count)+r' passed; 0 failed; 0 ignored;',log,re.M) is not None,
             'Main33 boundary did not execute: '+name)
        need(re.findall(r'^running (\d+) tests?\s*$',log,re.M) == [str(count)]
             and sorted(re.findall(r'^test ([A-Za-z0-9_:]+) \.\.\.',log,re.M)) == sorted(required),
             'Wrong/repeated Main33 boundary methods: '+name)
    refusal = [c for c in commands if c['name'] == 'main33-production-refusal']
    need(len(refusal) == 1,'Missing/repeated disjoint production refusal')
    verify_selection(refusal[0],files[refusal[0]['log']].decode('utf-8-sig'),REFUSAL_TEST)


def verify_resident_activity(rows, proof):
    first, = proof['cases']
    for case in (first,first['secondWorkflow']):
        for key in ('first','second'):
            observed = case['activationResident'][key]['activationResident']['observation']['result']['frame']
            need(any(r.get('event') == 'worker_connected' and r.get('sessionId') == observed['sessionId']
                     and r.get('generation') == observed['providerGeneration'] for r in rows),
                 'Missing actual Debian connection for one of the two resident generations')


def verify_desktop(proof, source, reservation, files):
    gui = pipeline.read_json(files, 'None-desktop-cutover.json')
    need(sentinel.same(gui, proof['desktop']) and f.integer(gui['schemaVersion'],1)
         and gui['kind'] == 'main33_original_desktop_exit' and gui['passed'] is True
         and gui['background'] is True and gui['automaticReopen'] is False
         and gui['ownedGuiJobEmpty'] is True, 'Original GUI execution/retirement evidence missing')
    saved, exited = gui['saved'], gui['exited']
    record, old = exited['outbox'], saved['outbox']
    binding, delivery = record['intent']['binding'], record['delivery']
    receipt = delivery['receipt']
    physical, original = delivery['physical'], gui['originalGui']
    first = proof['cases'][0]
    keeper = first['activationKeeper']['first']['binding']
    shutdown = first['beforeReplacement']['shutdown']['delivery']['receipt']
    runtime = f.windows_path(reservation['runtimeDirectory'])
    need(saved['phase'] == 'saved' and exited['phase'] == 'exited'
         and saved['driverActive'] is False and exited['driverActive'] is False
         and exited['exitCustodyHeld'] is True and old['intent'] == record['intent']
         and old['delivery']['state'] == 'saved' and delivery['state'] == 'exited'
         and old['delivery']['receipt'] == receipt
         and binding['updateId'] == keeper['updateId'] and binding['launchId'] == keeper['launchId']
         and binding['supervisor'] == keeper['coordinator']
         and binding['worker']['process'] == shutdown['process']
         and binding['ownerId'] == shutdown['updaterOwnerId'] and binding['ownerEpoch'] == shutdown['updaterEpoch'],
         'GUI save/exit belongs to another original owner/worker/update')
    process = binding['desktop']['process']
    build = binding['desktop']['descriptor']['build']
    need(process == physical['process'] and receipt['desktop'] == binding['desktop']
         and process['processId'] == original['processId'] and process['birth'] == str(original['creationTime'])
         and process['hostId'] == original['hostId'] and process['sessionId'] == original['sessionId']
         and physical['exactProcessExited'] is True
         and receipt['savedAtMs'] <= physical['observedAtMs'] <= shutdown['acceptedAtMs']
         and build['sourceCommit'] == source['sourceCommit'] and build['sourceManifestSha256'] == source['manifestSha256']
         and binding['desktop']['descriptor']['role'] == 'desktop', 'Original GUI process/source/exit ordering differs')
    state = gui['stateFile']
    need(state == receipt['stateFile'] and f.windows_path(state['path']) == runtime/'winbridge-desktop-state.local.json'
         and f.windows_path(gui['runtimeDirectory']) == runtime
         and state['querySupported'] is False and f.integer(state['bytes']) and 0 < state['bytes'] <= 1024**2
         and re.fullmatch(r'[0-9a-f]{64}', state['sha256']) is not None
         and re.fullmatch(r'[0-9]+:[0-9]+:[0-9]+', state['fileIdentity']) is not None
         and re.fullmatch(r'[0-9]+:[0-9]+:[0-9]+', gui['launchLeaseIdentity']) is not None,
         'Saved GUI state/runtime/identity evidence differs')
    return gui


def verify_headless(proof, source, reservation, files):
    h = pipeline.read_json(files, 'None-headless-cutover.json')
    need(sentinel.same(h, proof['headless']) and type(h['schemaVersion']) is int and h['schemaVersion'] == 1
         and h['kind'] == 'main33_original_headless_preparation' and h['passed'] is True
         and h['automaticReopen'] is False and h['noGuiSaveOrExit'] is True
         and 'saved' not in h and 'exited' not in h, 'Original headless proof missing or claims GUI Save/Exit')
    case = proof['cases'][0]
    binding = case['activationKeeper']['first']['binding']
    shutdown = case['beforeReplacement']['shutdown']['delivery']['receipt']
    before, after = h['rootBefore'], h['rootAfter']
    worker = h['worker']
    need(sentinel.same(before, after) and before['phase'] == 'candidate_verified'
         and before['updateId'] == binding['updateId'] and f.integer(before['revision'])
         and sentinel.same(before['request'], case['activationFinalization']['updaterAfter'][1]['request'])
         and h['launchId'] == binding['launchId'] and sentinel.same(h['supervisor'], binding['coordinator'])
         and h['ownerId'] == shutdown['updaterOwnerId'] and h['ownerEpoch'] == shutdown['updaterEpoch']
         and type(h['ownerEpoch']) is int and sentinel.same(worker['process'], shutdown['process'])
         and worker['build']['sourceCommit'] == source['sourceCommit']
         and worker['build']['sourceManifestSha256'] == source['manifestSha256'],
         'Headless preparation belongs to another original root/owner/worker')
    ready = h['prepared']
    rejected = h['rejectedGuiReply']
    need(sentinel.same(ready, h['duplicate']) and ready['desktopSupervisorVersion'] == 1
         and type(ready['desktopSupervisorVersion']) is int and ready['launchId'] == h['launchId']
         and f.uuid_string(ready['requestId']) and ready['phase'] == 'headless'
         and ready['driverActive'] is False and ready['exitCustodyHeld'] is False
         and ready['outbox'] is None and ready['error'] is None
         and type(h['registrationError']) is int and h['registrationError'] == 33
         and type(h['rejectedGuiStart']) is str and 'headless' in h['rejectedGuiStart']
         and rejected['error'] == h['rejectedGuiStart']
         and type(rejected['desktopSupervisorVersion']) is int and rejected['desktopSupervisorVersion'] == 1
         and rejected['launchId'] == h['launchId'] and f.uuid_string(rejected['requestId'])
         and rejected['requestId'] != ready['requestId'] and rejected['phase'] == 'indeterminate'
         and rejected['outbox'] is None and rejected['driverActive'] is False and rejected['exitCustodyHeld'] is False
         and sentinel.same(ready, h['afterRejectedGuiStart']),
         'Headless original preparation/dedup/registration refusal differs')
    runtime = f.windows_path(reservation['runtimeDirectory'])
    state = h['stateFile']
    need(f.windows_path(h['runtimeDirectory']) == runtime
         and f.windows_path(state['path']) == runtime/'winbridge-desktop-state.local.json'
         and state['querySupported'] is False and f.integer(state['bytes']) and 0 < state['bytes'] <= 1024**2
         and re.fullmatch(r'[0-9a-f]{64}', state['sha256']) is not None
         and re.fullmatch(r'[0-9]+:[0-9]+:[0-9]+', state['fileIdentity']) is not None
         and re.fullmatch(r'[0-9]+:[0-9]+:[0-9]+', h['launchLeaseIdentity']) is not None,
         'Headless original state/lease/runtime differs')
    need(len(h['blockedLaunches']) == 2, 'Both actual GUI launch forms must be refused')
    seen = set()
    for row, (name, arguments) in zip(h['blockedLaunches'], (
            ('headless-blocked-foreground', []), ('headless-blocked-background', ['--background']))):
        original = pipeline.read_json(files, 'None-'+name+'-process.json')
        identity, command = original['identity'], original['command']
        job_prefix = 'WinBridge-desktop-fixture-'+str(worker['process']['processId'])+'-'
        stderr = files['None-'+name+'-stderr.log'].decode('utf-8-sig')
        need(row['name'] == name and row['arguments'] == arguments
             and type(row['exitCode']) is int and row['exitCode'] == 3 and row['ownedJobEmpty'] is True
             and sentinel.same(row['identity'], identity) and identity['processId'] == original['pid']
             and type(identity['processId']) is int and identity['processId'] > 0 and identity['processId'] not in seen
             and identity['processId'] not in (worker['process']['processId'], h['supervisor']['processId'])
             and type(identity['creationTime']) is int and 0 < identity['creationTime'] < 2**64
             and type(identity['sessionId']) is int
             and type(command['timeoutMs']) is int and command['timeoutMs'] == 120000
             and identity['hostId'] == worker['process']['hostId'] and identity['sessionId'] == worker['process']['sessionId']
             and original['jobName'] == identity['jobName'] and identity['jobName'].startswith(job_prefix)
             and f.uuid_string(identity['jobName'][len(job_prefix):])
             and f.windows_path(command['executable']) == runtime/'winbridge-desktop.exe'
             and f.windows_path(command['workingDirectory']) == runtime and command['arguments'] == arguments
             and sentinel.same(original['image'], case['replacement']['record']['batch']['files'][2]['spec']['old'])
             and stderr == row['stderr'] and 'WinBridge interface could not register its runtime:' in stderr
             and 'stopped before opening state or UI' in stderr,
             'Actual blocked GUI image/process/Job/registration diagnostics differ')
        seen.add(identity['processId'])
    return h


def verify_desktop_file_observation(case):
    replacement, finalization = case['replacement'], case['activationFinalization']
    observed = replacement['desktopObservation']
    need(f.integer(observed['schemaVersion'], 1) and observed['completedAfterFinalization'] is True
         and finalization['first']['activationFinalization']['verificationPinsRetired'] is True
         and f.uuid_string(observed['finalizationCommandId'])
         and observed['finalizationCommandId'] == finalization['record']['command']['commandId']
         and f.integer(observed['observedAtMs'])
         and observed['observedAtMs'] >= finalization['record']['state']['receipt']['compatibility']['observedAtMs'],
         'Desktop DATA hashes must follow original verification retirement')
    metadata = observed['beforeRetirement']
    need(len(metadata) == 2, 'Original old/new Desktop metadata missing')
    for meta, image in zip(metadata, (replacement['actualRetainedFiles'][2], replacement['actualInstalledFiles'][2])):
        need(meta['metadataOnly'] is True and meta['dataReadDenied'] is True
             and f.integer(meta['nativeReadError'], 32) and 'sha256' not in meta
             and f.windows_path(meta['path']) == f.windows_path(image['path'])
             and meta['fileIdentity'] == image['fileIdentity']
             and f.integer(meta['bytes']) and meta['bytes'] > 0 and meta['bytes'] == image['bytes'],
             'Original Desktop metadata/actual late DATA read binding differs')


def verify_archive(report, files, *, profile=PROFILE):
    retirement = pipeline.read_json(files,'main33-runtime-retirement.json')
    plan = pipeline.read_json(files,'main33-runtime-archive-plan.json')
    complete = pipeline.read_json(files,'main33-runtime-archive-complete.json')
    archive = report['runtimeArchive']; reservation = report['activationReservation']
    required = {'winbridge-worker.exe','winbridge-fixture.exe','winbridge-desktop.exe','winbridge-update.exe',
        'winbridge-worker.local.json','winbridge-update.local.json','winbridge-installed-set.json','winbridge-activation-runtime.json',
        'update','update-state'}
    desktop = profile in ('worker19-updater27-desktop','worker19-updater27-headless')
    if desktop:
        required |= {'winbridge-desktop.local.json','winbridge-desktop-state.local.json'}
        if profile == 'worker19-updater27-desktop': required.add('logs')
        gui = pipeline.read_json(files, 'None-headless-cutover.json' if profile == 'worker19-updater27-headless' else 'None-desktop-cutover.json')
        for entry in plan['entries']:
            if entry['name'] == 'winbridge-desktop-state.local.json':
                need(len(entry['snapshot']) == 1, 'GUI archive snapshot is not one original file')
                item = entry['snapshot'][0]
                need(item['path'] == '' and item['directory'] is False, 'GUI archive must retain one regular root file')
                state = gui['stateFile']
                need((item['identity'],item['bytes'],item['sha256']) == (state['fileIdentity'],state['bytes'],state['sha256']), 'Saved GUI state changed before archive')
            elif entry['name'] == 'update-state':
                leases = [item for item in entry['snapshot'] if item['path'] == 'desktop-launch.lock']
                need(len(leases) == 1 and leases[0]['directory'] is False
                     and leases[0]['identity'] == gui['launchLeaseIdentity'] and leases[0]['bytes'] == 0,
                     'GUI lease changed before archive')
    names = [entry['name'] for entry in plan['entries']]
    need(len(names) == len(set(names)) and required <= set(names) <= required|({'winbridge-desktop.local.json','logs'} if desktop else {'winbridge-desktop.local.json'})
         and names[-1] == 'winbridge-activation-runtime.json', 'Archive omitted/repeated an original runtime entry')
    need(f.integer(plan['schemaVersion'],1) and plan['kind'] == 'winbridge_test_runtime_archive'
         and sentinel.same(plan['binding'],reservation) and plan['markerSha256'] == report['activationMarkerSha256']
         and f.windows_path(plan['archiveDirectory']) == f.windows_path(archive['directory'])
         and type(plan['runtimeIdentity']) is str and re.fullmatch(r'[0-9]+:[0-9]+:[0-9]+',plan['runtimeIdentity']) is not None
         and f.hashlib.sha256(files['main33-runtime-archive-plan.json']).hexdigest() == archive['planSha256']
         and plan['retirementProofSha256'] == f.hashlib.sha256(files['main33-runtime-retirement.json']).hexdigest(),
         'Archive plan lost original binding/retirement/raw SHA')
    need(f.integer(complete['schemaVersion'],1) and complete['passed'] is True and complete['oldPathsNotRewritten'] is True
         and complete['planSha256'] == archive['planSha256'] and f.integer(complete['entries'],len(plan['entries']))
         and f.integer(archive['entries'],len(plan['entries'])), 'Archive completion/entry count differs')
    return retirement


def verify_production_refusal(proof, source, target, expected_root, positive_ids, *,
                              updater_schema=25, driver_contracts=(None, None, None)):
    support.verify(proof, source, target, expected_root, expected_schema=updater_schema,
                   production=True, worker_schema=19, driver_contracts=driver_contracts)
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
    return helper.FILES+tuple(stages+barriers+sentinel_files+['None-main33-build-stdout.bin','None-main33-build-stderr.bin',
        prefix+'previous-retirement.json','None-main33-queue-runs.log','main33-production-refusal-proof.json'])


def verify(proof, source, target, second_target, reservation, files, retirement, marker_sha256, *,
           profile=PROFILE, require_original_session=False, network_slot=None,
           startup_timeouts=(240000, 240000), production_driver_contracts=(None, None, None)):
    _, updater_schema = profile_schemas(profile)
    if profile == 'worker19-updater27-desktop':
        verify_desktop(proof, source, reservation, files)
    if profile == 'worker19-updater27-headless':
        verify_headless(proof, source, reservation, files)
    if profile in ('worker19-updater27-desktop','worker19-updater27-headless'):
        verify_desktop_file_observation(proof['cases'][0])
    need(proof['secondTarget'] == second_target
         and len({pin['sourceCommit'] for pin in (source, target, second_target)}) == 3
         and len({pin['manifestSha256'] for pin in (source, target, second_target)}) == 3, 'Require three distinct immutable source pins')
    command1 = k.verify(proof, source, target, reservation, updater_schema=updater_schema, kind=KIND, generation=k.Generation.FIRST, network_slot=network_slot, startup_timeout_ms=startup_timeouts[0])
    command2 = k.verify(proof, source, second_target, reservation, updater_schema=updater_schema, kind=KIND, generation=k.Generation.SECOND, network_slot=network_slot, startup_timeout_ms=startup_timeouts[1])
    need(command1 != command2, 'Two cycles reused a finalization command')
    first, = proof['cases']; second = first['secondWorkflow']
    sessions = [case['activationController']['record']['state']['receipt']['session']['sessionId'] for case in (first,second)]
    need(len(set(sessions)) == 2,'Two real worker generations must not reuse a controller session')
    binding = first['activationKeeper']['first']['binding']
    uid = second['activationKeeper']['first']['binding']['updateId']
    bootstrap.verify_creation(first, target, second_target, second['bootstrap'],
                              before_key='beforeEffects', keeper_alive_key='originalKeeperAliveAtHandoff', updater_schema=updater_schema)
    session_report=second['bootstrap']['report']
    session_data=session_report['phases'][0]['data'].get('originalSession')
    session_result=None
    if require_original_session or session_data is not None:
        need(session_data is not None,'Pinned source requires an actual original-session probe')
        session_result=bootstrap.original_session.audit(session_data, session_report['worker'],
            session_report['generation'],session_report['context'],session_report['request'])
    helper_result = helper.verify(second, second_target, reservation, files)
    need('activationBootstrap' not in first and 'stopped' not in second['bootstrap']
         and 'remainingNativeAdmissionAndReaderChecks' not in second, 'Main32 explicit Stop/incomplete Main33 cannot pass as two workflows')
    worker_image = first['activationFinalization']['record']['state']['receipt']['compatibility']['identity']['image']
    pipeline_result = pipeline.verify(second, binding, worker_image['sha256'], target, second_target, reservation, files, updater_schema=updater_schema)
    history_result = history.verify(first, second, target, second_target, files)
    queue_result = queue.verify(second, binding, first['activationKeeper']['infoAfter']['build'],
        reservation['runtimeDirectory'], str(f.windows_path(reservation['runDirectory'])/'None'/'bootstrap-fixture'),
        files['None-main33-queue-runs.log'])
    sentinel_result = sentinel.verify(first, second, reservation, marker_sha256, retirement, files)
    # The harness stays A; the fresh coordinator executing cycle two is C.
    # W1 and its loaded runtime baseline remain B throughout that admission.
    for case, scope, executor_source in ((first,None,source),(second,uid,second_target)):
        prefix = 'None-' if scope is None else 'None-generation-'+scope+'-'
        for name in ('activation-state-before_release.json','activation-state-after_release.json','activation-writer-before-send.json'):
            pipeline.read_json(files,prefix+name)  # Reject duplicate/private fields before the legacy factual checker.
        f.service.verify_native_barriers(files, case['activationWriter'], executor_source, scope=scope)
    negative = pipeline.read_json(files, 'main33-production-refusal-proof.json')
    refusal_result = verify_production_refusal(negative, source, second_target,
        f.windows_path(reservation['runDirectory']).parent, {binding['updateId'], uid},
        updater_schema=updater_schema, driver_contracts=production_driver_contracts)
    return dict(kind='main33_independent_proof', profile=profile, finalizationCommandIds=[command1, command2],
        pipeline=pipeline_result, history=history_result, queue=queue_result, sentinel=sentinel_result, helper=helper_result,
        production=refusal_result, fullMain33=True, installedRuntimeApplied=False, windowsOpened=False,
        **({'originalSession':session_result} if session_result is not None else {}))


def audit(proof, source, target, second_target, reservation, files, retirement, marker_sha256, *,
          profile=PROFILE, require_original_session=False, network_slot=None,
          startup_timeouts=(240000, 240000), production_driver_contracts=(None, None, None)):
    """Re-run the entire graph after deliberate corruptions, never Windows RPC."""
    args = (proof,source,target,second_target,reservation,files,retirement,marker_sha256)
    options=dict(profile=profile,require_original_session=require_original_session,network_slot=network_slot,
                 startup_timeouts=startup_timeouts,production_driver_contracts=production_driver_contracts)
    result = verify(*args,**options)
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
        ('cases/0/secondWorkflow/previousKeeperExit/outputIncomplete',None),
        ('cases/0/secondWorkflow/previousKeeperExit/outputReadFailed',True),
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
            verify(*values,**options)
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
