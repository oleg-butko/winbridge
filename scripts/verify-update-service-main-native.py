#!/usr/bin/env python3
"""Readonly audit of a saved Main25 run; never submit/restart/adopt an updater."""
import argparse
import hashlib
import importlib.util
import json
import re
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, ROOT/'scripts'/path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module

def original_session_required(archive):
    # This pinned worker B is the actual Active process performing bootstrap.
    # Frozen pre-session sources keep their older contract; new instrumentation
    # must not silently pass if its original-session proof is missing.
    with zipfile.ZipFile(archive) as source:
        return b'"original_updater_session_probe"' in source.read('winbridge/apps/worker/src/bootstrap_validation.rs')


def main33_resident_model_extra(archive):
    # This regression entered the resident filter without changing the SDK.
    name = 'pending_receiver_data_require_original_resident_receipt_and_exact_unconfirmed_decision'
    with zipfile.ZipFile(archive) as source:
        tests = source.read('winbridge/apps/update/src/journal/activation_finalization/tests.rs')
        return ('journal::activation_finalization::tests::' + name,) if f'fn {name}()'.encode() in tests else ()


def main33_production_driver_contracts(archive):
    with zipfile.ZipFile(archive) as source:
        drivers = source.read('winbridge/crates/protocol/src/update/updater_compatibility.rs')
    _, function, implementation = drivers.partition(b'fn implemented_windows() -> Self {')
    if not function:
        raise ValueError('Missing frozen Windows driver definition')
    implementation = implementation.split(b'pub fn unavailable()', 1)[0]
    contracts = []
    for name in (b'activation', b'controller_confirmation', b'desktop_update'):
        values = re.findall(rb'^\s*' + name + rb': (None|Some\(1\)),\s*$', implementation, re.MULTILINE)
        if len(values) != 1:
            raise ValueError('Unrecognized frozen Windows driver contract')
        contracts.append(1 if values[0] == b'Some(1)' else None)
    return tuple(contracts)


def main33_startup_timeouts(producer, target, second_target):
    def budget(executor, candidate):
        policy = executor.read('winbridge/apps/update/src/activation.rs')
        constants = dict(re.findall(
            rb'^pub const ((?:LEGACY_)?STARTUP_TIMEOUT_MS): u64 = ([\d_]+);$', policy, re.MULTILINE))
        default = int(constants[b'STARTUP_TIMEOUT_MS'].replace(b'_', b''))
        if b'LEGACY_STARTUP_TIMEOUT_MS' not in constants:
            if default != 240000:
                raise ValueError('Unrecognized frozen startup budget')
            return default
        legacy = int(constants[b'LEGACY_STARTUP_TIMEOUT_MS'].replace(b'_', b''))
        if (default, legacy) not in ((480000, 300000), (600000, 300000), (1200000, 300000)):
            raise ValueError('Unrecognized negotiated startup budgets')
        candidate_main = candidate.read('winbridge/apps/worker/src/main.rs')
        supports_extended = (b'"--activation-startup-support"' in candidate_main
                             and b'STARTUP_BUDGET_MARKER' in candidate_main)
        if default == 1200000:
            if (b'"--activation-startup-support-v2"' in candidate_main
                    and b'STARTUP_BUDGET_MARKER_V2' in candidate_main):
                return default
            return 600000 if supports_extended else legacy
        return default if supports_extended else legacy

    with zipfile.ZipFile(producer) as a, zipfile.ZipFile(target) as b, zipfile.ZipFile(second_target) as c:
        # The original coordinator uses A for B. The next coordinator is built from C.
        return budget(a, b), budget(c, c)


