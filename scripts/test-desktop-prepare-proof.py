#!/usr/bin/env python3
"""Data-only verifier regressions. These fixtures do not prove native behavior."""
import copy
from contextlib import redirect_stdout
import hashlib
import importlib.util
import io
import json
import re
from pathlib import Path
import runpy
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('gui_gate', Path(__file__).with_name('validate-desktop-prepare-native.py'))
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)
verify_idle = runpy.run_path(str(Path(__file__).with_name('validate-desktop-idle-native.py')))['verify']


class IdleProof(unittest.TestCase):
    def test_windows_counts_are_attributed_to_owned_images_and_jobs(self):
        images = {variant: {'sha256': letter*64}
                  for variant, letter in zip(('worker', 'baseline', 'candidate'), 'abc')}
        meta = dict(images=images)
        proof = dict(kind='desktop_idle_cpu_pair', passed=True, workerJobEmpty=True,
                     workerSha256=images['worker']['sha256'], trials=[])
        files = {'report.json': dict(kind='desktop_idle_native_run', passed=True,
                                    installedRuntimeChanged=False, exitCode=0),
                 'desktop-idle.json': proof}
        for pid, (variant, image) in enumerate(images.items(), 10):
            role = variant if variant == 'worker' else variant+'-desktop'
            files[role+'-process.json'] = dict(pid=pid, job=role, identity=dict(processId=pid, jobName=role))
            files[role+'-cleanup.json'] = dict(confirmed=True, job=role)
            if variant == 'worker':
                continue
            samples = []
            for visible in (False, True):
                window = dict(pid=pid, visible=visible, handle=1234, title='WinBridge - TEST: idle CPU')
                samples.append(dict(mode='visible' if visible else 'hidden', beforeWindow=window,
                                    afterWindow=dict(window), wallMs=12000, desktopProcesses=7,
                                    workerProcesses=2, workerTotalProcesses=2, workerExit=None,
                                    startedAtMs=20000 if visible else 1, finishedAtMs=32000 if visible else 12001,
                                    desktopKernelTicks=300000, desktopUserTicks=900000,
                                    workerKernelTicks=600000, workerUserTicks=0))
            proof['trials'].append(dict(variant=variant, samples=samples, ownedJobEmpty=True, **image))
        encode = lambda: {name: json.dumps(value).encode() for name, value in files.items()}
        log = [dict(event='ui.heartbeat', pid=12, timestampMs=10000,
                    details=dict(documentHidden=False, nativeVisible=False,
                                 nativeMinimized=False, displayPollCount=23)),
               dict(event='ui.heartbeat', pid=999, timestampMs=11000, details={}),
               dict(event='ui.heartbeat', pid=12, timestampMs=15000, details={})]
        encoded = encode()
        encoded['candidate-logs-desktop.jsonl'] = b'\n'.join(json.dumps(row).encode() for row in log)
        observed = verify_idle(encoded, meta)['trials']
        self.assertEqual(observed[2]['visibilityObservations'],
                         [dict(timestampMs=10000, documentHidden=False, nativeVisible=False,
                               nativeMinimized=False, displayPollCount=23)])
        self.assertEqual(observed[3]['visibilityObservations'], [])
        pairs = verify_idle(encode(), meta)['trials']
        self.assertEqual(len(pairs), 4)
        self.assertTrue(all(x['desktopPercentOfOneCore'] == 1 and x['workerPercentOfOneCore'] == .5
                            for x in pairs))
        sample = proof['trials'][0]['samples'][0]
        for field, invalid in (('workerProcesses', 0), ('workerProcesses', True),
                               ('workerTotalProcesses', 1), ('workerExit', 'exit code: 0')):
            original = sample[field]
            sample[field] = invalid
            with self.assertRaisesRegex(ValueError, 'live worker Job'):
                verify_idle(encode(), meta)
            sample[field] = original
        window = proof['trials'][1]['samples'][1]['afterWindow']
        window['visible'] = False
        with self.assertRaisesRegex(ValueError, 'Tauri window changed'):
            verify_idle(encode(), meta)
        window['visible'] = True
        files['candidate-desktop-cleanup.json']['job'] = 'baseline-desktop'
        with self.assertRaisesRegex(ValueError, 'cleanup proof differ'):
            verify_idle(encode(), meta)


