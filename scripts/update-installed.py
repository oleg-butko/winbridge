#!/usr/bin/env python3
"""Prepare, start once, and resume observation of a Standard Windows update."""
import argparse
import fcntl
import hashlib
import importlib.util
import json
import os
from pathlib import Path, PureWindowsPath
import re
import shutil
import sys
import time
from typing import NamedTuple
import uuid

ROOT = Path(__file__).resolve().parents[1]
MARKER = 'WINBRIDGE_OPERATOR_RESULT='
PROGRESS_MARKER = b'WINBRIDGE_OPERATOR_PROGRESS='
ACTIVE = {'accepted', 'queued', 'running', 'cancel_requested'}
TEST_BUILD_RUNTIME = r'K:\_proj-26\winbridge\runtime-test-205'
WORKING_RUNTIME = r'K:\_proj-26\winbridge\runtime'
DEFAULT_IDLE_SECONDS = 600
DEFAULT_OPERATION_SECONDS = 1800
RECOVERY_STAGES = ('inspecting', 'archiving', 'releasing', 'rolling-back', 'starting-worker',
                   'checking-history', 'returning-desktop')


def load(name, filename):
    spec = importlib.util.spec_from_file_location(name, ROOT / 'scripts' / filename)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


cycle = load('installed_cycle', 'installed_cycle.py')


def save(path, value):
    """Atomic local checkpoint; the outer flock excludes concurrent operators."""
    temporary = path.with_suffix('.tmp')
    with temporary.open('w') as stream:
        json.dump(value, stream, indent=2, ensure_ascii=False)
        stream.flush()
        os.fsync(stream.fileno())
    os.replace(temporary, path)
    descriptor = os.open(path.parent, os.O_RDONLY | os.O_DIRECTORY)
    try:
        os.fsync(descriptor)
    finally:
        os.close(descriptor)


def windows_path(value):
    path = PureWindowsPath(value)
    if not path.is_absolute() or len(path.drive) != 2 or '..' in path.parts:
        raise ValueError('Expected an absolute Windows drive path without traversal')
    for part in path.parts[1:]:
        if (re.search(r'[<>:"|?*\x00-\x1f]', part) or part.endswith((' ', '.')) or
                re.fullmatch(r'(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])(?:\..*)?', part, re.IGNORECASE)):
            raise ValueError('Invalid or reserved Windows path component')
    return path


def result_from_output(output):
    records = [json.loads(line[len(MARKER):]) for line in output.splitlines() if line.startswith(MARKER)]
    if len(records) != 1:
        raise ValueError('Task did not return exactly one operator receipt')
    return records[0]


def inspection_reason(probe, *, history_error=None):
    if probe.get('partialInspection'):
        return 'Supervisor exited during replacement. Native inspection confirmed the interrupted layout'
    if history_error or probe.get('historyError'):
        return history_error or probe['historyError']
    if (probe.get('tray') or {}).get('error'):
        return probe['tray']['error']
    coordinator_error = (probe.get('coordinatorObservation') or {}).get('error')
    if coordinator_error:
        return coordinator_error
    status = probe['status']
    operation = status.get('operation') or {}
    reason = operation.get('error') or status.get('error')
    start = probe.get('startResult') or {}
    if not reason:
        output = start.get('output', '')
        try:
            reason = json.loads(output).get('error') if output else None
        except (ValueError, AttributeError):
            reason = output[:2000]
    root_reason = observed_root(probe).get('reason')
    if root_reason and probe.get('journalObservation'):
        return root_reason
    stderr = start.get('stderr', '')[-2000:] if start.get('exitCode', 0) else ''
    return reason or root_reason or stderr or 'Inspect the saved native receipts'


def observed_root(probe):
    operation = (probe.get('status') or {}).get('operation') or {}
    return operation.get('update') or (probe.get('journalObservation') or {}).get('update') or {}


ACTIVATION_STAGES = ('controller-issued', 'controller-confirmed', 'lifetime-issued', 'lifetime-confirmed')


def activation_stage(probe):
    journal = probe.get('journalObservation') or {}
    stage = journal.get('activationProgress')
    if stage is None:
        return None  # Older observers report only the root.
    root = journal.get('update') or {}
    if (stage not in ACTIVATION_STAGES or journal.get('readOnly') is not True
            or root.get('phase') != 'awaiting_controller' or not root.get('updateId')
            or type(root.get('revision')) is not int or root['revision'] < 0
            or (journal.get('info') or {}).get('activeUpdateId') != root['updateId']
            or (probe.get('status') or {}).get('operation')):
        raise ValueError('Activation progress differs from the active journal root')
    return stage


def observed_stage(operation, probe):
    if probe.get('journalObservation'):
        return activation_stage(probe)
    if (probe.get('tray') or {}).get('pending'):
        return 'waiting-for-desktop-tray'
    return (operation.get('coordinator') or {}).get('stage')


class ProgressWindow:
    """Count only transitions of the original update, never polling or reconnects."""
    def __init__(self, seconds):
        self.seconds = seconds
        self.until = time.monotonic() + seconds
        self.phase = None
        self.revision = None
        self.stages = set()
        self.management_rank = 0
        self.activation_rank = 0

    # Managed workers build a fresh updater after starting_supervisor.
    bootstrap = ('admitting', 'starting_supervisor', 'building_fresh_updater')

    def observe_commit_line(self, line, state):
        """A complete stdout record can refresh the wait, never confirm success."""
        if not line.startswith(PROGRESS_MARKER) or self.phase == 'committed':
            return False
        try:
            root = json.loads(line[len(PROGRESS_MARKER):])
        except (ValueError, RecursionError):
            return False
        if (not isinstance(root, dict) or not state.get('updateId')
                or root.get('updateId') != state['updateId'] or root.get('phase') != 'committed'
                or root.get('request') != state['prepared']['request']['request']
                or type(root.get('revision')) is not int or type(self.revision) is not int
                or root['revision'] <= self.revision or time.monotonic() >= self.until):
            return False
        return self.observe({'status': {'operation': {'update': root}}})

    def observe_bootstrap(self, status, key):
        op = status.get('operation') or {}
        phase = op.get('phase')
        if (self.phase or status.get('error') or not key or op.get('key') != key
                or op.get('update') or phase not in self.bootstrap):
            return False
        rank = self.bootstrap.index(phase) + 1
        if rank <= self.management_rank:
            return False
        self.management_rank = rank
        self.until = time.monotonic() + self.seconds
        return True

    def observe(self, probe):
        root = observed_root(probe)
        phase, revision = root.get('phase'), root.get('revision')
        if not phase:
            return False
        if self.revision is not None and (revision is None or revision < self.revision):
            return False
        op = (probe.get('status') or {}).get('operation') or {}
        stage = observed_stage(op, probe)
        # A later durable checkpoint can arrive before an earlier probe.
        # Only advance the high-water mark, even across missing/stale replies.
        if probe.get('journalObservation') and stage:
            activation_rank = ACTIVATION_STAGES.index(stage) + 1
            if time.monotonic() >= self.until:
                return False
            if self.phase is not None and revision == self.revision and (
                    phase != self.phase or activation_rank <= self.activation_rank):
                return False
            self.activation_rank = max(self.activation_rank, activation_rank)
        # The worker can advance to Save/Exit without changing the root journal.
        # Historical replies, reconnects and regressions never advance this rank.
        phases = self.bootstrap + ('preparing_candidate', 'preparing_desktop', 'continuing')
        managed = op.get('phase')
        rank = phases.index(managed) + 1 if managed in phases else 0
        if self.phase is not None and revision == self.revision and (revision is not None or phase == self.phase):
            # A journal-only reply omits the stage. Returning to the same
            # management view, or alternating stale views, must not buy time.
            if phase != self.phase or (rank <= self.management_rank and (not stage or stage in self.stages)):
                return False
        else:
            self.stages.clear()
        if stage:
            self.stages.add(stage)
        self.management_rank = max(self.management_rank, rank)
        self.phase, self.revision = phase, revision
        self.until = time.monotonic() + self.seconds
        return True


def classify_journal(prepared, probe, known_update_id):
    journal = probe['journalObservation']
    root = journal.get('update') or {}
    request = prepared['request']['request']
    info = journal.get('info') or {}
    expected = request['expected']
    if (not known_update_id or journal.get('kind') != 'update_journal' or journal.get('readOnly') is not True or
            root.get('updateId') != known_update_id or root.get('request') != request or
            info.get('installationId') != expected['installationId'] or
            info.get('scopeSha256') != expected['scopeSha256'] or
            info.get('activeUpdateId') not in (None, known_update_id)):
        raise ValueError('Readonly journal request/update/installation identity changed')
    activation_stage(probe)
    coordinator = probe.get('coordinatorObservation') or {}
    if coordinator and coordinator.get('updateId') != known_update_id:
        raise ValueError('Coordinator diagnostic belongs to another update')
    if 'partialInspection' in probe:
        view = probe['partialInspection']
        if (not isinstance(view, dict) or view.get('kind') != 'partial_replacement_inspection'
                or view.get('schemaVersion') != 1 or view.get('readOnly') is not True
                or view.get('grantsAuthority') is not False or view.get('updateId') != known_update_id
                or view.get('key') != request['idempotencyKey'] or view.get('journal') != info
                or info.get('activeUpdateId') != known_update_id or root.get('phase') != 'replacing'
                or view.get('rootPhase') != 'replacing' or not root.get('revision')
                or view.get('rootRevision') != root['revision'] or not prepared.get('originalWorker')
                or view.get('originalWorker') != prepared['originalWorker']):
            raise ValueError('Partial inspection differs from the original active replacement')
        return 'needs-inspection', known_update_id
    if coordinator.get('phase') == 'indeterminate' and root.get('phase') != 'committed':
        return 'needs-inspection', known_update_id
    # A durable commit without the connected worker and keeper is incomplete.
    verdict = 'needs-inspection' if root.get('phase') in (
        'failed_before_cutover', 'manual_intervention', 'deferred') else 'waiting'
    return verdict, known_update_id