def main(controller=False, lifetime=False, ready_loss=False, resident=False, finalization=False, keeper=False, bootstrap=False, two_generations=False):
    bootstrap = bootstrap or two_generations
    keeper = keeper or bootstrap
    finalization = finalization or keeper
    resident = resident or finalization
    ready_loss = ready_loss or resident
    lifetime = lifetime or ready_loss
    controller = controller or lifetime
    parser = argparse.ArgumentParser(description='Readonly native audit; no Windows commands or replay.')
    parser.add_argument('--profile', choices=(('worker19-updater25', 'worker19-updater26', 'worker19-updater27-desktop','worker19-updater27-headless') if two_generations else ('worker19-updater25',) if bootstrap else ('worker19-updater24',) if keeper else ('worker19-updater23',) if finalization else ('worker19-updater22',) if lifetime else (('worker19-updater21',) if controller else ('worker17-updater20', 'worker19-updater20'))), default=('worker19-updater25' if bootstrap else 'worker19-updater24' if keeper else 'worker19-updater23' if finalization else 'worker19-updater22' if lifetime else ('worker19-updater21' if controller else 'worker17-updater20')))
    parser.add_argument('--run-info', required=True, type=Path)
    parser.add_argument('--source-archive', required=True, type=Path)
    parser.add_argument('--target-archive', required=True, type=Path)
    if two_generations:
        parser.add_argument('--second-target-archive', required=True, type=Path)
    args = parser.parse_args()
    checks = load('main_gate_checks', 'update-two-generations-proof.py' if two_generations else 'update-activation-bootstrap-proof.py' if bootstrap else 'update-activation-keeper-proof.py' if keeper else 'update-activation-finalization-proof.py' if finalization else 'update-activation-resident-proof.py' if resident else 'update-activation-lifetime-ready-loss-proof.py' if ready_loss else ('update-activation-lifetime-proof.py' if lifetime else ('update-activation-controller-proof.py' if controller else 'update-activation-service-proof.py')))
    health = load('service_archive', 'validate-update-health-actor-native.py')
    reader = load('service_reports', 'summarize-update-timings.py')
    observer_names = (
        'verify-update-finalization-main-native.py', 'verify-update-service-main-native.py',
        'update-activation-finalization-proof.py', 'update-activation-resident-proof.py',
        'update-native-generation-proof.py',
        'update-activation-lifetime-ready-loss-proof.py', 'update-activation-lifetime-proof.py',
        'update-activation-controller-proof.py', 'update-activation-service-proof.py',
        'validate-update-health-actor-native.py', 'validate-workflow-native.py', 'summarize-update-timings.py',
    ) if finalization else ()
    if bootstrap:
        observer_names += ('verify-update-bootstrap-main-native.py', 'update-activation-bootstrap-proof.py','update-original-session-proof.py')
    if keeper:
        observer_names += ('verify-update-keeper-main-native.py', 'update-activation-keeper-proof.py',)
    if two_generations:
        observer_names += ('verify-update-two-generations-main-native.py','update-two-generations-proof.py',
            'update-two-generations-pipeline-proof.py','update-two-generations-history-proof.py','update-two-generations-queue-proof.py',
            'update-two-generations-sentinel-proof.py','update-native-trace-proof.py',
            'validate-update-support-actor-native.py','validate-update-support-native.py',
            'update-two-generations-helper-proof.py','native-model-suite-proof.py','update-desktop-terminal-proof.py',
            'fixed-network-slot.py')
    observer_files = {name: hashlib.sha256((ROOT/'scripts'/name).read_bytes()).hexdigest() for name in observer_names}
    local = args.run_info.resolve().parent
    meta = json.loads(args.run_info.read_text())
    source, target = map(health.archive_pin, (args.source_archive, args.target_archive))
    archive_pins = [(args.source_archive,source),(args.target_archive,target)]
    if two_generations:
        second_target = health.archive_pin(args.second_target_archive)
        archive_pins.append((args.second_target_archive,second_target))
        checks.need(meta['secondTarget'] == second_target,'Saved third source changed')
    # Expected schemas come from a selected reviewed profile, then independently
    # bind to both verified source archives. Never infer them from the proof.
    expected_worker, expected_updater = checks.profile_schemas(args.profile)
    for path, pin in archive_pins:
        with zipfile.ZipFile(path) as archive:
            worker = health.native.worker_schema_from_source(archive.read('winbridge/apps/worker/src/store.rs'))
            updater = health.native.updater_schema_from_source(archive.read('winbridge/apps/update/src/journal.rs'))
        checks.need((worker, updater) == (expected_worker, expected_updater), 'Selected profile differs from verified source/target schemas')
        checks.need(hashlib.sha256(path.read_bytes()).hexdigest() == pin['archiveSha256'], 'Schema archive changed after verification')
    checks.need(meta['source'] == source and meta['target'] == target and meta['taskId'], 'Saved source/task scope changed')
    raw_request = (local/'request.json').read_bytes()
    checks.need(hashlib.sha256(raw_request).hexdigest() == meta['requestSha256'], 'Saved request changed')
    request = json.loads(raw_request)
    task = json.loads((local/'terminal.json').read_text())
    checks.need(task['taskId'] == meta['taskId'] and task['status'] == 'succeeded' and task['exitCode'] == 0
                and task['submission'] == request['request']['request'], 'Task is not the saved terminal submission')
    if controller:
        before=json.loads((local/'info-before.json').read_text())
        acceptance=json.loads((local/'acceptance.json').read_text())
        checks.need(meta['profile']==args.profile and request['requestContractVersion']==acceptance['requestContractVersion']==2
                    and request['context']==acceptance['context']==before['fencedRequests']['context']
                    and acceptance['outcome']=='responded' and acceptance['response']['kind']=='task'
                    and acceptance['response']['task']['taskId']==task['taskId']
                    and type(task['exitCode']) is int and task['submission']['projectId']=='snapshot-fixture'
                    and task['submission']['idempotencyKey']==('native-main33-204-' if two_generations else 'native-main32-204-' if bootstrap else 'native-main31-204-' if keeper else 'native-main30-204-' if finalization else 'native-main29-204-' if resident else 'native-main28-204-' if ready_loss else ('native-main27-204-' if lifetime else 'native-main26-204-'))+meta['run'], 'Main26 admission/context/task identity changed')
    files = reader.verified_files(Path(meta['reportDirectory']))
    report = json.loads(files['report.json'].decode('utf-8-sig'))
    network_slot = None
    if two_generations:
        network_slot = load('verified_main_network_slot', 'fixed-network-slot.py').verify(
            meta, before, report['activationReservation'], request,
            two_generations=True, profile=args.profile)
    checks.need(report['kind'] == ('activation_two_generations_main_native_gate' if two_generations else 'activation_bootstrap_main_native_gate' if bootstrap else 'activation_keeper_main_native_gate' if keeper else 'activation_finalization_main_native_gate' if finalization else 'activation_resident_main_native_gate' if resident else 'activation_lifetime_ready_loss_main_native_gate' if ready_loss else ('activation_lifetime_main_native_gate' if lifetime else ('activation_controller_main_native_gate' if controller else 'activation_service_main_native_gate'))) and report['passed'] is True
                and report['error'] is None and report['sourceCommit'] == source['sourceCommit']
                and report['sourceArchiveSha256'] == source['archiveSha256'] and report['target'] == target
                and report['installedRuntimeApplied'] is False and report['windowsOpened'] is False
                and report['migrationChecked'] is False, 'Wrong or incomplete native report')
    commands = report['commands']
    checks.need(all(type(c['exitCode']) is int and c['exitCode'] == 0 for c in commands), 'A native command failed')
    if controller:
        stack_commands=[c for c in commands if c['name']=='main-driver-owner-stack']
        checks.need(len(stack_commands)==1,'Missing/repeated original IO owner-stack regression')
        stack_log=files[stack_commands[0]['log']].decode('utf-8-sig')
        checks.need('update_control::validation::owner_stack::tests' in stack_commands[0]['arguments']
                    and 'test result: ok. 2 passed; 0 failed;' in stack_log,
                    'Original IO owner-stack regressions not selected')
    for name in ('shutdown-old-real-set', 'service-validation-worker-build', 'shutdown-main-pipeline'):
        checks.need(sum(c['name'] == name for c in commands) == 1, 'Missing/repeated full pipeline step: '+name)
    main_command = next(c for c in commands if c['name'] == 'shutdown-main-pipeline')
    log = files[main_command['log']].decode('utf-8-sig')
    checks.verify_main_selection(main_command, log)
    if ready_loss:
        if two_generations:
            checks.verify_boundaries(commands, files, profile=args.profile,
                                     resident_model_extra=main33_resident_model_extra(args.source_archive))
        else:
            checks.verify_boundaries(commands, files)
    proof = checks.pipeline.read_json(files,'candidate-health-actor-proof.json') if two_generations else json.loads(files['candidate-health-actor-proof.json'].decode('utf-8-sig'))
    if two_generations:
        checks.need(report['secondTarget'] == second_target and report['productionAdmissionPassed'] is False
                    and report['productionRefusalChecked'] is True and task['submission']['timeoutMs'] == 7200000,
                    'Main33 source/refusal/outer budget changed')
        retirement = checks.verify_archive(report,files,profile=args.profile)
        result = checks.audit(proof,source,target,second_target,report['activationReservation'],files,retirement,
                              report['activationMarkerSha256'],profile=args.profile,
                              require_original_session=original_session_required(args.target_archive),
                              startup_timeouts=main33_startup_timeouts(args.source_archive, args.target_archive, args.second_target_archive),
                              production_driver_contracts=main33_production_driver_contracts(args.source_archive),
                              network_slot=network_slot)
        if args.profile in ('worker19-updater26','worker19-updater27-desktop','worker19-updater27-headless'):
            publication = load('desktop_terminal', 'update-desktop-terminal-proof.py')
            result['desktopPublication'] = publication.audit(proof, files)
    else:
        result = checks.audit(proof, source, target, report['activationReservation'], profile=args.profile)
    result.update(checks.audit_auxiliary(files, proof, source))
    if args.profile in ('worker19-updater20','worker19-updater21','worker19-updater22','worker19-updater23','worker19-updater24','worker19-updater25','worker19-updater26','worker19-updater27-desktop','worker19-updater27-headless'):
        epoch_commands = [c for c in commands if c['name'] == 'service-history-epoch-check']
        checks.need(len(epoch_commands) == 1, 'Missing policy epoch/history corruption regression')
        epoch_log = files[epoch_commands[0]['log']].decode('utf-8-sig')
        epoch_name = 'activation_writer::local_service_history_hash_allows_only_the_exact_policy_owner_epoch'
        checks.need(epoch_name in epoch_commands[0]['arguments'] and '--exact' in epoch_commands[0]['arguments']
                    and epoch_name in epoch_log and 'test result: ok. 1 passed; 0 failed;' in epoch_log,
                    'Policy epoch/history regression not selected')
        reference = meta['worker17ReferenceSha256']
        checks.need(report.get('worker17ReferenceSha256') == reference, 'Native migration reference differs from saved request')
        migration_command = [c for c in commands if c['name'] == 'worker17-to19-cold-migration']
        checks.need(len(migration_command) == 1, 'Missing/repeated native worker migration gate')
        migration_log = files[migration_command[0]['log']].decode('utf-8-sig')
        checks.need('actual_seventeen_history_migrates_to_nineteen_without_replay_or_old_worker_write ... ok' in migration_log,
                    'Actual worker17 migration test was not selected')
        result.update(checks.verify_worker_migration(json.loads(files['worker-journal-attribution-migration-proof.json'].decode('utf-8-sig')), reference, source))
    observations_raw = (local/'controller-observations.jsonl').read_bytes()
    observations = [json.loads(line) for line in observations_raw.splitlines()]
    preflight = proof['cases'][0]['activationWriter']['controllerPreflight']
    activity=[]
    if controller:
        activity_raw=(local/'controller-activity.jsonl').read_bytes()
        receipt=proof['cases'][0]['activationController']['record']['state']['receipt']
        activity=checks.verify_activity(activity_raw,json.loads((local/'controller-activity-sources.json').read_text()),
                    json.loads((local/'controller-final-status.json').read_text()),json.loads((local/'controller-exit.json').read_text()),meta,receipt)
        if two_generations:
            second_receipt=proof['cases'][0]['secondWorkflow']['activationController']['record']['state']['receipt']
            checks.verify_activity(activity_raw,json.loads((local/'controller-activity-sources.json').read_text()),
                json.loads((local/'controller-final-status.json').read_text()),json.loads((local/'controller-exit.json').read_text()),meta,second_receipt)
    if resident:
        checks.verify_resident_activity(activity, proof)
    preflight_seen=any(x['response']['status']['connected'] is True
                        and x['response']['status']['sessionId'] == preflight['connection']['sessionId'] for x in observations)
    if controller:
        preflight_seen=preflight_seen or any(r.get('event')=='worker_connected'
                      and r.get('sessionId')==preflight['connection']['sessionId']
                      and r.get('generation')==preflight['workerGeneration'] for r in activity)
    checks.need(observations and all(x['pidAlive'] is True and x['response']['status']['instanceId'] == meta['instanceId'] for x in observations)
                and preflight_seen,
                'Isolated controller availability/session not observed')
    if controller:
        checks.need(report['profile']==args.profile,'Wrong Main26 report profile')
        checks.need((local/'controller-activity.jsonl').read_bytes()==activity_raw,'Controller activity changed on second read')
        result.update(controllerActivitySha256=hashlib.sha256(activity_raw).hexdigest(),controllerActivityRecords=len(activity))
    before, after = (json.loads((local/name).read_text()) for name in ('info-before.json', 'info-after.json'))
    checks.need(before['build'] == after['build'] and before['generation'] == after['generation']
                and before['fencedRequests']['context'] == after['fencedRequests']['context']
                and after['activeTaskCount'] == 0 and after.get('maintenanceError') is None
                and after.get('journalRecoveryRequired') is None, 'Installed worker changed or needs recovery')
    checks.need(reader.verified_files(Path(meta['reportDirectory'])) == files, 'Report changed on second complete read')
    result.update(run=meta['run'], taskId=meta['taskId'], filesVerifiedTwice=len(files),
                  reportSha256=hashlib.sha256(files['report.json']).hexdigest(),
                  proofSha256=hashlib.sha256(files['candidate-health-actor-proof.json']).hexdigest(),
                  controllerObservationsSha256=hashlib.sha256(observations_raw).hexdigest(),
                  controllerObservations=len(observations), installedWorkerUnchanged=True,
                  runtimeArchive=report['runtimeArchive'], storage=report['storage'])
    if finalization:
        import subprocess
        checks.need(observer_files == {name: hashlib.sha256((ROOT/'scripts'/name).read_bytes()).hexdigest() for name in observer_names},
                    'Observer source changed during the independent audit')
        result.update(observerFiles=observer_files,
                      observerCommit=subprocess.check_output(['git','-C',str(ROOT),'rev-parse','HEAD'],text=True).strip(),
                      observerDirty=bool(subprocess.check_output(['git','-C',str(ROOT),'status','--porcelain','--',*['scripts/'+name for name in observer_names]])))
    print(json.dumps(result, ensure_ascii=False, indent=2))


if __name__ == '__main__':
    main()