def fixture(window_ms=30_000):
    source = dict(sourceCommit='a'*40, manifestSha256='b'*64)
    build = dict(**source, sourceManifestSha256=source['manifestSha256'], sourceDirty=False)
    build.pop('manifestSha256')
    stamp = lambda pid: dict(processId=pid, birth=str(1000+pid), hostId='c'*64, sessionId=1)
    gui, parent, supervisor, restored = map(stamp, (10, 20, 30, 40))
    runtime = 'K:\\fixture\\desktop-case\\runtime'
    worker = dict(context=dict(instanceId='desktop-gate-205-test', journalIncarnation='journal'),
                  process=parent, build=build)
    desktop = dict(sessionId='session', process=gui, runtimeDirectory=runtime,
                   runtimeIdentity='directory', descriptor=dict(build=build))
    binding = dict(launchId='launch', updateId='update', supervisor=supervisor, worker=worker,
                   ownerId='owner', ownerEpoch=2, desktop=desktop, admittedAtMs=100, deadlineAtMs=100+window_ms, rootRevision=9)
    intent = dict(schemaVersion=1, requestId='request', binding=binding, reason='Проверка 🚀')
    encoded = json.dumps([1, 'request', binding, intent['reason']], sort_keys=True,
                         separators=(',', ':'), ensure_ascii=False).encode()
    intent['intentSha256'] = hashlib.sha256(b'winbridge.desktop-exit.v1\n'+encoded).hexdigest()
    receipt = dict(requestId='request', intentSha256=intent['intentSha256'], desktop=desktop, savedAtMs=200,
                   stateFile=dict(path=runtime+'\\winbridge-desktop-state.local.json', bytes=123,
                                  fileIdentity='state-file', querySupported=False, sha256='d'*64))
    outbox = dict(schemaVersion=1, intent=intent, revision=2,
                  delivery=dict(state='saved', receipt=receipt, atMs=210))
    finished = copy.deepcopy(outbox)
    finished.update(revision=4, delivery=dict(state='exited', receipt=receipt, atMs=240,
        physical=dict(process=gui, exactProcessExited=True, runtimeIdentity='directory', observedAtMs=240)))
    proof = dict(requestId='request', saved=dict(outbox=outbox, launchId='launch', phase='saved', driverActive=False, exitCustodyHeld=False),
                 exited=dict(outbox=finished, launchId='launch', phase='exited', driverActive=False, exitCustodyHeld=True), stateSha256='d'*64, sourceBuild=build)
    command = dict(workerInstanceId=worker['context']['instanceId'], projectId='source',
                   workspaceRoot='K:\\fixture\\source', executable='cmd.exe', argumentsJson='["echo", "保存 🚀"]')
    profile = lambda name, raw: dict(workerInstanceId=worker['context']['instanceId'], projectId='source',
                                    workspaceRoot=command['workspaceRoot'], name=name, parametersJson=raw)
    state = dict(drafts=[command], deliveryDrafts=[dict(workerInstanceId=worker['context']['instanceId'],
        projectId='secondary', workspaceRoot='K:\\fixture\\desktop-case\\secondary-доставка-🧪')],
        workflowProfiles=[profile('保存', '{"profile":true}'), profile('', '{"draft":')],
        notificationPreferences=dict(volumePercent=37))
    files = {'desktop-abort.json':dict(phase='completed', cleanupVerified=True, spec=dict(updateId='update', ownerId='owner', ownerEpoch=2, originalPhase='quiesced'), workerReleased=dict(phase='released')),
             'desktop-supervisor.json':dict(spec=dict(launchId='launch', updateId='update', worker=worker, parent=parent),
                process=supervisor, ownerId='owner', ownerEpoch=2, revision=2),
             'gui-prepare.json':dict(process=gui, expectedArguments=command['argumentsJson'],
                expectedName='保存', expectedProfile='{"profile":true}', expectedDraft='{"draft":'),
             'gui-prepare.saved.json':dict(state=state, observation=dict(requestId='request',
                intentSha256=intent['intentSha256'], sessionId='session', phase='saved', saved=receipt,
                error=None, deadlineAtMs=binding['deadlineAtMs'])),
             'gui-prepare.waiting.json':dict(state=dict(drafts=[])),
             'gui-restored.json':dict(state=state, process=restored)}
    lease = dict(spec=dict(instanceId='desktop-gate-205-test'), revision=1, phase='source_held')
    original = dict(updateId='update', revision=9, phase='candidate_verified', request=dict(key='original'))
    early_view = dict(update=original, candidateDrain=dict(phase='not_admitted'))
    empty = dict(intent=None, commands=[], quiescedRevision=None)
    files['desktop-early-drain-refused.json'] = dict(before=early_view, after=early_view,
        drainBefore=empty, drainAfter=empty, workerBefore=dict(lease=lease), workerAfter=dict(lease=lease),
        error='Drain requires idle original confirmed Desktop Exit; no early admission',
        compatibleError='Drain requires idle original confirmed Desktop Exit; no early admission')
    drain_intent = dict(attemptId='drain', binding=dict(updateId='update', launchId='launch', ownerId='owner',
        ownerEpoch=2, parentRevision=9, acceptedAtMs=250), commands=[])
    rows = []
    for i, (action, phase) in enumerate(zip(('begin_drain', 'close_dispatch', 'confirm_quiesced'), ('draining', 'quiescing', 'quiesced'))):
        command = dict(action=action, expectedRevision=lease['revision']+i)
        drain_intent['commands'].append(command)
        rows.append(dict(updateId='update', attemptId='drain', ordinal=i, command=command,
            delivery=dict(state='confirmed', atMs=260+i, receipt=dict(spec=lease['spec'], phase=phase, revision=2+i))))
    q = dict(update=dict(**{**original, 'phase':'quiesced', 'revision':11}), driverActive=False, driverError=None,
        candidateDrain=dict(phase='quiesced', confirmedCommands=3, quiescedRevision=11, attemptId='drain'))
    files['desktop-drain-confirmed.json'] = dict(quiesced=q, duplicate=q, desktop=proof['exited'],
        record=dict(intent=drain_intent, commands=rows, quiescedRevision=11))
    files['desktop-drain-unacknowledged.json'] = dict(kind='desktop_drain_lost_ack', contractVersion=13,
        action='drain_candidate', launchId='launch', expectedSupervisorRevision=2,
        originalParent=parent, originalServer=supervisor, initialRequestFramesSent=1,
        requestSha256='f'*64, replyHeaderBytesRead=4, replyBodyBytesRead=0, replyBodyBytesDiscarded=999)
    for name, process in [('gui-prepare', gui), ('gui-restored', restored), ('worker', parent)]:
        files[name+'-process.json'] = dict(pid=process['processId'], jobName=name,
            identity=dict(processId=process['processId'], creationTime=int(process['birth']),
                          hostId=process['hostId'], sessionId=1, jobName=name))
    # Serialize each public document separately, as the native publisher does.
    return json.loads(json.dumps(files)), json.loads(json.dumps(proof)), source