def cached_status(path):
    state = json.loads(path.read_text())
    probe = state.get('lastProbe') or {}
    observed = state.get('lastProbeAt')
    root = observed_root(probe)
    return {'cached': True, 'phase': state['phase'], 'updateId': state.get('updateId'),
            'rollbackStage': state.get('rollbackStage'),
            'rootPhase': root.get('phase'), 'revision': root.get('revision'),
            'stage': observed_stage((probe.get('status') or {}).get('operation') or {}, probe),
            'observationSource': 'journal' if probe.get('journalObservation') else 'management',
            'managementError': (probe.get('status') or {}).get('error'),
            'coordinatorError': (probe.get('coordinatorObservation') or {}).get('error'),
            'observedAt': observed, 'ageSeconds': round(max(0, time.time() - observed), 1) if observed else None,
            'lastObservationError': state.get('lastObservationError')}


def remember_inspection(state):
    # A later journal observation can settle the root after the original
    # supervisor has exited. Preserve the reason that prompted inspection.
    probe = state.get('lastProbe')
    if (state.get('phase') == 'needs-inspection' and 'firstInspection' not in state
            and probe and probe.get('status') is not None):
        state['firstInspection'] = dict(updateId=state.get('updateId'),
                                        observedAt=state.get('lastProbeAt'),
                                        reason=inspection_reason(probe))


def expired_v6_candidate(state):
    """Only select the inspection route. Windows independently verifies the deadline and exit."""
    params = state.get('parameters') or {}
    probe = state.get('lastProbe') or {}
    uid = state.get('updateId')
    journal = probe.get('journalObservation') or {}
    diagnostic = probe.get('coordinatorObservation') or {}
    return (params.get('expiredV6') is True and not params.get('partialReplacement')
            and state.get('phase') == 'needs-inspection' and bool(uid)
            and (journal.get('info') or {}).get('activeUpdateId') == uid
            and (journal.get('update') or {}).get('phase') == 'awaiting_controller'
            and diagnostic.get('phase') == 'indeterminate'
            and diagnostic.get('stage') == 'entering-resident-lifetime'
            and diagnostic.get('updateId') == uid
            and classify_journal(state['prepared'], probe, uid) == ('needs-inspection', uid))


def partial_candidate(state):
    """A recorded interruption can request inspection, never authorize a file move."""
    probe = state.get('lastProbe') or {}
    uid = state.get('updateId')
    journal = probe.get('journalObservation') or {}
    root = journal.get('update') or {}
    if (not uid or state.get('parameters', {}).get('expiredV6')
            or not state.get('parameters', {}).get('partialReplacement')
            or (journal.get('info') or {}).get('activeUpdateId') != uid or root.get('phase') != 'replacing'):
        return False
    verdict, _ = classify_journal(state['prepared'], probe, uid)
    if state.get('phase') == 'needs-inspection':
        return verdict == 'needs-inspection'
    return (state.get('phase') == 'indeterminate' and verdict == 'waiting'
            and root.get('revision') is not None
            and state.get('stalledReplacement') == [uid, root['revision']])


def test_release(dispatch):
    return dispatch.get('recoverCreation') or dispatch.get('recoverPartial') or dispatch.get('recoverV6')


def creation_failure_candidate(state):
    if any(state.get('parameters', {}).get(k) for k in ('partialReplacement', 'expiredV6')):
        return False
    # The launcher must prove terminal creation failure.
    probe = state.get('lastProbe') or {}
    uid = state.get('updateId')
    diagnostic = probe.get('coordinatorObservation') or {}
    journal = probe.get('journalObservation') or {}
    return (state.get('phase') == 'needs-inspection' and uid
            and (journal.get('info') or {}).get('activeUpdateId') == uid
            and (journal.get('update') or {}).get('phase') == 'verifying_local'
            and diagnostic.get('phase') == 'indeterminate' and diagnostic.get('stage') == 'starting-worker'
            and classify_journal(state['prepared'], probe, uid) == ('needs-inspection', uid))


def confirmed_test_release(state, result):
    dispatch = state['rollbackDispatch']
    params = state.get('parameters') or {}
    prepared = state.get('prepared') or {}
    before = prepared.get('creationDesktop') or {}
    partial = bool(dispatch.get('recoverPartial'))
    v6 = bool(dispatch.get('recoverV6'))
    if (partial != bool(params.get('partialReplacement')) or v6 != bool(params.get('expiredV6'))
            or sum((partial, v6, bool(dispatch.get('recoverCreation')))) != 1):
        return False
    if v6:
        prefix, archive = 'test-205-unfinalized-', result.get('v6Archive')
    elif partial:
        prefix, archive = 'test-205-partial-', result.get('partialArchive')
    else:
        prefix, archive = 'test-205-creation-failed-', result.get('creationArchive')
    desktop = result.get('desktop')
    uid = state['updateId']
    if (not isinstance(archive, dict) or not isinstance(archive.get('sha256'), str)
            or not isinstance(desktop, dict) or not isinstance(desktop.get('forms'), dict)):
        return False
    forms = (before.get('forms') or {}).get('formsSha256')
    expected = PureWindowsPath(TEST_BUILD_RUNTIME).parent / '.winbridge' / 'updater' / 'archives'
    return (params.get('runtimeDirectory') == TEST_BUILD_RUNTIME
            and params.get('creationRun') == prepared.get('creationRun') == dispatch.get('recoveredRun')
            and params.get('creationLauncherPid') == dispatch.get('launcherPid')
            and archive.get('updateId') == uid
            and archive.get('path') == str(expected / (prefix + uid))
            and re.fullmatch('[0-9a-f]{64}', archive['sha256']) is not None
            and desktop.get('kind') == 'desktop_state_observation'
            and desktop.get('ready') is True and desktop.get('loaded') is True
            and type(desktop.get('processId')) is int and desktop['processId'] > 0
            and desktop.get('birth') and desktop['birth'] != before.get('birth')
            and isinstance(forms, str) and re.fullmatch('[0-9a-f]{64}', forms) is not None
            and desktop['forms'].get('formsSha256') == forms)


def confirmed_handoff(state, result):
    dispatch = state.get('rollbackDispatch') or {}
    run = dispatch.get('recoveredRun')
    handoff = result.get('handoff')
    if test_release(dispatch) and (run is None or not confirmed_test_release(state, result)):
        return False
    if run is None:
        return handoff is None
    prepared = state.get('prepared') or {}
    before = prepared.get('before') or {}
    context = (before.get('fencedRequests') or {}).get('context')
    native = result.get('rollback') or {}
    process = result.get('process') or {}
    if not isinstance(process, dict) or not isinstance(native, dict):
        return False
    pid = process.get('processId')
    history = result.get('history')
    expected_kind = 'standard_rollback_finished'
    if dispatch.get('recoverV6'):
        expected_kind = 'unfinalized_standard_rollback_finished'
        try:
            writer = native['retainedWriter']
            binding = writer['command']['binding']
            recovered = result['v6Archive']['expiredV6']
            if (writer['state']['phase'] != 'confirmed' or binding['updateId'] != state['updateId']
                    or binding['physical']['process'] != recovered['receiver']
                    or type(recovered['deadlineAtMs']) is not int or type(recovered['updatedAtMs']) is not int
                    or not 0 < recovered['deadlineAtMs'] <= recovered['updatedAtMs']):
                return False
        except (KeyError, TypeError):
            return False
    return (type(run) is int and 0 < run < 2147483647
            and native.get('kind') == expected_kind and native.get('updateId') == state.get('updateId')
            and native.get('workerLeaseReleased') is True and native.get('workerStarted') is False
            and isinstance(context, dict) and context.get('instanceId') and context.get('journalIncarnation')
            and result.get('context') == context and result.get('generation') != before.get('generation')
            and type(pid) is int and pid > 0 and process.get('birth') and result.get('generation')
            and type(dispatch.get('launcherPid')) is int and dispatch['launcherPid'] > 0
            and handoff == dict(slot='205', launcherPid=dispatch['launcherPid'], recoveredRun=run,
                                nextRun=run + 1, updateId=state['updateId'], workerPid=pid)
            and valid_history(history) and history == prepared.get('history'))


def supervisor_identity(state, verdict):
    """Report only a measured keeper image bound to the successful probe."""
    probe = state.get('lastProbe') or {}
    if verdict != 'succeeded' or state['phase'] != 'succeeded' or 'supervisorImage' not in probe:
        return None, 'unknown'
    image = probe['supervisorImage']
    if image is None:
        return None, 'unavailable'
    try:
        view = probe['supervisor']
        record = view['record']
        spec = record['spec']
        build = image['build']
        uid = state['updateId']
        runtime = state['parameters']['runtimeDirectory']
        path = str(PureWindowsPath(runtime) / 'update' / uid / 'supervisor' / 'winbridge-update.exe')
        process = record['process']
        same_attempt = (
            image['updateId'] == spec['updateId'] == uid == str(uuid.UUID(uid))
            and image['launchId'] == spec['launchId'] == str(uuid.UUID(spec['launchId']))
            and spec['worker']['generation'] == state['prepared']['before']['generation']
        )
        same_keeper = (
            view['physicalObservation'] == 'alive' and record['phase'] == 'keeper'
            and image['process'] == process and type(process['processId']) is int and process['processId'] > 0
            and re.fullmatch('[1-9][0-9]*', process['birth'])
            and spec['imagePath'].lower() in (path.lower(), '\\\\?\\' + path.lower())
            and re.fullmatch('[a-f0-9]{64}', image['imageSha256'])
            and image['imageSha256'] == spec['imageSha256']
        )
        # A cold worker can launch the previous build. Never infer it from the target.
        known_build = (
            build['sourceDirty'] is False and re.fullmatch('[a-f0-9]{40}', build['sourceCommit'])
            and re.fullmatch('[a-f0-9]{64}', build['sourceManifestSha256'])
            and re.fullmatch('[a-f0-9]{64}', build['buildId'])
            and build in (probe['info']['build'], state['prepared']['before'].get('build'))
        )
        if same_attempt and same_keeper and known_build:
            return build['sourceCommit'], 'verified'
    except (KeyError, TypeError, ValueError, AttributeError):
        pass
    return None, 'inconsistent'


