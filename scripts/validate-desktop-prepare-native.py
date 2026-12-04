#!/usr/bin/env python3
"""Actual owned Windows GUI gate, after the same source's full component gate."""
import argparse
import base64
import hashlib
import importlib.util
import json
from pathlib import Path, PureWindowsPath
import shutil
import time
import uuid

ROOT = Path(__file__).resolve().parents[1]
# Protocol v1 accepts legacy shorter windows up to DESKTOP_PREPARATION_WINDOW_MS.
# This is the original admission window, not an observer timeout extension.
DESKTOP_PREPARATION_WINDOW_MS = 120_000


def load(name, file):
    spec = importlib.util.spec_from_file_location(name, ROOT / 'scripts' / file)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


check = load('desktop_gate_check', 'check-updater.py')
reader = load('desktop_gate_reader', 'summarize-update-timings.py')
rpc = load('desktop_gate_rpc', 'validate-workflow-native.py')
common = load('desktop_gate_common', 'run-update-service-main-native.py')
archive_reader = load('desktop_gate_archive', 'validate-update-health-actor-native.py')


def save(path, value):
    with path.open('x') as stream:
        json.dump(value, stream, ensure_ascii=False, indent=2)


def endpoint(config):
    cfg = json.loads(config.read_text())
    return Path(cfg['stateDirectory']) / ('controller-' + cfg['instanceId'] + '.sock')


