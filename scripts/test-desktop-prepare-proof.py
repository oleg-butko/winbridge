#!/usr/bin/env python3
"""Data-only verifier regressions. These fixtures do not prove native behavior."""
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('gui_gate', Path(__file__).with_name('validate-desktop-prepare-native.py'))
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)


def fixture():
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
                   ownerId='owner', ownerEpoch=2, desktop=desktop, admittedAtMs=100, deadlineAtMs=30100)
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
    proof = dict(requestId='request', saved=dict(outbox=outbox, launchId='launch'),
                 exited=dict(outbox=finished, launchId='launch'), stateSha256='d'*64, sourceBuild=build)
    command = dict(workerInstanceId=worker['context']['instanceId'], projectId='source',
                   workspaceRoot='K:\\fixture\\source', executable='cmd.exe', argumentsJson='["echo", "保存 🚀"]')
    profile = lambda name, raw: dict(workerInstanceId=worker['context']['instanceId'], projectId='source',
                                    workspaceRoot=command['workspaceRoot'], name=name, parametersJson=raw)
    state = dict(drafts=[command], deliveryDrafts=[dict(workerInstanceId=worker['context']['instanceId'],
        projectId='secondary', workspaceRoot='K:\\fixture\\desktop-case\\secondary-доставка-🧪')],
        workflowProfiles=[profile('保存', '{"profile":true}'), profile('', '{"draft":')],
        notificationPreferences=dict(volumePercent=37))
    files = {'desktop-abort.json':dict(phase='completed', cleanupVerified=True, spec=dict(updateId='update', ownerId='owner', ownerEpoch=2, originalPhase='candidate_verified'), workerReleased=dict(phase='released')),
             'desktop-supervisor.json':dict(spec=dict(launchId='launch', updateId='update', worker=worker),
                process=supervisor, ownerId='owner', ownerEpoch=2),
             'gui-prepare.json':dict(process=gui, expectedArguments=command['argumentsJson'],
                expectedName='保存', expectedProfile='{"profile":true}', expectedDraft='{"draft":'),
             'gui-prepare.saved.json':dict(state=state, observation=dict(requestId='request',
                intentSha256=intent['intentSha256'], sessionId='session', phase='saved', saved=receipt,
                error=None, deadlineAtMs=30100)),
             'gui-prepare.waiting.json':dict(state=dict(drafts=[])),
             'gui-restored.json':dict(state=state, process=restored)}
    for name, process in [('gui-prepare', gui), ('gui-restored', restored), ('worker', parent)]:
        files[name+'-process.json'] = dict(pid=process['processId'], jobName=name,
            identity=dict(processId=process['processId'], creationTime=int(process['birth']),
                          hostId=process['hostId'], sessionId=1, jobName=name))
    # Serialize each public document separately, as the native publisher does.
    return json.loads(json.dumps(files)), json.loads(json.dumps(proof)), source


class Proof(unittest.TestCase):
    def test_matching_data_only_chain(self):
        files, proof, source = fixture()
        gate.verify_original_chain(files.__getitem__, proof, source)

    def test_foreign_or_incomplete_facts_are_rejected_with_success_flags_unchanged(self):
        cases = [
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