def attempt_report(state):
    """Summarize one atomic checkpoint. Never contact the runner or issue a command."""
    prepared = state.get('prepared') or {}
    request = (prepared.get('request') or {}).get('request') or {}
    source = request.get('source') or (state.get('parameters') or {}).get('source') or {}
    probe = state.get('lastProbe') or {}
    root = observed_root(probe)
    info = probe.get('info') or {}
    update_id = state.get('updateId')
    phase = state['phase']
    verdict = None
    error = state.get('lastObservationError')
    if prepared and probe:
        try:
            verdict, observed_id, history_error = decide_probe(prepared, probe, update_id)
            if (verdict == 'succeeded' and (state.get('parameters') or {}).get('verifyHistory')
                    and not valid_history(prepared.get('history'))):
                raise ValueError('Missing original history evidence')
            if verdict == 'succeeded' and (not update_id or update_id != observed_id):
                raise ValueError('Missing original update ID')
            if verdict == 'needs-inspection':
                error = inspection_reason(probe, history_error=history_error)
        except (KeyError, TypeError, AttributeError, ValueError) as exc:
            verdict, error = 'needs-inspection', 'Invalid update evidence: ' + str(exc)
    if phase == 'succeeded' and verdict != 'succeeded':
        phase = 'needs-inspection'
        error = error or 'Saved success lacks complete confirmation'
    first = state.get('firstInspection') or {}
    rollback = (state.get('rollbackDispatch') or {}).get('request') or {}
    response = state.get('rollbackResponse') or {}
    operation = (response.get('reply') or {}).get('operation') or {}
    if phase == 'rollback-needs-inspection':
        error = response.get('error') or operation.get('error') or 'Inspect the original rollback receipt'
    restored = state.get('rollbackResult') or {}
    if phase == 'rolled-back' and (not rollback.get('operationId')
                                   or operation.get('operationId') != rollback['operationId']
                                   or operation.get('phase') != 'exited' or operation.get('exitCode') != 0
                                   or not update_id or restored.get('updateId') != update_id
                                   or restored.get('kind') != 'installed_rollback_verified'
                                   or not confirmed_handoff(state, restored)):
        phase, error = 'rollback-needs-inspection', 'Missing original rollback evidence'
    recovery = state.get('testBuildRecovery')
    if phase == 'build-failed-recovered':
        if not confirmed_test_recovery(prepared, update_id, recovery):
            phase, error = 'needs-inspection', 'Missing TEST recovery evidence'
        else:
            root = dict(phase=recovery['rootPhase'], revision=recovery['revision'])
    history = prepared.get('history')
    matched = valid_history(history) and history == probe.get('history')
    tray = probe.get('tray') or {}
    original = ((prepared.get('before') or {}).get('build') or {}).get('sourceCommit')
    # The native rollback verifies the restored image against the pinned
    # predecessor. observedCommit belongs to the update probe, before rollback.
    returned = phase == 'rolled-back' and restored.get('handoff')
    recovery_stage = 'verified' if returned and test_release(state.get('rollbackDispatch') or {}) else state.get('rollbackStage')
    if recovery_stage == 'verified' and not returned:
        recovery_stage = None
    supervisor_commit, supervisor_status = supervisor_identity(state, verdict)
    return {
        'schemaVersion': 1, 'cached': True, 'observedAt': state.get('lastProbeAt'),
        'cycle': cycle.summary(state, phase),
        'phase': phase, 'updateId': update_id, 'key': request.get('idempotencyKey'),
        'startTasks': [t.get('taskId') for t in state.get('tasks', []) if t['action'] == 'Start'],
        'originalCommit': original,
        'restoredCommit': original if returned else None,
        'targetCommit': source.get('sourceCommit'),
        'supervisorCommit': supervisor_commit, 'supervisorBuildStatus': supervisor_status,
        'observedCommit': (info.get('build') or {}).get('sourceCommit'),
        'rootPhase': root.get('phase'), 'revision': root.get('revision'),
        'lastProbeVerdict': verdict, 'error': error,
        'firstInspectionReason': first.get('reason') if first.get('updateId') == update_id else None,
        'rollbackOperation': rollback.get('operationId'),
        'rollbackStage': recovery_stage,
        'v6Archive': restored.get('v6Archive') if phase == 'rolled-back' else None,
        'partialArchive': restored.get('partialArchive') if phase == 'rolled-back' else None,
        'creationArchive': restored.get('creationArchive') if phase == 'rolled-back' else None,
        'rollbackDesktop': restored.get('desktop') if phase == 'rolled-back' else None,
        'rollbackHandoff': restored.get('handoff') if phase == 'rolled-back' else None,
        'rollbackHelper': restored.get('helperArchive') if phase == 'rolled-back' else None,
        'testBuildRecovery': state.get('testBuildRecovery'),
        'recoveryObservedAt': state.get('recoveryObservedAt'),
        'taskSnapshotSha256': (prepared.get('taskCheckpoint') or {}).get('sha256'),
        'verifiedHistory': {k: history[k] for k in ('tasks', 'events', 'chunks', 'outputBytes', 'sha256')}
                           if (matched and verdict == 'succeeded') or returned else None,
        'trayFormsSha256': (tray.get('forms') or {}).get('formsSha256')
                           if prepared.get('expectTray') and verdict == 'succeeded' else None,
    }


def valid_history(value):
    return (isinstance(value, dict) and isinstance(value.get('sha256'), str)
            and re.fullmatch('[0-9a-f]{64}', value['sha256']) is not None
            and all(type(value.get(k)) is int and value[k] >= 0
                    for k in ('through', 'tasks', 'events', 'chunks', 'outputBytes')))


class ProbeDecision(NamedTuple):
    verdict: str
    update_id: str | None
    history_error: str | None = None


def classify(prepared, probe, known_update_id=None):
    """Preserve the operator's two-field result and diagnostic on a live probe."""
    decision = decide_probe(prepared, probe, known_update_id)
    if decision.history_error:
        probe['historyError'] = decision.history_error
    return decision.verdict, decision.update_id


def decide_probe(prepared, probe, known_update_id=None) -> ProbeDecision:
    """Read-only verdict; neither a task ACK nor root commit alone is success."""
    request = prepared['request']['request']
    status = probe['status']
    if status.get('error'):
        if probe.get('journalObservation'):
            return ProbeDecision(*classify_journal(prepared, probe, known_update_id))
        return ProbeDecision('waiting', None)
    op = status.get('operation')
    if not op:
        refused = (probe.get('startResult') or {}).get('exitCode', 0) != 0
        return ProbeDecision('needs-inspection' if refused else 'waiting', None)
    if op['key'] != request['idempotencyKey']:
        raise ValueError('Different managed key returned')
    root = op.get('update')
    if not root:
        unresolved = op['phase'] in ('indeterminate', 'aborted')
        return ProbeDecision('needs-inspection' if unresolved else 'waiting', None)
    if root['request'] != request or (known_update_id and root['updateId'] != known_update_id):
        raise ValueError('Root request/update identity changed')
    update_id = root['updateId']
    if op['phase'] in ('indeterminate', 'aborted') or root['phase'] in ('failed_before_cutover', 'manual_intervention', 'deferred'):
        return ProbeDecision('needs-inspection', update_id)
    if root['phase'] != 'committed':
        return ProbeDecision('waiting', update_id)
    before = prepared['before']
    info = probe['info']
    worker = status['worker']
    projection = probe.get('projection') or {}
    runtime = probe.get('runtime') or {}
    supervisor = probe.get('supervisor') or {}
    target = request['source']['sourceCommit']
    context = before['fencedRequests']['context']
    if (info['fencedRequests']['context'] != context or
            info['instanceId'] != before['instanceId'] or info['nodeId'] != before['nodeId']):
        raise ValueError('Replacement worker differs from the original installation/context')
    if info['generation'] == before['generation']:
        return ProbeDecision('waiting', update_id)
    if (worker['generation'] != info['generation'] or
            worker['configSha256'] != request['expected']['workerConfigSha256'] or
            info['build']['sourceCommit'] != target or worker['build']['sourceCommit'] != target):
        return ProbeDecision('waiting', update_id)
    if any(build.get('sourceManifestSha256') != request['source']['manifestSha256'] for build in (
            info['build'], worker['build'], runtime.get('identity', {}).get('descriptor', {}).get('build', {}))):
        return ProbeDecision('waiting', update_id)
    if (projection.get('updateId') != update_id or projection.get('state') != 'worker_confirmed' or
            projection.get('targetSourceCommit') != target or
            runtime.get('identity', {}).get('descriptor', {}).get('build', {}).get('sourceCommit') != target):
        return ProbeDecision('waiting', update_id)
    record = supervisor.get('record') or {}
    journal = supervisor.get('journal') or {}
    if (record.get('phase') != 'keeper' or record.get('spec', {}).get('updateId') != update_id or
            record.get('spec', {}).get('worker', {}).get('process') != prepared['originalWorker'] or
            supervisor.get('update', {}).get('updateId') != update_id or
            supervisor.get('update', {}).get('phase') != 'committed' or
            journal.get('activeUpdateId') or
            journal.get('installationId') != request['expected']['installationId']):
        return ProbeDecision('waiting', update_id)
    if (info['controllerConnection']['state'] != 'connected' or info.get('maintenanceError') or
            info.get('journalRecoveryRequired') or info.get('maintenanceAvailable') is not True):
        return ProbeDecision('waiting', update_id)
    if 'history' in prepared:
        if not valid_history(probe.get('history')) or probe['history'] != prepared['history']:
            return ProbeDecision('needs-inspection', update_id,
                                 'Previous tasks, events or output differ or could not be confirmed')
    if prepared.get('expectTray'):
        tray = probe.get('tray') or {}
        if tray.get('error'):
            return ProbeDecision('needs-inspection', update_id)
        if (tray.get('kind') != 'desktop_state_observation' or tray.get('trayUpdateId') != update_id
                or tray.get('loaded') is not True or tray.get('ready') is not True
                or not tray.get('processId') or not tray.get('birth') or not tray.get('session')):
            return ProbeDecision('waiting', update_id)
    return ProbeDecision('succeeded', update_id)