def verify_original_chain(data, proof, source, late_exit=False):
    """Cross-check exported native observations; no process/dispatch authority."""
    saved, exited = proof['saved'], proof['exited']
    before, after = saved['outbox'], exited['outbox']
    intent = before['intent']
    binding = intent['binding']
    desktop = binding['desktop']
    delivery, finished = before['delivery'], after['delivery']
    receipt = delivery['receipt']
    observation = data('gui-prepare.saved.json')['observation']
    supervisor = data('desktop-supervisor.json')
    armed, restored = data('gui-prepare.json'), data('gui-restored.json')
    def need(value, message):
        if not value:
            raise ValueError(message)
    need(all(type(v) is int and v == 1 for v in (before['schemaVersion'], after['schemaVersion'], intent['schemaVersion'])),
         'Desktop outbox schema differs')
    need(after['intent'] == intent and after['revision'] > before['revision']
         and delivery['state'] == 'saved' and finished['state'] == 'exited'
         and finished['receipt'] == receipt, 'Save/Exit durable lineage differs')
    canonical = json.dumps([1, intent['requestId'], binding, intent['reason']],
                           ensure_ascii=False, sort_keys=True, separators=(',', ':')).encode()
    need(intent['intentSha256'] == hashlib.sha256(b'winbridge.desktop-exit.v1\n' + canonical).hexdigest(),
         'Desktop original intent digest differs')
    need(intent['requestId'] == proof['requestId'] == receipt['requestId'] == observation['requestId']
         and receipt['intentSha256'] == observation['intentSha256'] == intent['intentSha256']
         and receipt['desktop'] == desktop
         and observation['sessionId'] == desktop['sessionId'] and observation['phase'] == 'saved'
         and observation['saved'] == receipt and observation['error'] is None,
         'Original GUI Saved receipt/session differs')
    need(saved['launchId'] == exited['launchId'] == binding['launchId'] == supervisor['spec']['launchId']
         and binding['updateId'] == supervisor['spec']['updateId']
         and binding['supervisor'] == supervisor['process']
         and binding['worker'] == supervisor['spec']['worker']
         and binding['ownerId'] == supervisor['ownerId'] and binding['ownerEpoch'] == supervisor['ownerEpoch'],
         'Original worker/supervisor/owner lineage differs')
    need(desktop['process'] == armed['process'] == finished['physical']['process']
         and finished['physical']['exactProcessExited'] is True
         and finished['physical']['runtimeIdentity'] == desktop['runtimeIdentity'],
         'Physical exit is not the originally observed GUI')
    need(desktop['descriptor']['build']['sourceCommit'] == source['sourceCommit']
         and desktop['descriptor']['build']['sourceManifestSha256'] == source['manifestSha256']
         and desktop['descriptor']['build']['sourceDirty'] is False
         and binding['worker']['build'] == proof['sourceBuild'], 'GUI/worker compiled source differs')
    need(all(type(v) is int for v in (binding['deadlineAtMs'], binding['admittedAtMs'], receipt['savedAtMs'], delivery['atMs'], finished['physical']['observedAtMs'], finished['atMs']))
         and 0 < binding['deadlineAtMs'] - binding['admittedAtMs'] <= DESKTOP_PREPARATION_WINDOW_MS
         and binding['admittedAtMs'] <= receipt['savedAtMs'] < binding['deadlineAtMs']
         and receipt['savedAtMs'] <= delivery['atMs'] <= finished['physical']['observedAtMs'] <= finished['atMs']
         and observation['deadlineAtMs'] == binding['deadlineAtMs'], 'Original save/exit time window differs')
    abort = data('desktop-abort.json')
    need(abort['phase'] == 'completed' and abort['cleanupVerified'] is True
         and abort['spec']['updateId'] == binding['updateId']
         and abort['spec']['ownerId'] == binding['ownerId'] and abort['spec']['ownerEpoch'] == binding['ownerEpoch']
         and abort['spec']['originalPhase'] == ('candidate_verified' if late_exit else 'quiesced')
         and abort['workerReleased']['phase'] == 'released',
         'Original abort/worker lease release was not confirmed before reopen')
    early = data('desktop-early-drain-refused.json')
    original = early['before']['update']
    need(original == early['after']['update'] and original['phase'] == 'candidate_verified'
         and original['updateId'] == binding['updateId'] and original['revision'] == binding['rootRevision']
         and early['before']['candidateDrain']['phase'] == early['after']['candidateDrain']['phase'] == 'not_admitted'
         and early['drainBefore'] == early['drainAfter']
         and early['drainAfter'] == dict(intent=None, commands=[], quiescedRevision=None)
         and early['workerBefore']['lease'] == early['workerAfter']['lease']
         and early['workerAfter']['lease']['phase'] == 'source_held'
         and 'original confirmed Desktop Exit' in early['error']
         and 'original confirmed Desktop Exit' in early['compatibleError'],
         'Early drain refusal changed original root/SQL/worker or bypassed Desktop gate')
    if late_exit:
        verify_late_exit(data, before, after, abort, original, early['workerAfter']['lease'], need)
    else:
        verify_drain(data, exited, supervisor, binding, finished, original, early, need)
    state_file = receipt['stateFile']
    need(PureWindowsPath(state_file['path']) == PureWindowsPath(desktop['runtimeDirectory']) / 'winbridge-desktop-state.local.json'
         and type(state_file['bytes']) is int and 0 < state_file['bytes'] <= 1024 * 1024 and bool(state_file['fileIdentity'])
         and state_file['querySupported'] is False and state_file['sha256'] == proof['stateSha256'],
         'Actual saved file evidence differs')
    state = data('gui-prepare.saved.json')['state']
    context = binding['worker']['context']
    instance = context['instanceId']
    need(instance.startswith('desktop-gate-205-'), 'GUI state belongs to another worker')
    def scoped(rows, project):
        return [r for r in rows if r['workerInstanceId'] == instance and r['projectId'] == project]
    commands = scoped(state['drafts'], 'source')
    need(len(commands) == 1 and commands[0]['argumentsJson'] == armed['expectedArguments']
         and commands[0]['executable'] == 'cmd.exe', 'Queued Unicode command scope/content differs')
    deliveries = scoped(state['deliveryDrafts'], 'secondary')
    profiles = scoped(state['workflowProfiles'], 'source')
    need(len(deliveries) == 1 and PureWindowsPath(deliveries[0]['workspaceRoot']).name == 'secondary-доставка-🧪'
         and any(p['name'] == armed['expectedName'] and p['parametersJson'] == armed['expectedProfile']
                 and p['workspaceRoot'] == commands[0]['workspaceRoot'] for p in profiles)
         and any(p['name'] == '' and p['parametersJson'] == armed['expectedDraft']
                 and p['workspaceRoot'] == commands[0]['workspaceRoot'] for p in profiles)
         and state['notificationPreferences']['volumePercent'] == 37,
         'Queued delivery/workflow/preferences scope/content differs')
    need(not any(d.get('argumentsJson') == armed['expectedArguments']
                 for d in data('gui-prepare.waiting.json')['state']['drafts']),
         'Held queue tail was already persisted before release')
    need(restored['process'] != desktop['process'] and restored['state'] == state,
         'Reopen reused the original process or lost Saved forms')
    for name, stamp in [('gui-prepare', desktop['process']), ('gui-restored', restored['process']),
                        ('worker', binding['worker']['process'])]:
        process = data(name + '-process.json')
        original = process['identity']
        need(process['pid'] == original['processId'] == stamp['processId']
             and str(original['creationTime']) == stamp['birth'] and original['hostId'] == stamp['hostId']
             and original['sessionId'] == stamp['sessionId'] and original['jobName'] == process['jobName'],
             'Original owned process/Job identity differs: ' + name)