class ReservationAckProof(unittest.TestCase):
    def case(self):
        files, proof, _ = fixture()
        ack = dict(ackDiscarded=True, savedRevision=proof['saved']['outbox']['revision'],
                   reservationExchanges=[dict(updateId='update', observationOnly=observe,
                       elapsedMs=5, remainingMs=remaining, error=None)
                       for observe, remaining in ((False, 29000), (True, 28000))])
        proof['reservationAckProof'] = ack
        return proof, lambda name: copy.deepcopy(ack)

    def test_original_reserve_ack_loss_then_one_observe(self):
        proof, data = self.case()
        gate.verify_reservation_ack(data, proof, True)

    def test_replay_changed_root_or_extended_deadline_is_rejected(self):
        for field, value in (('observationOnly', False), ('updateId', 'other'),
                             ('remainingMs', 30001), ('error', 'failed')):
            with self.subTest(field=field):
                proof, _ = self.case()
                proof['reservationAckProof']['reservationExchanges'][1][field] = value
                with self.assertRaisesRegex(ValueError, 'replays Reserve or changes root/deadline'):
                    gate.verify_reservation_ack(lambda _: proof['reservationAckProof'], proof, True)

    def test_missing_or_inconsistent_standalone_proof_is_rejected(self):
        proof, _ = self.case()
        with self.assertRaisesRegex(ValueError, 'matching original reservation ACK proof'):
            gate.verify_reservation_ack(lambda _: {}, proof, True)