def confirmed_test_recovery(prepared, uid, result):
    return (bool(uid) and isinstance(result, dict) and result.get('kind') == 'test_build_failure_recovered'
            and result.get('updateId') == uid and result.get('rootPhase') == 'failed_before_cutover'
            and type(result.get('revision')) is int and result['revision'] > 0
            and type(result.get('exitCode')) is int and result['exitCode'] != 0
            and result.get('job') == 'empty' and bool(result.get('buildAttempt'))
            and result.get('generation') == prepared['before']['generation']
            and valid_history(result.get('history')) and result['history'] == prepared['history']
            and result.get('sourceManifestSha256') == prepared['request']['request']['expected']['baselineManifestSha256'])


def require_test_recovery(state, *, build=False):
    p = state['parameters']
    prepared = state['prepared']
    if (p['runtimeDirectory'] != TEST_BUILD_RUNTIME
            or not p.get('verifyHistory') or not valid_history(prepared.get('history'))
            or not prepared.get('taskCheckpoint') or not prepared.get('rollbackCheckpoint')
            or state['runnerContext'] == prepared['before']['fencedRequests']['context']
            or state['phase'] != 'prepared' or state.get('updateId')
            or (build and 'recover-test-build.ps1' not in state['files'])):
        raise ValueError('Fresh TEST-205 preparation with checkpoints and an independent runner required')
    if p.get('creationRun') is not None and (
            prepared.get('creationRun') != p['creationRun'] or not prepared.get('creationDesktop')
            or not {'test-creation-recovery.ps1', 'archive-test-creation.py'}.issubset(state['files'])):
        raise ValueError('Missing the original TEST-205 launcher run or Desktop evidence')