def verify_drain(data, exited, supervisor, binding, finished, original, early, need):
    drained = data('desktop-drain-confirmed.json')
    q, duplicate, held, record = (drained[k] for k in ('quiesced', 'duplicate', 'desktop', 'record'))
    lost = data('desktop-drain-unacknowledged.json')
    need(lost['kind'] == 'desktop_drain_lost_ack' and lost['contractVersion'] == 13
         and lost['action'] == 'drain_candidate' and lost['launchId'] == binding['launchId']
         and lost['expectedSupervisorRevision'] == supervisor['revision']
         and lost['originalParent'] == supervisor['spec']['parent'] == binding['worker']['process']
         and lost['originalServer'] == supervisor['process']
         and type(lost['initialRequestFramesSent']) is int and lost['initialRequestFramesSent'] == 1
         and type(lost['replyHeaderBytesRead']) is int and lost['replyHeaderBytesRead'] == 4
         and type(lost['replyBodyBytesRead']) is int and lost['replyBodyBytesRead'] == 0
         and type(lost['replyBodyBytesDiscarded']) is int and 0 < lost['replyBodyBytesDiscarded'] <= 65536
         and len(lost['requestSha256']) == 64 and all(c in '0123456789abcdef' for c in lost['requestSha256']),
         'Original drain ACK was not discarded by the SAME original parent/server')
    db = record['intent']['binding']
    need(q['update'] == duplicate['update'] and q['update']['phase'] == 'quiesced'
         and q['update']['updateId'] == original['updateId']
         and q['update']['request'] == original['request']
         and q['update']['revision'] > original['revision']
         and q['driverActive'] is False and duplicate['driverActive'] is False
         and q['driverError'] is None and duplicate['driverError'] is None
         and q['candidateDrain'] == duplicate['candidateDrain']
         and q['candidateDrain']['phase'] == 'quiesced' and q['candidateDrain']['confirmedCommands'] == 3
         and q['candidateDrain']['quiescedRevision'] == record['quiescedRevision'] == q['update']['revision']
         and held == exited and held['exitCustodyHeld'] is True and held['driverActive'] is False,
         'Original physical Desktop custody/drain revision did not survive root transition')
    need(db['updateId'] == binding['updateId'] and db['launchId'] == binding['launchId']
         and db['ownerId'] == binding['ownerId'] and db['ownerEpoch'] == binding['ownerEpoch']
         and db['parentRevision'] == binding['rootRevision']
         and db['acceptedAtMs'] >= finished['atMs']
         and q['candidateDrain']['attemptId'] == record['intent']['attemptId']
         and len(record['commands']) == len(record['intent']['commands']) == 3,
         'Drain was not admitted after the SAME original physical GUI Exit')
    lease = early['workerAfter']['lease']
    for ordinal, (row, command, action, phase) in enumerate(zip(record['commands'], record['intent']['commands'],
            ('begin_drain', 'close_dispatch', 'confirm_quiesced'), ('draining', 'quiescing', 'quiesced'))):
        drain_receipt = row['delivery']['receipt']
        need(row['updateId'] == binding['updateId'] and row['attemptId'] == record['intent']['attemptId']
             and row['ordinal'] == ordinal and row['command'] == command
             and command['action'] == action and command['expectedRevision'] == lease['revision'] + ordinal
             and row['delivery']['state'] == 'confirmed' and row['delivery']['atMs'] >= db['acceptedAtMs']
             and drain_receipt['spec'] == lease['spec'] and drain_receipt['phase'] == phase
             and drain_receipt['revision'] == command['expectedRevision'] + 1,
             'Drain original command/receipt scope differs')