class Proof(unittest.TestCase):
    def test_failed_observation_drains_output_and_explains_verified_failure(self):
        with TemporaryDirectory() as folder:
            directory = Path(folder)
            meta = directory/'accepted-run-info.json'
            meta.write_text(json.dumps(dict(taskId='task', controllerConfig='unused',
                                            reportDirectory=str(directory))))
            terminal = dict(taskId='task', status='failed', exitCode=1)
            files = {'report.json': {'error': 'Test failed'},
                     'desktop-validation-error.json': {'error': 'Original Save timed out'},
                     'worker-cleanup.json': {'confirmed': True}}
            entries = []
            for name, value in files.items():
                raw = json.dumps(value).encode()
                (directory/name).write_bytes(raw)
                entries.append(dict(path=name, bytes=len(raw), sha256=hashlib.sha256(raw).hexdigest()))
            (directory/'report.ready.json').write_text(json.dumps(dict(schemaVersion=1, files=entries)))
            replies = [{'task': terminal}, {'chunks': [{'bytes': list(b'first\n'), 'sequence': 1}]},
                       {'chunks': [{'bytes': list(b'last\n'), 'sequence': 2}]}, {'chunks': []}]
            output = io.StringIO()
            with patch.object(gate, 'endpoint'), patch.object(gate.rpc, 'call', side_effect=replies) as call:
                with redirect_stdout(output), self.assertRaisesRegex(
                        ValueError, r'Original GUI task failed \(exit 1\).*Original Save timed out.*cleanup confirmed'):
                    gate.observe(meta)
            self.assertEqual(output.getvalue(), 'first\nlast\n')
            self.assertEqual([c.args[1].get('afterSequence') for c in call.call_args_list], [None, 0, 1, 2])
            self.assertEqual(json.loads((directory/'terminal.json').read_text()), terminal)
            (directory/'worker-cleanup.json').write_text('{"confirmed":false}')
            self.assertIn('No verified failure report', gate.describe_failure(directory))

    def test_matching_data_only_chain(self):
        files, proof, source = fixture()
        gate.verify_original_chain(files.__getitem__, proof, source)

    def test_preparation_window_matches_protocol_and_keeps_legacy_windows(self):
        protocol = (gate.ROOT/'crates/protocol/src/update/desktop_control.rs').read_text()
        values = re.findall(r'^pub const DESKTOP_PREPARATION_WINDOW_MS: u64 = ([0-9_]+);$', protocol, re.M)
        self.assertEqual(len(values), 1)
        self.assertEqual(gate.DESKTOP_PREPARATION_WINDOW_MS, int(values[0].replace('_', '')))
        for window_ms in (30_000, 60_000, 120_000):
            with self.subTest(window_ms=window_ms):
                files, proof, source = fixture(window_ms)
                gate.verify_original_chain(files.__getitem__, proof, source)

    def test_preparation_window_never_accepts_zero_or_above_protocol_limit(self):
        for window_ms in (0, 120_001):
            with self.subTest(window_ms=window_ms):
                files, proof, source = fixture(window_ms)
                with self.assertRaisesRegex(ValueError, 'Original save/exit time window differs'):
                    gate.verify_original_chain(files.__getitem__, proof, source)

    def test_late_exit_requires_the_live_refusal_and_original_process(self):
        files, proof, source = fixture()
        saved, exited = (proof[name]['outbox'] for name in ('saved', 'exited'))
        intent = saved['intent']
        pending = dict(proof['saved'], requestId=intent['requestId'], phase='indeterminate', outbox=dict(
            saved, revision=3, delivery=dict(saved['delivery'], state='exit_issued', atMs=220)))
        exited['delivery']['atMs'] = exited['delivery']['physical']['observedAtMs'] = 30200
        early = files['desktop-early-drain-refused.json']
        lease = early['workerAfter']['lease']
        original = early['after']['update']
        abort = files['desktop-abort.json']
        abort['spec'].update(originalPhase='candidate_verified', acceptedAtMs=30300)
        abort['workerReleased']['spec'] = lease['spec']
        files['gui-late-exit.held.json'] = dict(process=intent['binding']['desktop']['process'],
            observation=dict(files['gui-prepare.saved.json']['observation'], phase='exit_requested'))
        files['desktop-late-exit-refused.json'] = dict(
            pending=pending, afterRefusal=pending, beforeRoot=original, afterRoot=original,
            beforeLease=lease, afterLease=lease, abortAbsent=True, originalGuiAlive=True,
            refusal='Original operation remains unconfirmed; no command replay')
        del files['desktop-drain-confirmed.json'], files['desktop-drain-unacknowledged.json']
        gate.verify_original_chain(files.__getitem__, proof, source, late_exit=True)
        for mutate in (
            lambda f,p: f['desktop-late-exit-refused.json'].__setitem__('abortAbsent', False),
            lambda f,p: f['desktop-late-exit-refused.json']['afterRefusal']['outbox'].__setitem__('revision', 9),
            lambda f,p: f['gui-late-exit.held.json']['process'].__setitem__('birth', 'foreign'),
            lambda f,p: p['exited']['outbox']['delivery']['physical'].__setitem__('observedAtMs', 30000),
            lambda f,p: f['desktop-abort.json']['spec'].__setitem__('acceptedAtMs', 30100),
        ):
            new_files, new_proof = json.loads(json.dumps([files, proof]))
            mutate(new_files, new_proof)
            with self.assertRaises(ValueError):
                gate.verify_original_chain(new_files.__getitem__, new_proof, source, late_exit=True)

    def test_foreign_or_incomplete_facts_are_rejected_with_success_flags_unchanged(self):
        cases = [
            ('another-ack-parent', lambda f,p: f['desktop-drain-unacknowledged.json']['originalParent'].__setitem__('birth', '999')),
            ('another-ack-server', lambda f,p: f['desktop-drain-unacknowledged.json']['originalServer'].__setitem__('birth', '999')),
            ('ack-body-consumed', lambda f,p: f['desktop-drain-unacknowledged.json'].__setitem__('replyBodyBytesRead', 1)),
            ('request-not-confirmed-by-header', lambda f,p: f['desktop-drain-unacknowledged.json'].__setitem__('replyHeaderBytesRead', 0)),
            ('request-resent-while-unknown', lambda f,p: f['desktop-drain-unacknowledged.json'].__setitem__('initialRequestFramesSent', 2)),
            ('boolean-frame-count', lambda f,p: f['desktop-drain-unacknowledged.json'].__setitem__('initialRequestFramesSent', True)),
            ('empty-ack-body', lambda f,p: f['desktop-drain-unacknowledged.json'].__setitem__('replyBodyBytesDiscarded', 0)),
            ('early-drain-root-changed', lambda f,p: f['desktop-early-drain-refused.json']['after']['update'].__setitem__('revision', 10)),
            ('early-drain-admitted', lambda f,p: f['desktop-early-drain-refused.json']['drainAfter'].__setitem__('intent', {})),
            ('early-worker-mutated', lambda f,p: f['desktop-early-drain-refused.json']['workerAfter']['lease'].__setitem__('revision', 2)),
            ('wrong-drain-parent', lambda f,p: f['desktop-drain-confirmed.json']['record']['intent']['binding'].__setitem__('parentRevision', 8)),
            ('drain-before-exit', lambda f,p: f['desktop-drain-confirmed.json']['record']['intent']['binding'].__setitem__('acceptedAtMs', 230)),
            ('custody-lost', lambda f,p: f['desktop-drain-confirmed.json']['desktop'].__setitem__('exitCustodyHeld', False)),
            ('drain-not-quiesced', lambda f,p: f['desktop-drain-confirmed.json']['quiesced']['update'].__setitem__('phase', 'draining')),
            ('drain-replayed', lambda f,p: f['desktop-drain-confirmed.json']['duplicate']['update'].__setitem__('revision', 12)),
            ('drain-command-swapped', lambda f,p: f['desktop-drain-confirmed.json']['record']['commands'][0]['command'].__setitem__('action', 'release')),
            ('drain-foreign-worker', lambda f,p: f['desktop-drain-confirmed.json']['record']['commands'][0]['delivery']['receipt']['spec'].__setitem__('instanceId', 'foreign')),
            ('drain-missing-command', lambda f,p: f['desktop-drain-confirmed.json']['record']['commands'].pop()),
            ('abort-not-completed', lambda f,p: f['desktop-abort.json'].__setitem__('phase', 'blocked')),
            ('lease-not-released', lambda f,p: f['desktop-abort.json']['workerReleased'].__setitem__('phase', 'source')),
            ('foreign-abort-owner', lambda f,p: f['desktop-abort.json']['spec'].__setitem__('ownerEpoch', 3)),
            ('boolean-schema', lambda f,p: p['saved']['outbox'].__setitem__('schemaVersion', True)),
            ('intent-reason', lambda f,p: p['saved']['outbox']['intent'].__setitem__('reason', 'forged')),
            ('cold-exit-intent', lambda f,p: p['exited']['outbox']['intent']['binding'].__setitem__('ownerEpoch', 3)),
            ('another-gui', lambda f,p: f['gui-prepare.json']['process'].__setitem__('birth', '999')),
            ('another-supervisor', lambda f,p: f['desktop-supervisor.json']['process'].__setitem__('birth', '999')),
            ('another-receipt', lambda f,p: f['gui-prepare.saved.json']['observation']['saved'].__setitem__('savedAtMs', 201)),
            ('no-physical-exit', lambda f,p: p['exited']['outbox']['delivery']['physical'].__setitem__('exactProcessExited', False)),
            ('wrong-state-hash', lambda f,p: p.__setitem__('stateSha256', 'e'*64)),
            ('expired-gui', lambda f,p: f['gui-prepare.saved.json']['observation'].__setitem__('deadlineAtMs', 30200)),
            ('wrong-command-scope', lambda f,p: f['gui-prepare.saved.json']['state']['drafts'][0].__setitem__('workerInstanceId', 'foreign')),
            ('wrong-project-root', lambda f,p: f['gui-prepare.saved.json']['state']['workflowProfiles'][0].__setitem__('workspaceRoot', 'K:\\foreign')),
            ('lost-draft', lambda f,p: f['gui-prepare.saved.json']['state']['workflowProfiles'].pop()),
            ('lost-preferences', lambda f,p: f['gui-prepare.saved.json']['state']['notificationPreferences'].__setitem__('volumePercent', 25)),
            ('tail-before-release', lambda f,p: f['gui-prepare.waiting.json']['state']['drafts'].append(f['gui-prepare.saved.json']['state']['drafts'][0])),
            ('same-gui-reused', lambda f,p: f['gui-restored.json'].__setitem__('process', f['gui-prepare.json']['process'])),
            ('new-job-identity', lambda f,p: f['gui-prepare-process.json']['identity'].__setitem__('jobName', 'foreign')),
            ('pid-reused', lambda f,p: f['worker-process.json']['identity'].__setitem__('creationTime', 999)),
        ]
        for name, mutate in cases:
            with self.subTest(name=name):
                files, proof, source = fixture()
                mutate(files, proof)
                with self.assertRaises(ValueError):
                    gate.verify_original_chain(files.__getitem__, proof, source)


if __name__ == '__main__':
    unittest.main()