class Operator:
    def __init__(self, path):
        self.path = path
        self.state = json.loads(path.read_text())
        self.native = load('installed_operator_rpc', 'validate-workflow-native.py')
        self.common = load('installed_operator_submit', 'run-update-service-main-native.py')

    def checkpoint(self):
        save(self.path, self.state)

    def call(self, request):
        return self.native.call(self.state['endpoint'], request)

    def runner_info(self):
        info = self.call({'method': 'info'})['info']
        if info['fencedRequests']['context'] != self.state['runnerContext']:
            raise ValueError('Runner journal/instance changed; no action submitted')
        return info

    def task_script(self, action, recovered_run=None, recover_test=False):
        ps = self.native.ps_string
        stage = PureWindowsPath(self.state['stage'])
        lines = ["$ErrorActionPreference='Stop';$ProgressPreference='SilentlyContinue'"]
        if action == 'Prepare':
            # Reuse the established path checks before writing a new staging directory.
            helper = self.state['files']['session-runtime.ps1']
            lines += [f"$helper={ps(helper['peer'])}",
                      f"if((Get-FileHash -LiteralPath $helper -Algorithm SHA256).Hash.ToLowerInvariant() -cne {ps(helper['sha256'])}){{throw 'Session helper changed'}}",
                      '. $helper', f'Assert-SessionDirectory {ps(str(stage))}',
                      f"if(Test-Path -LiteralPath {ps(str(stage))}){{throw 'Existing staging preserved; no preparation replay'}}",
                      f'[void][IO.Directory]::CreateDirectory({ps(str(stage))})']
            for name, pin in self.state['files'].items():
                lines += [f'[IO.File]::Copy({ps(pin["peer"])},{ps(str(stage / name))},$false)']
        for name, pin in self.state['files'].items():
            lines += [f"if((Get-FileHash -LiteralPath {ps(str(stage / name))} -Algorithm SHA256).Hash.ToLowerInvariant() -cne {ps(pin['sha256'])}){{throw 'Staged operator input changed'}}"]
        if action in ('TrackSuccessor', 'RotateArchives'):
            uid = uuid.UUID(self.state['updateId'])
            generation = uuid.UUID(self.state['cycle']['generation'])
            script = ('finish-test-cycle.ps1' if 'finish-test-cycle.ps1' in self.state['files']
                      else 'finish-installed-cycle.ps1')
            if script not in self.state['files']:
                raise ValueError('Missing pinned cycle script')
            lines += [f"& {ps(str(stage / script))} -Action {action} "
                      f"-UpdateId {uid} -Generation {generation}"]
            return '\n'.join(lines)
        extra = ''
        if action == 'Probe' and self.state.get('journalProbeVersion') == 1 and self.state.get('updateId'):
            extra = f" -ExpectedUpdateId {ps(self.state['updateId'])}"
        if action in ('Rollback', 'RecoverTestBuild'):
            extra = (f" -ExpectedUpdateId {ps(self.state['updateId'])}"
                     f" -ExpectedRequestSha256 {ps(self.state['prepared']['requestSha256'])}")
        if recovered_run is not None:
            extra += f' -RecoveredRun {recovered_run}'
        if recover_test:
            params = self.state['parameters']
            extra += (' -RecoverV6' if params.get('expiredV6') else
                      ' -RecoverPartial' if params.get('partialReplacement') else ' -RecoverCreation')
        lines += [f"& {ps(str(stage / 'installed-update-action.ps1'))} -Action {ps(action)} -ParametersPath {ps(str(stage / 'parameters.json'))}{extra}"]
        return '\n'.join(lines)

    def submit(self, action, *, retry_of=None):
        if action == 'Fixture':
            task = dict(protocolVersion=1, requestId=str(uuid.uuid4()), projectId='fixture',
                        idempotencyKey='installed-fixture-' + str(uuid.uuid4()), timeoutMs=60000,
                        command=dict(kind='recipe', recipeId='fixture-success', arguments=[]))
            return self.issue(action, task, self.state['cycleEndpoint'],
                              self.state['prepared']['before']['fencedRequests']['context'])
        info = self.runner_info()
        if (action in ('Prepare', 'Start', 'RecoverTestBuild', 'TrackSuccessor', 'RotateArchives')
                and (info.get('maintenanceError') or info.get('journalRecoveryRequired'))):
            raise ValueError('Runner requires recovery; no mutation submitted')
        task = {'protocolVersion': 1, 'requestId': str(uuid.uuid4()),
                'projectId': self.state['project'], 'idempotencyKey': 'installed-operator-' + str(uuid.uuid4()),
                # Include staging and process startup around the 240s management Start.
                'timeoutMs': 600000 if action == 'RecoverTestBuild' else (360000 if action in ('Prepare', 'Start', 'Probe') else 120000),
                'command': {'kind': 'direct', 'executable': 'pwsh.exe',
                            'arguments': ['-NoProfile', '-NonInteractive', '-Command', self.task_script(action)],
                            'workingDirectory': '.'}}
        if action in ('TrackSuccessor', 'RotateArchives'):
            task['timeoutMs'] = 600000
        if retry_of is not None:
            if action != 'RotateArchives':
                raise ValueError('Only rotation supports a new attempt')
            return self.issue(action, task, self.state['endpoint'], self.state['runnerContext'], retry_of=retry_of)
        return self.issue(action, task, self.state['endpoint'], self.state['runnerContext'])

    def issue(self, action, task, endpoint, context, *, retry_of=None):
        envelope = {'requestContractVersion': 2, 'context': context,
                    'request': {'method': 'submit', 'request': task}}
        entry = {'action': action, 'request': envelope, 'issuedAt': time.time(), 'taskId': None}
        if retry_of is not None:
            entry['retryOf'] = retry_of
        self.state['tasks'].append(entry)
        # Persist before crossing IPC. A lost Start acknowledgement must never permit replay.
        self.checkpoint()
        reply = self.common.submit_fenced(self.native, endpoint, envelope)
        entry['acceptance'] = reply
        response = reply.get('response')
        response = response if isinstance(response, dict) else {}
        accepted = response.get('task')
        # Publish a verified ACK and its ID in the same atomic checkpoint.
        # Otherwise a restart can strand a cycle task between these writes.
        if (reply.get('outcome') != 'responded' or reply.get('context') != envelope['context']
                or response.get('kind') != 'task' or not isinstance(accepted, dict)
                or not isinstance(accepted.get('taskId'), str) or not accepted['taskId'].strip()
                or accepted.get('submission') != task):
            self.checkpoint()
            detail = response.get('message') or ('task receipt mismatch' if reply.get('outcome') == 'responded'
                                                 else reply.get('outcome'))
            raise RuntimeError(f'{action} acceptance unknown/rejected: {detail}. Preserve {self.path}; do not replay Start.')
        entry['taskId'] = accepted['taskId']
        self.checkpoint()
        return entry

    def await_task(self, entry, deadline, *, window=None):
        if not entry.get('taskId'):
            raise RuntimeError('Task acceptance unknown; observe the same update key instead of resubmitting')
        cursor, output = 0, bytearray()
        fixture = entry['action'] == 'Fixture'
        streams = {'stdout': bytearray(), 'stderr': bytearray()}
        call = (lambda q: self.native.call(self.state['cycleEndpoint'], q)) if fixture else self.call
        while time.monotonic() < deadline and (window is None or time.monotonic() < window.until):
            if fixture:
                if call({'method': 'info'})['info']['fencedRequests']['context'] != entry['request']['context']:
                    raise ValueError('TEST task context changed')
            else:
                self.runner_info()
            task = call({'method': 'get_task', 'taskId': entry['taskId']})['task']
            while True:
                chunks = call({'method': 'read_output', 'taskId': entry['taskId'], 'afterSequence': cursor})['chunks']
                if not chunks:
                    break
                for chunk in chunks:
                    if fixture:
                        if chunk['stream'] not in streams or chunk['sequence'] <= cursor:
                            raise ValueError('Unexpected fixture output chunk')
                        streams[chunk['stream']].extend(chunk['bytes'])
                    cursor = chunk['sequence']
                    if window is not None and chunk.get('stream') == 'stdout':
                        streams['stdout'].extend(chunk['bytes'])
                    output.extend(chunk['bytes'])
                    if len(output) > 4 * 1024 * 1024:
                        raise ValueError('Operator output exceeds 4 MiB')
            if window is not None and b'\n' in streams['stdout']:
                if (entry['action'] != 'Probe' or task['taskId'] != entry['taskId']
                        or task['submission'] != entry['request']['request']['request']):
                    raise ValueError('Unexpected observation task identity')
                *lines, streams['stdout'] = streams['stdout'].split(b'\n')
                for line in lines:
                    if window.observe_commit_line(line, self.state):
                        print(json.dumps({'phase': [None, 'committed', 'waiting'], 'stage': 'checking-installation',
                                          'updateId': self.state['updateId'], 'revision': window.revision,
                                          'idleSecondsRemaining': window.seconds}), flush=True)
            if task['status'] not in ACTIVE:
                entry['terminal'] = task
                self.checkpoint()
                text = output.decode('utf-8', errors='replace')
                if task['status'] != 'succeeded' or task.get('exitCode') != 0:
                    raise RuntimeError(f"{entry['action']} task {task['status']}: {text[-4000:]}")
                if entry['action'] in ('Fixture', 'TrackSuccessor', 'RotateArchives'):
                    if task['taskId'] != entry['taskId'] or task['submission'] != entry['request']['request']['request']:
                        raise ValueError('Unexpected cycle task identity')
                if fixture:
                    return cycle.fixture_receipt(task, streams)
                return result_from_output(text)
            time.sleep(2)
        raise TimeoutError('Task still unconfirmed; its task ID and context are saved')

    def prepare(self, deadline, allow_issue=False):
        if 'prepared' not in self.state:
            existing = next((t for t in self.state['tasks'] if t['action'] == 'Prepare'), None)
            if not existing and not allow_issue:
                raise ValueError('No preparation was issued; resume/status cannot initiate one')
            entry = existing or self.submit('Prepare')
            if entry.get('taskId'):
                prepared = self.await_task(entry, deadline)
            else:
                prepared = self.await_task(self.submit('ReadPrepared'), deadline)
            self.state['prepared'] = prepared
            self.state['phase'] = 'prepared'
            self.checkpoint()
        print('Prepared key: ' + self.state['prepared']['request']['request']['idempotencyKey'], flush=True)

    def start(self):
        if 'prepared' not in self.state:
            raise ValueError('Prepare must finish before Start')
        if (self.state.get('parameters', {}).get('verifyHistory') and
                not valid_history(self.state['prepared'].get('history'))):
            raise ValueError('Missing original history evidence. No Start issued')
        if any(t['action'] == 'Start' for t in self.state['tasks']):
            raise ValueError('Start was already issued or its acceptance is unknown; use resume')
        if self.state.get('cycleEndpoint'):
            before = self.state['prepared']['before']
            cycle.target_info(self, before['generation'], before['build']['sourceCommit'])
        self.state['phase'] = 'starting'
        self.checkpoint()
        # Do not wait for this task: on self-update the old runner can disappear.
        self.submit('Start')
        self.state['phase'] = 'observing'
        self.checkpoint()

    def recover_test_build(self, deadline):
        # Only a new, explicitly requested TEST run can enter this path.
        state = self.state
        prepared = state['prepared']
        probe = state['lastProbe']
        uid = state.get('updateId')
        op = probe['status'].get('operation') or {}
        if (not uid or state['phase'] != 'needs-inspection'
                or any(t['action'] == 'RecoverTestBuild' for t in state['tasks'])
                or classify(prepared, probe, uid) != ('needs-inspection', uid)
                or op.get('phase') != 'indeterminate' or op['update']['phase'] != 'building'
                or probe['status']['worker']['process'] != prepared['originalWorker']
                or probe['info']['generation'] != prepared['before']['generation']):
            raise ValueError('Not an unresolved original TEST build. Inspect the same attempt')
        print('Checking original TEST build receipt and Job before cancellation', flush=True)
        self.submit('RecoverTestBuild')
        self.observe_test_recovery(deadline)

    def observe_test_recovery(self, deadline):
        state = self.state
        attempts = [task for task in state['tasks'] if task['action'] == 'RecoverTestBuild']
        if len(attempts) != 1 or not attempts[0].get('taskId'):
            raise ValueError('TEST recovery acceptance unknown. Inspect original receipts without replay')
        result = self.await_task(attempts[0], deadline)
        if not confirmed_test_recovery(state['prepared'], state['updateId'], result):
            raise ValueError('TEST build recovery unconfirmed. Inspect original receipts')
        remember_inspection(state)
        state['phase'] = 'build-failed-recovered'
        state['testBuildRecovery'] = result
        state['recoveryObservedAt'] = time.time()
        self.checkpoint()
        print(json.dumps(result), flush=True)

    def recover_v6(self):
        run = self.state['parameters'].get('creationRun')
        if not run or not expired_v6_candidate(self.state):
            raise ValueError('Expected original TEST-205 lifetime failure and prepared V6 recovery')
        remember_inspection(self.state)
        self.rollback('205', run, recover_test=True)

    def recover_partial(self):
        run = self.state['parameters'].get('creationRun')
        if not run or not partial_candidate(self.state):
            raise ValueError('Expected prepared TEST-205 interruption during replacement')
        remember_inspection(self.state)
        self.rollback('205', run, recover_test=True)

    def recover_creation(self):
        state = self.state
        run = (state.get('parameters') or {}).get('creationRun')
        if not run or not creation_failure_candidate(state):
            raise ValueError('Expected original TEST-205 starting-worker failure and prepared recovery')
        remember_inspection(state)
        self.rollback('205', run, recover_test=True)

    def rollback(self, slot, recovered_run=None, recover_test=False):
        if recover_test and recovered_run is None:
            raise ValueError('TEST recovery requires the original TEST-205 launcher run')
        if 'rollbackDispatch' in self.state:
            if recovered_run is not None and self.state['rollbackDispatch'].get('recoveredRun') != recovered_run:
                raise ValueError('Cannot change the original rollback run')
            return
        prepared = self.state.get('prepared') or {}
        update_id = self.state.get('updateId')
        if (not update_id or not prepared.get('rollbackCheckpoint') or
                not any(task['action'] == 'Start' for task in self.state['tasks'])):
            raise ValueError('Rollback requires the observed original update and its prepared checkpoint')
        uuid.UUID(update_id)
        if not re.fullmatch(r'[0-9a-f]{64}', prepared.get('requestSha256', '')):
            raise ValueError('Rollback requires the pinned prepared request hash')
        if 'launcherDeliveryRoot' not in self.state:
            raise ValueError('This checkpoint was prepared before launcher rollback was available')
        if recovered_run is not None:
            params = self.state.get('parameters') or {}
            if (slot != '205' or type(recovered_run) is not int or not 0 < recovered_run < 2147483647
                    or params.get('runtimeDirectory') != TEST_BUILD_RUNTIME
                    or self.state.get('rollbackHandoffVersion') != 1 or not params.get('verifyHistory')
                    or not valid_history(prepared.get('history')) or not prepared.get('taskCheckpoint')):
                raise ValueError('Launcher handoff requires a prepared TEST-205 run with history')
        dispatch = self.launcher_package(slot, 'rollback', self.task_script('Rollback', recovered_run, recover_test))
        if recover_test:
            if (dispatch['launcherPid'] != params.get('creationLauncherPid')
                    or prepared.get('creationRun') != recovered_run or not prepared.get('creationDesktop')):
                raise ValueError('TEST launcher or Desktop preparation differs. No recovery issued')
            mode = ('recoverV6' if params.get('expiredV6') else
                    'recoverPartial' if params.get('partialReplacement') else 'recoverCreation')
            dispatch[mode] = True
        if recovered_run is not None:
            dispatch['recoveredRun'] = recovered_run
        self.state['rollbackDispatch'] = dispatch
        self.state['phase'] = 'rollback-pending'
        self.checkpoint()
        self.publish_package(dispatch)

    def launcher_package(self, slot, action, source):
        delivery = Path(self.state['launcherDeliveryRoot'])
        channel = delivery / ('launcher-control-' + slot)
        ready = json.loads((channel / 'ready.json').read_text(encoding='utf-8-sig'))
        if ready['schemaVersion'] != 1 or ready['slot'] != slot or ready['launcherPid'] <= 0:
            raise ValueError('Launcher identity differs from the selected slot')
        operation_id, request_id = (str(uuid.uuid4()) for _ in range(2))
        name = 'operator-' + action + '-' + operation_id
        package = delivery / name
        package.mkdir()
        script = source.encode('utf-8')
        (package / 'run.ps1').write_bytes(script)
        manifest = {'schemaVersion': 1, 'slot': slot, 'script': 'run.ps1', 'arguments': [],
                    'files': [{'path': 'run.ps1', 'sha256': hashlib.sha256(script).hexdigest()}]}
        package_bytes = json.dumps(manifest).encode('utf-8')
        (package / 'package.json').write_bytes(package_bytes)
        request = {'schemaVersion': 1, 'kind': 'run-package', 'requestId': request_id,
                   'sessionId': str(uuid.UUID(ready['sessionId'])), 'operationId': operation_id,
                   'sourceDirectory': name, 'stageName': name,
                   'manifestSha256': hashlib.sha256(package_bytes).hexdigest()}
        return {'channel': str(channel), 'request': request, 'launcherPid': ready['launcherPid']}

    @staticmethod
    def publish_package(dispatch):
        request = dispatch['request']
        save(Path(dispatch['channel']) / 'requests' / (request['requestId'] + '.json'), request)

    def launcher_probe(self, slot, update_id, deadline):
        """One journal read. Never occupy the only launcher slot waiting for a phase change."""
        state = self.state
        prepared = state.get('prepared') or {}
        if ('rollbackDispatch' in state or 'launcherDeliveryRoot' not in state
                or not any(t['action'] == 'Start' for t in state['tasks'])
                or state.get('updateId') not in (None, update_id)
                or str(uuid.UUID(update_id)) != update_id):
            raise ValueError('Expected the original Start and update ID before rollback')
        dispatch = state.get('launcherProbe')
        if not dispatch:
            digest = prepared.get('observerUpdaterSha256', '')
            if not re.fullmatch('[0-9a-f]{64}', digest):
                raise ValueError('Missing pinned updater observer')
            stage = windows_path(state['stage'])
            runtime = windows_path(state['parameters']['runtimeDirectory'])
            ps = self.native.ps_string
            helper = stage / 'session-runtime.ps1'
            helper_digest = state['files']['session-runtime.ps1']['sha256']
            if not re.fullmatch('[0-9a-f]{64}', helper_digest):
                raise ValueError('Missing pinned session helper')
            script = (f"$observer={ps(str(stage / 'observer-updater.exe'))}\n"
                      f"$runtime={ps(str(runtime))}\n"
                      f"$helper={ps(str(helper))}\n$helperDigest='{helper_digest}'\n"
                      f"$digest='{digest}'\n$updateId='{update_id}'\n"
                      + (ROOT / 'scripts/launcher-journal-probe.ps1').read_text())
            dispatch = self.launcher_package(slot, 'probe', script)
            dispatch['updateId'] = update_id
            state['launcherProbe'] = dispatch
            self.checkpoint()
            self.publish_package(dispatch)
        channel = Path(dispatch['channel'])
        if dispatch['updateId'] != update_id or channel.name != 'launcher-control-' + slot:
            raise ValueError('Observe the original probe on the same slot and update ID')
        original = dispatch['request']
        request = dispatch.get('observation') or original
        print('Launcher probe: ' + original['operationId'], flush=True)
        while time.monotonic() < deadline:
            path = channel / 'responses' / (request['requestId'] + '.json')
            response = {}
            op = {}
            if path.is_file():
                try:
                    response = json.loads(path.read_text(encoding='utf-8-sig'))
                except (FileNotFoundError, UnicodeDecodeError, json.JSONDecodeError):
                    # HGFS can briefly expose an incomplete receipt during refresh.
                    time.sleep(max(0, min(1, deadline - time.monotonic())))
                    continue
                if any(response.get(k) != request[k] for k in ('sessionId', 'requestId', 'operationId')):
                    raise ValueError('Journal probe reply belongs to another request')
                op = (response.get('reply') or {}).get('operation') or {}
                if op and (op.get('operationId') != original['operationId'] or
                           op.get('manifestSha256') != original['manifestSha256']):
                    raise ValueError('Journal probe operation or manifest changed')
                if op.get('phase') in ('exited', 'start_failed'):
                    if op['phase'] != 'exited' or op.get('exitCode') != 0:
                        state['lastLauncherProbe'] = state.pop('launcherProbe')
                        self.checkpoint()
                        raise RuntimeError('Journal probe failed: ' + response['output'].get('stderr.log', '')[-1000:])
                    probe = result_from_output(response['output']['stdout.log'])
                    verdict, _ = classify_journal(prepared, probe, update_id)
                    state['lastLauncherProbe'] = state.pop('launcherProbe')
                    remember_inspection(state)
                    state.update(updateId=update_id, lastProbe=probe, lastProbeAt=time.time())
                    state.pop('lastObservationError', None)
                    if state['phase'] not in ('succeeded', 'needs-inspection'):
                        state['phase'] = verdict
                    self.checkpoint()
                    print(json.dumps(cached_status(self.path), ensure_ascii=False), flush=True)
                    return
            # The client refreshes the same response until exit. Only a changed
            # session needs a new read-only query for the original operation.
            ready = json.loads((channel / 'ready.json').read_text(encoding='utf-8-sig'))
            if ready['slot'] != slot or ready['schemaVersion'] != 1 or ready['launcherPid'] <= 0:
                raise ValueError('Launcher slot changed')
            if ready['sessionId'] != request['sessionId']:
                request = dict(schemaVersion=1, kind='inspect-package', sessionId=str(uuid.UUID(ready['sessionId'])),
                               requestId=str(uuid.uuid4()), operationId=original['operationId'])
                dispatch['observation'] = request
                self.checkpoint()
            elif response.get('error') or op.get('phase') == 'indeterminate':
                raise RuntimeError(response.get('error') or 'Journal probe outcome indeterminate')
            inbox = channel / 'requests' / (request['requestId'] + '.json')
            if request['kind'] == 'inspect-package' and not inbox.exists():
                save(inbox, request)
            time.sleep(1)
        raise TimeoutError('Repeat launcher-probe to observe the same operation')

    def observe_rollback(self, deadline, once=False):
        dispatch = self.state['rollbackDispatch']
        channel = Path(dispatch['channel'])
        request = dispatch.get('observation') or dispatch['request']
        idle = time.monotonic() + DEFAULT_IDLE_SECONDS if test_release(dispatch) else float('inf')
        while time.monotonic() < min(deadline, idle):
            failure = None
            path = channel / 'responses' / (request['requestId'] + '.json')
            if path.is_file():
                response = json.loads(path.read_text(encoding='utf-8-sig'))
                if any(response.get(key) != request[key] for key in ('requestId', 'sessionId', 'operationId')):
                    raise ValueError('Rollback launcher reply belongs to a different operation')
                operation = (response.get('reply') or {}).get('operation') or {}
                if test_release(dispatch) and operation.get('operationId') == request['operationId']:
                    output = (response.get('output') or {}).get('stdout.log', '')
                    for stage in RECOVERY_STAGES:
                        last = self.state.get('rollbackStage')
                        if (last != 'verified' and ('WINBRIDGE_RECOVERY_STAGE=' + stage) in output.splitlines()
                                and (not last or RECOVERY_STAGES.index(stage) > RECOVERY_STAGES.index(last))):
                            self.state['rollbackStage'] = stage
                            self.checkpoint()
                            idle = time.monotonic() + DEFAULT_IDLE_SECONDS
                            print(json.dumps(dict(operationId=request['operationId'], recoveryStage=stage)), flush=True)
                if response.get('error') or operation.get('phase') in ('exited', 'start_failed', 'indeterminate'):
                    self.state['rollbackResponse'] = response
                    self.state['phase'] = 'rollback-needs-inspection'
                    self.checkpoint()
                    if (operation.get('operationId') == request['operationId'] and
                            operation.get('phase') == 'exited' and operation.get('exitCode') == 0):
                        evidence = result_from_output(response['output']['stdout.log'])
                        if (evidence['kind'] != 'installed_rollback_verified' or evidence['updateId'] != self.state['updateId']
                                or not confirmed_handoff(self.state, evidence)):
                            raise ValueError('Launcher did not confirm the original rollback and restored worker')
                        self.state['rollbackResult'] = evidence
                        self.state['phase'] = 'rolled-back'
                        if test_release(dispatch):
                            self.state['rollbackStage'] = 'verified'
                        self.state['recoveryObservedAt'] = time.time()
                        self.checkpoint()
                        print(json.dumps(evidence, ensure_ascii=False), flush=True)
                        return
                    if operation.get('phase') in ('exited', 'start_failed'):
                        raise RuntimeError('Inspect the original rollback launcher operation ' + request['operationId'])
                    failure = RuntimeError('Rollback observation failed for ' + request['operationId'] +
                                           ' — ' + (response.get('error') or 'indeterminate launcher receipt'))
            ready_path = channel / 'ready.json'
            if ready_path.is_file():
                ready = json.loads(ready_path.read_text(encoding='utf-8-sig'))
                if (ready['schemaVersion'] == 1 and channel.name == 'launcher-control-' + ready['slot'] and
                        ready['sessionId'] != request['sessionId']):
                    # Launcher receipts outlive the control client. A new session
                    # can only inspect the original native operation.
                    request = {'schemaVersion': 1, 'kind': 'inspect-package', 'requestId': str(uuid.uuid4()),
                               'sessionId': str(uuid.UUID(ready['sessionId'])),
                               'operationId': dispatch['request']['operationId']}
                    dispatch['observation'] = request
                    self.checkpoint()
                    failure = None
            if failure:
                raise failure
            if request.get('kind') == 'inspect-package':
                inbox = channel / 'requests' / (request['requestId'] + '.json')
                if not inbox.exists():
                    save(inbox, request)
            if once:
                print(json.dumps({'phase': self.state['phase'], 'operationId': request['operationId'],
                                  'rollbackStage': self.state.get('rollbackStage')}), flush=True)
                return
            time.sleep(2)
        raise TimeoutError('Observe the same launcher operation with resume ' + str(self.path))

    def observation_timeout(self, window):
        stalled = time.monotonic() >= window.until
        reason = (f'No update progress for {window.seconds}s (phase={window.phase}, revision={window.revision})'
                  if stalled else 'Observation budget expired')
        self.state['phase'] = 'indeterminate'
        self.state.pop('stalledReplacement', None)
        if stalled and window.seconds >= DEFAULT_IDLE_SECONDS and window.phase == 'replacing':
            self.state['stalledReplacement'] = [self.state.get('updateId'), window.revision]
        self.state['lastObservationError'] = reason
        self.checkpoint()
        raise TimeoutError(reason + '; update was not cancelled. Inspect the same attempt: ' + str(self.path))

    def launcher_watch(self, slot, update_id, deadline, idle_seconds=DEFAULT_IDLE_SECONDS):
        window = ProgressWindow(idle_seconds)
        while time.monotonic() < min(deadline, window.until):
            try:
                self.launcher_probe(slot, update_id, min(deadline, window.until))
            except TimeoutError:
                if time.monotonic() < min(deadline, window.until):
                    raise
                break
            probe = self.state['lastProbe']
            window.observe(probe)
            print(json.dumps({'revision': window.revision, 'stage': activation_stage(probe),
                              'idleSecondsRemaining': max(0, round(window.until - time.monotonic()))}), flush=True)
            if self.state['phase'] == 'needs-inspection':
                raise ValueError('Inspect original attempt: ' + inspection_reason(probe))
            if window.phase == 'committed':
                print('Journal committed; confirm worker and keeper with resume ' + str(self.path), flush=True)
                return
            time.sleep(max(0, min(20, min(deadline, window.until) - time.monotonic())))
        self.observation_timeout(window)

    def observe(self, deadline, once=False, idle_seconds=DEFAULT_IDLE_SECONDS):
        if not any(t['action'] == 'Start' for t in self.state['tasks']):
            print('Prepared only; no Start issued. Use start with this state file.', flush=True)
            return
        previous = None
        next_report = 0
        pending = None
        window = ProgressWindow(idle_seconds)
        while time.monotonic() < min(deadline, window.until):
            try:
                if pending is None:
                    pending = self.submit('Probe')
                # A committed probe can still be validating history and keeper state.
                # await_task observes the same task and enforces the idle window.
                probe = self.await_task(pending, deadline, window=window)
                pending = None
                verdict, update_id = classify(self.state['prepared'], probe, self.state.get('updateId'))
                if update_id:
                    window.observe(probe)
                elif not self.state.get('updateId'):
                    window.observe_bootstrap(probe['status'], self.state['prepared']['request']['request']['idempotencyKey'])
                remember_inspection(self.state)
                self.state['lastProbe'] = probe
                self.state['lastProbeAt'] = time.time()
                if update_id:
                    self.state['updateId'] = update_id
                self.state['phase'] = verdict
                self.state.pop('lastObservationError', None)
                self.checkpoint()
                op = probe['status'].get('operation') or {}
                progress = (op.get('phase') or ('journal-only' if probe.get('journalObservation') else None),
                            observed_root(probe).get('phase'), verdict)
                stage = observed_stage(op, probe)
                marker = (progress, stage, window.revision)
                now = time.monotonic()
                if marker != previous or now >= next_report:
                    print(json.dumps({'phase': progress, 'updateId': update_id, 'stage': stage,
                                      'revision': observed_root(probe).get('revision'),
                                      'idleSecondsRemaining': max(0, round(window.until - now))}), flush=True)
                    previous = marker
                    next_report = now + 60
                if verdict == 'needs-inspection':
                    raise ValueError('Original update requires inspection: ' + inspection_reason(probe) +
                                     '. No new Start or rollback was issued. State: ' + str(self.path))
                if verdict == 'succeeded':
                    if 'history' in self.state['prepared']:
                        print(json.dumps({'verifiedHistory': probe['history']}), flush=True)
                    commit, status = supervisor_identity(self.state, verdict)
                    print(json.dumps(dict(supervisorCommit=commit, supervisorBuildStatus=status)), flush=True)
                    print('Update confirmed: new connected worker, committed journal and keeper. State: ' + str(self.path), flush=True)
                    return
                if once:
                    return
            except (OSError, RuntimeError, TimeoutError) as error:
                # A disconnected old worker is expected at cutover. An accepted Probe
                # remains the same task until terminal; a failed read-only probe can be replaced.
                if pending and (not pending.get('taskId') or 'terminal' in pending):
                    pending = None
                self.state['lastObservationError'] = str(error)
                self.checkpoint()
                message = 'Observation unavailable: ' + str(error)
                now = time.monotonic()
                if message != previous or now >= next_report:
                    print(json.dumps({'error': message, 'updateId': self.state.get('updateId'),
                                      'revision': window.revision,
                                      'idleSecondsRemaining': max(0, round(window.until - now))}), flush=True)
                    previous = message
                    next_report = now + 60
                if once:
                    raise
            time.sleep(max(0, min(10, min(deadline, window.until) - time.monotonic())))
        self.observation_timeout(window)