def verify_late_exit(data, saved, exited, abort, original, lease, need):
    held = data('gui-late-exit.held.json')
    observed = held['observation']
    refused = data('desktop-late-exit-refused.json')
    view, repeated = refused['pending'], refused['afterRefusal']
    pending = view['outbox']
    issued = pending['delivery']
    intent = pending['intent']
    binding = intent['binding']
    deadline = binding['deadlineAtMs']
    delivery = exited['delivery']
    need(intent == saved['intent'] == exited['intent']
         and pending['revision'] == saved['revision'] + 1 == exited['revision'] - 1
         and issued['state'] == 'exit_issued' and issued['receipt'] == saved['delivery']['receipt']
         and type(issued['atMs']) is int and saved['delivery']['atMs'] <= issued['atMs'] < deadline,
         'Expected one original acknowledged Exit issue')
    need(observed['requestId'] == intent['requestId'] and observed['intentSha256'] == intent['intentSha256']
         and observed['sessionId'] == binding['desktop']['sessionId']
         and observed['deadlineAtMs'] == deadline and observed['phase'] == 'exit_requested'
         and held['process'] == binding['desktop']['process'],
         'The original Desktop did not hold its acknowledged Exit')
    need(all(reply['requestId'] == intent['requestId'] and reply['launchId'] == binding['launchId']
             and reply['phase'] == 'indeterminate' and reply['driverActive'] is False
             and reply['exitCustodyHeld'] is False and reply['outbox'] == pending
             for reply in (view, repeated))
         and refused['beforeRoot'] == refused['afterRoot'] == original
         and refused['beforeLease'] == refused['afterLease'] == lease
         and refused['abortAbsent'] is True and refused['originalGuiAlive'] is True
         and refused['refusal'].startswith('Original operation remains unconfirmed'),
         'Live Desktop refusal changed the original attempt or allowed abort')
    need(deadline <= delivery['physical']['observedAtMs'] <= delivery['atMs'] <= abort['spec']['acceptedAtMs']
         and abort['workerReleased']['spec'] == lease['spec'],
         'Abort was admitted before late physical Exit or released another lease')


def verify_reservation_ack(data, proof, selected):
    if not selected:
        return
    ack = proof.get('reservationAckProof')
    if (not isinstance(ack, dict) or ack.get('ackDiscarded') is not True
            or ack != data('desktop-reservation-ack-proof.json')):
        raise ValueError('Missing matching original reservation ACK proof')
    saved = proof['saved']['outbox']
    events = ack.get('reservationExchanges')
    if (ack.get('savedRevision') != saved['revision'] or not isinstance(events, list)
            or len(events) != 2):
        raise ValueError('Reservation ACK proof has no exact single Reserve/Observe pair')
    remaining = saved['intent']['binding']['deadlineAtMs'] - saved['intent']['binding']['admittedAtMs']
    for event, observe in zip(events, (False, True)):
        if (event.get('updateId') != saved['intent']['binding']['updateId']
                or event.get('observationOnly') is not observe or event.get('error') is not None
                or type(event.get('elapsedMs')) is not int or event['elapsedMs'] < 0
                or type(event.get('remainingMs')) is not int
                or not 0 < event['remainingMs'] <= remaining):
            raise ValueError('Reservation ACK proof replays Reserve or changes root/deadline')
        remaining = event['remainingMs']


def verify(files, source, harness_sha, late_exit=False, lost_reservation_ack=False):
    def data(name):
        return json.loads(files[name].decode('utf-8-sig'))
    report, proof = data('report.json'), data('desktop-validation.json')
    if any(doc.get('lateExit', False) is not late_exit for doc in (report, proof)):
        raise ValueError('Executed GUI scenario differs from the original request')
    if any(doc.get('lostReservationAck', False) is not lost_reservation_ack for doc in (report, proof)):
        raise ValueError('Executed reservation ACK scenario differs from original request')
    verify_reservation_ack(data, proof, lost_reservation_ack)
    if report.get('harnessScriptSha256') != harness_sha:
        raise ValueError('Executed GUI harness script differs from original saved request')
    if report.get('passed') is not True or report.get('exitCode') != 0:
        raise ValueError('Actual GUI test did not pass')
    for document in (report, proof):
        for field, expected in dict(runtimeApplied=False, networkStarted=False,
                                    windowsOpened=True, endToEndUpdateValidated=False).items():
            if document.get(field) is not expected:
                raise ValueError('GUI gate scope differs: ' + field)
    build = proof['sourceBuild']
    if (build['sourceCommit'] != source['sourceCommit'] or build['sourceDirty'] is not False
            or build['sourceManifestSha256'] != source['manifestSha256']):
        raise ValueError('Actual worker provenance differs')
    for field in ('blockedForegroundAndBackground', 'restoredAfterGateRelease',
                  'ownedGuiJobsEmpty', 'originalSupervisorExited', 'workerSurvivedGuiQuit'):
        if proof.get(field) is not True:
            raise ValueError('Missing actual native evidence: ' + field)
    if proof.get('genuineSdkCompatibilityValidated') is not False:
        raise ValueError('GUI fixture cannot claim SDK compatibility')
    saved, exited = proof['saved'], proof['exited']
    if (saved['phase'] != 'saved' or saved['driverActive'] is not False
            or exited['phase'] != 'exited' or exited['driverActive'] is not False
            or exited['exitCustodyHeld'] is not True
            or saved['requestId'] != proof['requestId'] or exited['requestId'] != proof['requestId']
            or saved['launchId'] != exited['launchId']):
        raise ValueError('Original Save/Exit scope or physical custody differs')
    armed, waiting, gui_saved, restored = map(data, (
        'gui-prepare.json', 'gui-prepare.waiting.json', 'gui-prepare.saved.json', 'gui-restored.json'))
    if (armed.get('passed') is not True or armed.get('wrongParentRefusedBeforeSql') is not True
            or armed.get('ackHeld') is not True or waiting.get('frontendAdmissionClosed') is not True
            or waiting.get('backendNotSaved') is not True or gui_saved.get('passed') is not True
            or gui_saved.get('actualUiBlocked') is not True or restored.get('passed') is not True
            or restored.get('actualDomCommand') is not True or restored.get('actualDomWorkflow') is not True
            or restored.get('actualDomDelivery') is not True or restored.get('actualDomPreferences') is not True):
        raise ValueError('Actual DOM/queue/wrong-parent evidence incomplete')
    if gui_saved['state'] != restored['state']:
        raise ValueError('Reopened scoped state differs from actual Saved state')
    if data('worker-cleanup.json').get('confirmed') is not True:
        raise ValueError('Original worker and whole Job cleanup not confirmed')
    if any('.private.' in name for name in files):
        raise ValueError('Private fixture capability leaked into reports')
    verify_original_chain(data, proof, source, late_exit)
    return dict(passed=True, filesVerifiedTwice=len(files),
                reportSha256=hashlib.sha256(files['report.json']).hexdigest(), requestId=proof['requestId'])


def observe(meta_path):
    meta = json.loads(meta_path.read_text())
    if not meta.get('taskId'):
        raise ValueError('Acceptance unknown; reconcile original saved request, never resubmit')
    ep = endpoint(Path(meta['controllerConfig']))
    cursor = 0
    while True:
        task = rpc.call(ep, dict(method='get_task', taskId=meta['taskId']))['task']
        while True:
            chunks = rpc.call(ep, dict(method='read_output', taskId=meta['taskId'], afterSequence=cursor))['chunks']
            if not chunks:
                break
            for chunk in chunks:
                cursor = chunk['sequence']
                print(bytes(chunk['bytes']).decode('utf-8', errors='replace'), end='', flush=True)
        if task['status'] not in ('queued', 'running'):
            break
        time.sleep(2)
    terminal = meta_path.with_name('terminal.json')
    if not terminal.exists():
        save(terminal, task)
    directory = Path(meta['reportDirectory'])
    if task['status'] != 'succeeded' or task['exitCode'] != 0:
        failure = describe_failure(directory)
        raise ValueError(f"Original GUI task {task['status']} (exit {task['exitCode']}). "
                         f"{failure} Preserve context {meta_path}; reports {directory}")
    first, second = reader.verified_files(directory), reader.verified_files(directory)
    if first != second:
        raise ValueError('Published GUI report changed between verification reads')
    print(json.dumps(verify(first, meta['source'], meta['harnessScriptSha256'], meta.get('lateExit', False), meta.get('lostReservationAck', False)), ensure_ascii=False), flush=True)