def create(args):
    if shutil.disk_usage(ROOT).free < 6 * 1024**3:
        raise ValueError('Less than 6 GiB Debian free; no update prepared')
    native = load('installed_create_rpc', 'validate-workflow-native.py')
    cfg = json.loads(args.controller_config.read_text())
    endpoint = Path(cfg['stateDirectory']) / ('controller-' + cfg['instanceId'] + '.sock')
    info = native.call(endpoint, {'method': 'info'})['info']
    if info['platform'] != 'windows' or not any(p['id'] == args.project and p['allowDirectCommands'] for p in info['projects']):
        raise ValueError('Connected Windows runner with the selected direct-command project required')
    source_archive_pin = load('installed_source_pin', 'validate-update-health-actor-native.py').archive_pin
    pin = source_archive_pin(args.archive)
    if not re.fullmatch(r'winbridge-[0-9]{8}T[0-9]{6}Z-[0-9a-f]{7}-[0-9a-f]{8}\.zip', pin['archiveName']):
        raise ValueError('Expected a published winbridge-TIMESTAMP-COMMIT7-ID8.zip filename')
    shared = Path(cfg['delivery']['root']).resolve()
    namespace = cfg['delivery']['namespace']
    if namespace != 'WinBridge':
        raise ValueError('Operator delivery must use the authorized WinBridge namespace')
    relative = args.archive.resolve().relative_to(shared / namespace)
    peer = args.peer_root or cfg['delivery'].get('peerRoot')
    if not peer:
        raise ValueError('Set --peer-root to the Windows shared-folder root (or delivery.peerRoot in the supplied config)')
    peer_root = windows_path(peer)
    runtime = windows_path(args.runtime)
    rollback = None
    if args.rollback_archive:
        previous = args.rollback_archive.resolve()
        previous_relative = previous.relative_to(shared / namespace)
        previous_pin = source_archive_pin(previous)
        rollback = {'archivePath': str(peer_root / namespace / PureWindowsPath(str(previous_relative))),
                    'archiveSha256': previous_pin['archiveSha256'],
                    'manifestSha256': previous_pin['manifestSha256']}
        if rollback['manifestSha256'] == pin['manifestSha256']:
            raise ValueError('Rollback archive must contain the installed predecessor')
        if args.checkpoint_updater:
            rollback['checkpointUpdater'] = {
                'path': str(windows_path(args.checkpoint_updater)),
                'sha256': args.checkpoint_updater_sha256,
            }
    run = str(uuid.uuid4())
    local = ROOT / '.winbridge' / 'installed-updates' / run
    local.mkdir(parents=True)
    delivery = shared / namespace / 'installed-updates' / run
    delivery.mkdir(parents=True)
    stage = runtime.parent / '.winbridge' / 'updater' / 'staging' / ('operator-' + run)
    parameters = {'runtimeDirectory': str(runtime), 'source': pin,
                  'archivePath': str(peer_root / namespace / PureWindowsPath(str(relative))),
                  'desktop': args.desktop, 'reason': args.reason, 'verifyHistory': args.verify_history}
    if rollback is not None:
        parameters['rollback'] = rollback
    partial = args.recover_test_partial_replacement
    v6 = args.recover_test_expired_v6
    launcher_run = next((n for n in (args.recover_test_creation_failure, partial, v6) if n is not None), None)
    if launcher_run is not None:
        if (str(runtime) != TEST_BUILD_RUNTIME or not rollback or not args.verify_history
                or args.desktop != 'save_and_exit' or not 0 < launcher_run < 2147483647):
            raise ValueError('TEST-205 recovery requires a valid launcher run, Save/Exit, history and checkpoint')
        ready = json.loads((shared / namespace / 'launcher-control-205' / 'ready.json').read_text(encoding='utf-8-sig'))
        if ready['schemaVersion'] != 1 or ready['slot'] != '205' or ready['launcherPid'] <= 0:
            raise ValueError('TEST-205 launcher not ready')
        parameters.update(creationRun=launcher_run, creationLauncherPid=ready['launcherPid'])
        if partial is not None:
            parameters['partialReplacement'] = True
        if v6 is not None:
            parameters['expiredV6'] = True
    cycle_config = getattr(args, 'cycle_controller_config', None)
    if cycle_config and not parameters.get('creationRun'):
        if str(runtime) != WORKING_RUNTIME or not rollback or not args.verify_history or args.desktop != 'save_and_exit':
            raise ValueError('Expected working Standard with history, Save/Exit and checkpoint, or TEST-205 recovery mode')
        parameters['workingCycle'] = True
    save(delivery / 'parameters.json', parameters)
    files = {}
    inputs = ('session-runtime.ps1', 'prepare-windows-installed-update.ps1', 'installed-update-action.ps1',
                 'observe-installed-tray.ps1', 'observe-installed-desktop.ps1', 'observe-installed-supervisor.ps1',
                 'observe-installed-history.py', 'updater_archive_retention.py', 'parameters.json')
    if str(runtime) == TEST_BUILD_RUNTIME:
        inputs += ('recover-test-build.ps1',)
        if 'creationRun' in parameters:
            inputs += ('test-creation-recovery.ps1', 'archive-test-creation.py')
        if rollback is not None and args.verify_history:
            inputs += ('complete-test-rollback.ps1', 'test-activation-archive-native.cs')
    if cycle_config:
        if parameters.get('workingCycle'):
            inputs += ('test-activation-archive-native.cs',)
        target = json.loads(cycle_config.read_text())
        cycle_endpoint = Path(target['stateDirectory']) / ('controller-' + target['instanceId'] + '.sock')
        inputs += ('finish-installed-cycle.ps1', 'maintain-updater-archives.ps1',
                   'maintain-update-attempts.ps1', 'update_attempt_retention.py')
    for name in inputs:
        path = delivery / name
        if name != 'parameters.json':
            source_path = 'lib/' + name if name == 'test-activation-archive-native.cs' else name
            shutil.copyfile(ROOT / 'scripts' / source_path, path)
        files[name] = {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(),
                       'peer': str(peer_root / namespace / 'installed-updates' / run / name)}
    state = {'schemaVersion': 1, 'journalProbeVersion': 1, 'phase': 'preparing', 'createdAt': time.time(), 'endpoint': str(endpoint),
             'runnerContext': info['fencedRequests']['context'], 'project': args.project,
             'stage': str(stage), 'files': files, 'parameters': parameters, 'tasks': [],
             'availableDebianBytesBefore': shutil.disk_usage(ROOT).free}
    if cycle_config:
        state['cycleEndpoint'] = str(cycle_endpoint)
    if rollback is not None:
        state['launcherDeliveryRoot'] = str(shared / namespace)
        if str(runtime) == TEST_BUILD_RUNTIME and args.verify_history:
            state['rollbackHandoffVersion'] = 1
    path = local / 'state.json'
    save(path, state)
    print('State: ' + str(path), flush=True)
    return path