def describe_failure(directory):
    try:
        files = reader.verified_files(directory)
        harness = json.loads(files['report.json'].decode('utf-8-sig'))
        driver = json.loads(files.get('desktop-validation-error.json', b'{}').decode('utf-8-sig'))
        cleanup = json.loads(files.get('worker-cleanup.json', b'{}').decode('utf-8-sig'))
        details = [value for value in (harness.get('error'), driver.get('error')) if isinstance(value, str) and value]
        details.append('Owned GUI Job cleanup confirmed.' if cleanup.get('confirmed') is True
                       else 'Owned GUI Job cleanup unconfirmed.')
        return ' '.join(details)
    except (OSError, ValueError, KeyError, AttributeError) as error:
        return f'No verified failure report ({error}).'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source-archive', type=Path)
    parser.add_argument('--component-metadata', type=Path)
    parser.add_argument('--controller-config', type=Path, default=ROOT / '.winbridge/controller-snapshot.local.json')
    parser.add_argument('--observe', type=Path)
    scenario = parser.add_mutually_exclusive_group()
    scenario.add_argument('--late-exit', action='store_true')
    scenario.add_argument('--lose-reservation-ack', action='store_true')
    args = parser.parse_args()
    if args.observe:
        if args.late_exit or args.lose_reservation_ack:
            parser.error('--observe uses the scenario saved in the original request')
        observe(args.observe)
        return
    if not args.source_archive or not args.component_metadata:
        parser.error('--source-archive and --component-metadata required')
    source = archive_reader.archive_pin(args.source_archive, require_built_ui=True)
    component_meta = json.loads(args.component_metadata.read_text())
    files = reader.verified_files(Path(component_meta['reportDirectory']))
    component = json.loads(files['report.json'].decode('utf-8-sig'))
    check.verify_report(component, component_meta, args.source_archive)
    if component_meta['mode'] != 'full' or component_meta['source'] != source:
        raise ValueError('Same exact source full gate required')
    cfg_path = args.controller_config.resolve()
    ep = endpoint(cfg_path)
    component_task = rpc.call(ep, dict(method='get_task', taskId=component_meta['taskId']))['task']
    if component_task['status'] != 'succeeded' or component_task['exitCode'] != 0:
        raise ValueError('Full component task not confirmed successful')
    info = rpc.call(ep, dict(method='info'))['info']
    if (info['platform'] != 'windows' or info['activeTaskCount'] != 0
            or info.get('maintenanceError') or info.get('journalRecoveryRequired')
            or info['controllerConnection']['state'] != 'connected'):
        raise ValueError('Healthy idle ordinary worker required')
    free = shutil.disk_usage(ROOT).free
    if free < 6 * 1024**3:
        raise ValueError('Less than 6 GiB Debian free')
    project = next(p for p in info['projects'] if p['id'] == 'snapshot-fixture' and p['allowDirectCommands'])
    run = time.strftime('%Y%m%d-%H%M%S', time.gmtime()) + '-' + uuid.uuid4().hex[:8]
    local = ROOT / '.winbridge/desktop-native' / run
    local.mkdir(parents=True)
    report = Path('/mnt/hgfs/shared/WinBridge/desktop-native') / run / 'result'
    peer = PureWindowsPath('K:/VMs/shared/WinBridge/desktop-native') / run / 'result'
    work = PureWindowsPath(project['workspaceRoot']) / 'workflow-validation' / ('retained-desktop-' + run)
    archive = PureWindowsPath('K:/VMs/shared') / args.source_archive.resolve().relative_to('/mnt/hgfs/shared')
    component_path = PureWindowsPath('K:/VMs/shared') / Path(component_meta['reportDirectory']).relative_to('/mnt/hgfs/shared') / 'report.json'
    harness_bytes = (ROOT / 'scripts/test-desktop-prepare-native.ps1').read_bytes()
    harness_sha = hashlib.sha256(harness_bytes).hexdigest()
    encoded_harness = base64.b64encode(harness_bytes).decode('ascii')
    scenario_argument = ''
    if args.late_exit:
        scenario_argument = ' -LateExit'
    elif args.lose_reservation_ack:
        scenario_argument = ' -LoseReservationAck'
    ps = rpc.ps_string
    script = f'''$ErrorActionPreference='Stop';$ProgressPreference='SilentlyContinue'
$work={ps(str(work))};$archive={ps(str(archive))};$peer={ps(str(peer))}
foreach($path in @($work,$archive,$peer)){{
 $ancestor=[IO.Path]::GetFullPath($path)
 while($ancestor){{
  try{{if([IO.File]::GetAttributes($ancestor) -band [IO.FileAttributes]::ReparsePoint){{throw 'Linked GUI fixture path'}}}}catch [IO.FileNotFoundException]{{}}catch [IO.DirectoryNotFoundException]{{}}
  $ancestor=[IO.Path]::GetDirectoryName($ancestor)
 }}
}}
if(Test-Path -LiteralPath $work){{throw 'Existing GUI context preserved; no replay'}}
if([IO.DriveInfo]::new('K:\\').AvailableFreeSpace -lt 6GB){{throw 'Less than 6 GiB Windows free'}}
[void][IO.Directory]::CreateDirectory($work)
$copy=Join-Path $work ([IO.Path]::GetFileName($archive));[IO.File]::Copy($archive,$copy,$false)
if((Get-FileHash -LiteralPath $copy -Algorithm SHA256).Hash.ToLowerInvariant() -cne {ps(source['archiveSha256'])}){{throw 'Copied source changed'}}
Expand-Archive -LiteralPath $copy -DestinationPath $work
# Keep the full-gate product sources byte-for-byte unchanged. The independent
# harness uses pinned libraries from that archive plus its own explicit hash.
$harness=Join-Path $work 'harness';[void][IO.Directory]::CreateDirectory($harness)
Copy-Item -LiteralPath (Join-Path $work 'winbridge/scripts/lib') -Destination (Join-Path $harness 'lib') -Recurse
$gate=Join-Path $harness 'gate.ps1'
$bytes=[Convert]::FromBase64String({ps(encoded_harness)})
$file=[IO.File]::Open($gate,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::Read)
try{{$file.Write($bytes,0,$bytes.Length);$file.Flush($true)}}finally{{$file.Dispose()}}
if((Get-FileHash -LiteralPath $gate -Algorithm SHA256).Hash.ToLowerInvariant() -cne {ps(harness_sha)}){{throw 'GUI harness copy changed'}}
& pwsh.exe -NoProfile -NonInteractive -File $gate -SourceDirectory (Join-Path $work 'winbridge') -SourceArchive $copy -SourceArchiveSha256 {ps(source['archiveSha256'])} -ComponentReport {ps(str(component_path))} -ComponentReportSha256 {ps(hashlib.sha256(files['report.json']).hexdigest())} -ReportDirectory (Join-Path $work 'reports'){scenario_argument}
$code=$LASTEXITCODE
if(Test-Path -LiteralPath (Join-Path $work 'reports')){{
 [void][IO.Directory]::CreateDirectory($peer)
 foreach($f in Get-ChildItem -LiteralPath (Join-Path $work 'reports') -File){{[IO.File]::Copy($f.FullName,(Join-Path $peer $f.Name),$false)}}
}}
exit $code
'''
    request = dict(protocolVersion=1, requestId=str(uuid.uuid4()), projectId=project['id'],
                   idempotencyKey='desktop-native-' + run, timeoutMs=1800000,
                   command=dict(kind='direct', executable='pwsh.exe',
                                arguments=['-NoProfile', '-NonInteractive', '-Command', script], workingDirectory='.'))
    envelope = dict(requestContractVersion=2, context=info['fencedRequests']['context'], request=dict(method='submit', request=request))
    save(local / 'request.json', envelope)
    meta = dict(schemaVersion=1, taskId=None, source=source, controllerConfig=str(cfg_path),
                reportDirectory=str(report), windowsWorkDirectory=str(work), availableBytesBefore=free,
                harnessScriptSha256=harness_sha, lateExit=args.late_exit,
                lostReservationAck=args.lose_reservation_ack)
    save(local / 'run-info.json', meta)
    print('GUI gate: ordinary worker/controller stay running; separate automatic windows, do not touch. ' + str(local / 'run-info.json'), flush=True)
    reply = common.submit_fenced(rpc, ep, envelope)
    save(local / 'acceptance.json', reply)
    if (reply.get('outcome') != 'responded' or reply.get('context') != envelope['context']
            or reply.get('response', {}).get('kind') != 'task'):
        raise ValueError('Acceptance unconfirmed; reconcile original saved request, never resubmit')
    meta['taskId'] = reply['response']['task']['taskId']
    save(local / 'accepted-run-info.json', meta)
    observe(local / 'accepted-run-info.json')


if __name__ == '__main__':
    main()