def finish_cycle(operator, deadline, retry_rotation=None):
    try:
        cycle.finish(operator, attempt_report(operator.state), deadline, retry_rotation=retry_rotation)
    except (ValueError, RuntimeError, OSError, KeyError, TimeoutError) as error:
        if operator.state.get('cycle'):
            operator.state['cycle']['error'] = str(error)
            operator.checkpoint()
        raise RuntimeError(f'Cycle incomplete: {error}. Inspect {operator.path}') from error
    finally:
        print(json.dumps(attempt_report(operator.state), ensure_ascii=False), flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    report = commands.add_parser('report', help='Read the saved attempt locally, without contacting Windows')
    report.add_argument('state', type=Path)
    for name in ('prepare', 'update'):
        cmd = commands.add_parser(name)
        cmd.add_argument('--controller-config', type=Path, required=True, help='Controller connected to the Windows task runner')
        cmd.add_argument('--project', default='snapshot-fixture')
        cmd.add_argument('--runtime', required=True, help='Target Standard runtime (may differ from the runner)')
        cmd.add_argument('--archive', type=Path, required=True, help='Published full-UI ZIP under shared/WinBridge')
        cmd.add_argument('--rollback-archive', type=Path,
                         help='Verified predecessor source ZIP under shared/WinBridge for the rollback checkpoint')
        cmd.add_argument('--checkpoint-updater', help='Verified local Standard updater EXE for checkpoint preparation on older installations')
        cmd.add_argument('--checkpoint-updater-sha256', help='Expected SHA-256 of --checkpoint-updater')
        cmd.add_argument('--peer-root', help='Windows shared root; defaults to delivery.peerRoot in the supplied config')
        cmd.add_argument('--desktop', choices=('auto', 'headless', 'save_and_exit'), default='auto')
        cmd.add_argument('--verify-history', action='store_true',
                         help='Compare prior tasks, events and output on an idle target via a separate runner')
        cmd.add_argument('--cycle-controller-config', type=Path,
                         help='Target controller for the working or TEST-205 cycle, fixture and archive rotation')
        cmd.add_argument('--reason', default='Standard update requested from Debian')
        cmd.add_argument('--timeout', type=int, help='Overall limit in seconds. Default: preparation 1800s, then idle limit only')
        recovery = cmd.add_mutually_exclusive_group()
        recovery.add_argument('--recover-test-expired-v6', type=int, metavar='RUN',
                              help='TEST-205 only. Recover a proven expired V6 after receiver exit, before finalization.')
        recovery.add_argument('--recover-test-partial-replacement', type=int, metavar='RUN',
                              help='TEST-205 only. Inspect interrupted replacement and recover after verified owner exit.')
        recovery.add_argument('--recover-test-creation-failure', type=int, metavar='RUN',
                              help='TEST-205 only. On Start, recover a proven worker creation failure for this launcher run.')
    for name in ('start', 'resume', 'status', 'rollback', 'recover-test-creation', 'recover-test-partial', 'recover-test-v6', 'finish', 'launcher-probe', 'launcher-watch'):
        cmd = commands.add_parser(name)
        cmd.add_argument('state', type=Path)
        cmd.add_argument('--timeout', type=int, help='Overall observation limit in seconds. Default: idle limit only for '
                         'update watches, 1800s for other operations')
        if name == 'finish':
            cmd.add_argument('--retry-rotation', metavar='FAILED_TASK_ID',
                             help='After output review and fresh preview, retry only a confirmed failed rotation')
        if name in ('rollback', 'launcher-probe', 'launcher-watch'):
            cmd.add_argument('--launcher-slot', required=True, choices=('203', '204', '205'))
        if name in ('launcher-probe', 'launcher-watch'):
            cmd.add_argument('--update-id', required=True)
    commands.choices['rollback'].add_argument('--recovered-run', type=int,
        help='TEST-205 only. Require this recovered launcher run and return the restored worker to the next run.')
    commands.choices['start'].add_argument('--recover-test-build-failure', action='store_true',
        help='TEST-205 only. Abort a proven failed compiler run and restore the original source. Update still fails.')
    for name in ('update', 'start', 'resume', 'launcher-watch'):
        commands.choices[name].add_argument('--idle-timeout', type=int, default=DEFAULT_IDLE_SECONDS,
                                           help='Seconds without a new phase or revision (default: 600)')
    args = parser.parse_args()
    if args.command == 'report':
        print(json.dumps(attempt_report(json.loads(args.state.read_text())), ensure_ascii=False, indent=2))
        return
    if args.command in ('prepare', 'update'):
        if bool(args.checkpoint_updater) != bool(args.checkpoint_updater_sha256):
            parser.error('Supply both --checkpoint-updater and --checkpoint-updater-sha256')
        if args.checkpoint_updater and (not args.rollback_archive or not re.fullmatch(r'[0-9a-f]{64}', args.checkpoint_updater_sha256)):
            parser.error('Checkpoint updater requires --rollback-archive and a lowercase SHA-256')
    if args.timeout is not None and args.timeout <= 0:
        parser.error('--timeout must be positive')
    if getattr(args, 'idle_timeout', DEFAULT_IDLE_SECONDS) <= 0:
        parser.error('--idle-timeout must be positive')
    path = create(args) if args.command in ('prepare', 'update') else args.state.resolve()
    with path.with_suffix('.lock').open('a') as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            if args.command != 'status':
                raise ValueError('Another operator is observing this state; use status to read its latest observation')
            print(json.dumps(cached_status(path), ensure_ascii=False), flush=True)
            return
        operator = Operator(path)
        # Preparation and manual rollback have a finite limit. TEST
        # recovery tracks progress. An explicit overall limit has one origin.
        deadline = time.monotonic() + (args.timeout or DEFAULT_OPERATION_SECONDS)
        watch_deadline = deadline if args.timeout is not None else float('inf')
        if args.command == 'finish':
            finish_cycle(operator, watch_deadline, args.retry_rotation)
            return
        if args.command in ('resume', 'status') and operator.state.get('phase') == 'build-failed-recovered':
            print(json.dumps(attempt_report(operator.state), ensure_ascii=False))
            if args.command == 'resume':
                raise ValueError('TEST build failed. No new Start issued')
            return
        if args.command == 'resume' and any(
                t['action'] == 'RecoverTestBuild' for t in operator.state.get('tasks', [])):
            operator.observe_test_recovery(min(watch_deadline, time.monotonic() + args.idle_timeout))
            raise ValueError(f'TEST build failed. Original installation restored. State: {path}')
        if args.command == 'launcher-watch':
            operator.launcher_watch(args.launcher_slot, args.update_id, watch_deadline, args.idle_timeout)
            return
        if args.command == 'launcher-probe':
            operator.launcher_probe(args.launcher_slot, args.update_id, deadline)
            return
        if args.command == 'rollback':
            operator.rollback(args.launcher_slot, args.recovered_run)
        if args.command == 'recover-test-v6' and 'rollbackDispatch' not in operator.state:
            operator.recover_v6()
        if args.command == 'recover-test-partial' and 'rollbackDispatch' not in operator.state:
            operator.recover_partial()
        if args.command == 'recover-test-creation' and 'rollbackDispatch' not in operator.state:
            operator.recover_creation()
        if 'rollbackDispatch' in operator.state:
            test_recovery = test_release(operator.state['rollbackDispatch'])
            if test_recovery and operator.state.get('phase') == 'rolled-back':
                report = attempt_report(operator.state)
                print(json.dumps(report, ensure_ascii=False), flush=True)
                if report['phase'] != 'rolled-back':
                    raise ValueError(report['error'])
            else:
                operator.observe_rollback(watch_deadline if test_recovery else deadline, once=args.command == 'status')
            if test_recovery and args.command in ('resume', 'start'):
                raise ValueError(f'TEST update failed. Original worker and Desktop restored. State: {path}')
            return
        if args.command in ('prepare', 'update') or 'prepared' not in operator.state:
            operator.prepare(deadline, allow_issue=args.command in ('prepare', 'update'))
        recover = getattr(args, 'recover_test_build_failure', False)
        test_recovery = (operator.state.get('parameters') or {}).get('creationRun')
        if recover or (test_recovery and args.command in ('start', 'update')):
            require_test_recovery(operator.state, build=recover)
        if args.command in ('start', 'update'):
            operator.start()
        if args.command != 'prepare':
            try:
                operator.observe(deadline if args.command == 'status' else watch_deadline,
                                 once=args.command == 'status',
                                 idle_seconds=getattr(args, 'idle_timeout', DEFAULT_IDLE_SECONDS))
            except ValueError:
                if (test_recovery and args.command in ('start', 'update') and time.monotonic() < watch_deadline
                        and expired_v6_candidate(operator.state)):
                    print('Checking TEST lifetime deadline, receiver exit and finalization history', flush=True)
                    operator.recover_v6()
                    operator.observe_rollback(watch_deadline)
                    if operator.state.get('cycleEndpoint'):
                        finish_cycle(operator, watch_deadline)
                    raise ValueError(f'TEST update failed. Original worker and Desktop restored. State: {path}') from None
                if (test_recovery and args.command in ('start', 'update') and time.monotonic() < watch_deadline
                        and partial_candidate(operator.state)):
                    print('Checking interrupted TEST replacement and original checkpoint', flush=True)
                    operator.recover_partial()
                    operator.observe_rollback(watch_deadline)
                    if operator.state.get('cycleEndpoint'):
                        finish_cycle(operator, watch_deadline)
                    raise ValueError(f'TEST update failed. Original worker and Desktop restored. State: {path}') from None
                if (test_recovery and args.command in ('start', 'update') and time.monotonic() < watch_deadline
                        and creation_failure_candidate(operator.state)):
                    print('Checking original TEST creation failure and rollback checkpoint', flush=True)
                    operator.recover_creation()
                    operator.observe_rollback(watch_deadline)
                    if operator.state.get('cycleEndpoint'):
                        finish_cycle(operator, watch_deadline)
                    raise ValueError(f'TEST update failed. Original worker and Desktop restored. State: {path}') from None
                # A Build recovery flag must not hide later coordinator failures.
                probe = operator.state.get('lastProbe') or {}
                op = (probe.get('status') or {}).get('operation') or {}
                if (recover and operator.state['phase'] == 'needs-inspection'
                        and op.get('phase') == 'indeterminate'
                        and (op.get('update') or {}).get('phase') == 'building'
                        and time.monotonic() < watch_deadline):
                    operator.recover_test_build(min(watch_deadline, time.monotonic() + args.idle_timeout))
                    raise ValueError(f'TEST build failed. Original installation restored. State: {path}') from None
                raise
            if args.command in ('start', 'update') and operator.state.get('cycleEndpoint'):
                finish_cycle(operator, watch_deadline)


if __name__ == '__main__':
    try:
        main()
    except (OSError, ValueError, RuntimeError, TimeoutError) as error:
        print(str(error), file=sys.stderr)
        sys.exit(1)
