"""Synthetic B→C graph audits. A positive fixture is not Windows evidence."""
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('pipeline_reader', Path(__file__).with_name('update-two-generations-pipeline-proof.py'))
p = importlib.util.module_from_spec(spec)
spec.loader.exec_module(p)


def encoded(value):
    return json.dumps(value, sort_keys=True, ensure_ascii=False).encode()


def fixture(*, previous=None, baseline=None, target=None, reservation=None, bootstrap=None, image_sha='a'*64, updater_schema=25):
    previous = previous or dict(context=dict(instanceId='fixture', journalIncarnation='33333333-3333-4333-8333-333333333333'),
                                worker=dict(processId=10, birth='1000', hostId='fixture-host', sessionId=1), generation='old-worker')
    context, process = previous['context'], previous['worker']
    baseline = baseline or dict(sourceCommit='b'*40, manifestSha256='b'*64)
    target = target or dict(sourceCommit='c'*40, manifestSha256='c'*64)
    reservation = reservation or dict(runtimeDirectory=r'K:\_proj-26\winbridge\runtime-test-204', runDirectory=r'K:\fixture\shutdown-main-cases')
    uid = bootstrap['reservation']['intent']['update']['updateId'] if bootstrap else '11111111-1111-4111-8111-111111111111'
    owner = bootstrap['report']['supervisor']['ownerId'] if bootstrap else '22222222-2222-4222-8222-222222222222'
    runtime = reservation['runtimeDirectory']; source_dir = reservation['runDirectory']+'\\source'
    root = dict(updateId=uid, phase='requested', revision=0, acceptedAtMs=10, updatedAtMs=10, reason=None,
                request=dict(contractVersion=1, source=target, expected=dict(baselineManifestSha256=baseline['manifestSha256'], workerConfigSha256='d'*64)))
    supervisor = dict(phase='active', revision=3, ownerId=owner, ownerEpoch=7,
                      spec=dict(updateId=uid, launchId='44444444-4444-4444-8444-444444444444',
                                worker=dict(context=context, generation=previous['generation'], process=process,
                                            build=dict(sourceDirty=False, sourceCommit=baseline['sourceCommit'], sourceManifestSha256=baseline['manifestSha256']), configSha256='d'*64)))
    if bootstrap:
        root = copy.deepcopy(bootstrap['reservation']['intent']['update'])
        supervisor = copy.deepcopy(bootstrap['report']['supervisor'])
    ws = dict(updateId=uid, instanceId=context['instanceId'], journalIncarnation=context['journalIncarnation'],
              workerGeneration=previous['generation'], updaterOwnerId=owner, updaterEpoch=supervisor['ownerEpoch'], sourceDirectory=source_dir,
              baselineManifestSha256=baseline['manifestSha256'], targetManifestSha256=target['manifestSha256'], projects=['source'])
    source = dict(schemaVersion=1, phase='verified', updateId=uid, workerSourceSpec=ws, sourceDirectory=source_dir,
                  runtimeDirectory=runtime, workerLeaseRevision=4, planSha256='e'*64, totalFiles=9)
    attempt = '55555555-5555-4555-8555-555555555555'
    build = dict(phase='completed', outcome='succeeded', exitCode=0, cleanupVerified=True,
                 spec=dict(updateId=uid, ownerId=owner, ownerEpoch=supervisor['ownerEpoch'], workerSourceSpec=ws, workerLeaseRevision=4,
                           sourceManifestSha256=target['manifestSha256'], platform='windows', requestKey='supervisor-candidate-build-v1',
                           attemptId=attempt, jobName='Global\\WinBridge-UpdateBuild-'+hashlib.sha256(attempt.encode()).hexdigest(),
                           sourceDirectory=source_dir, runtimeDirectory=runtime, command=dict(workingDirectory=source_dir)))
    files = {}
    for stream, raw in (('stdout', b''), ('stderr', 'Finished \u2713\n'.encode())):
        files['None-main33-build-'+stream+'.bin'] = raw
        build[stream] = dict(error=None, retainedBytes=len(raw), observedBytes=len(raw), sha256=hashlib.sha256(raw).hexdigest())
    blockers = [dict(kind='validation_executor'),dict(kind='validation_build')]+[dict(kind=kind, contract=contract)
        for contract in ('activation', 'controller_confirmation', 'desktop_update') for kind in ('missing_contract', 'driver_not_implemented')]
    assessment = dict(schemaVersion=1, policy='same_schema_install_v1', expectedUpdaterJournalSchema=updater_schema, blockers=blockers)
    report = dict(schemaVersion=1, queryContract=1, kind='winbridge_updater_runtime_support', buildFlavor='validation', updaterJournalSchema=updater_schema,
                  process=dict(processId=20, birth='2000', hostId='fixture-host', sessionId=1),
                  descriptor=dict(schemaVersion=1, queryContract=1, kind='winbridge_artifact', role='updater', targetOs='windows', targetArch='x86_64',
                                  build=dict(buildId='candidate-C', sourceDirty=False, sourceCommit=target['sourceCommit'], sourceManifestSha256=target['manifestSha256'])),
                  finalStateBackupContract=15, runtimePreparationContract=16, runtimeReplacementContract=17,
                  activationContract=None, controllerConfirmationContract=None, desktopUpdateContract=None)
    second = dict(bootstrap=dict(report=dict(supervisor=supervisor), reservation=dict(intent=dict(update=copy.deepcopy(root)))))
    if bootstrap:
        second['bootstrap'] = copy.deepcopy(bootstrap)
    for index, (key, stage, version, action, schema, phase) in enumerate(p.STAGES, 1):
        at = root['acceptedAtMs']+100*index
        stage_root = dict(root, phase=phase, revision=index, updatedAtMs=at)
        view = dict(schemaVersion=schema, update=stage_root, driverActive=False, driverError=None, observedAtMs=at+5)
        if index >= 3:
            view.update(source=source, sourceAppliedFiles=9)
        if index >= 4:
            view['build'] = build
        if key == 'baseline':
            view['runtimeBaseline'] = dict(phase='verified', workerProcess=process, workerImageSha256=image_sha)
        elif key == 'preimages':
            view['runtimePreimages'] = dict(phase='verified', fileCount=5, directory=runtime+'\\update\\'+uid+'\\previous-runtime')
        elif key == 'health':
            view['candidateHealth'] = dict(phase='verified', cleanupVerified=True)
        elif key == 'support':
            view['candidateSupport'] = dict(phase='checked', cleanupVerified=True, report=report, assessment=assessment)
        elif key == 'drain':
            view['candidateDrain'] = dict(phase='quiesced', confirmedCommands=3)
        elif key == 'shutdownView':
            view['candidateShutdown'] = dict(phase='exited', physicalCustodyHeld=True)
        second[key] = copy.deepcopy(view)
        prefix = 'None-generation-'+uid+'-'+stage
        files[prefix+'.json'] = encoded(view)
        intent = dict(schemaVersion=1, updateId=uid, launchId=supervisor['spec']['launchId'], expectedRevision=3,
                      contractVersion=version, action=action, requestSha256=hashlib.sha256(stage.encode()).hexdigest(),
                      dispatchAttempt=1, state='prepared_before_send')
        sent = {k:intent[k] for k in ('schemaVersion', 'updateId', 'launchId', 'action', 'requestSha256')}
        sent.update(sendCount=1, frameWritten=True, replyDiscarded=True)
        files[prefix+'-intent.json'] = encoded(intent); files[prefix+'-sent.json'] = encoded(sent)
    second['root'] = second['shutdownView']['update']
    second['admissionPolicy'] = dict(mode='isolated_native_v13', drainContract=13, productionAdmissionPassed=False,
                                    productionRefusalRequiredSeparately=True, v19DecisionAbsentBeforeNativeDrain=True, assessment=assessment)
    return (*json.loads(json.dumps([second, previous, image_sha, baseline, target, reservation])), files)


def change(root, path, value):
    parts = path.split('/')
    for part in parts[:-1]:
        root = root[int(part)] if isinstance(root, list) else root[part]
    root[int(parts[-1]) if isinstance(root, list) else parts[-1]] = value


def save_views(args):
    # Deliberately update raw exports with a forged producer claim. The reader
    # must reject its semantics, not merely a mismatch with a JSON duplicate.
    second, *_, files = args
    uid = second['bootstrap']['reservation']['intent']['update']['updateId']
    for key, stage, *_ in p.STAGES:
        files['None-generation-'+uid+'-'+stage+'.json'] = encoded(second[key])


class PipelineReader(unittest.TestCase):
    def test_source_c_single_send_and_separate_production_refusal_required(self):
        result = p.verify(*fixture())
        self.assertEqual(result['stagesVerified'], 9)
        self.assertEqual(result['singleSendTraces'], 9)
        self.assertTrue(result['sourceCVerified'])
        self.assertFalse(result['productionAdmissionPassed'])
        self.assertFalse(result['fullMain33'])

    def test_rebound_scope_incomplete_build_and_production_claims_refused(self):
        faults = [
            ('bootstrap/reservation/intent/update/phase', 'building'), ('bootstrap/reservation/intent/update/revision', True),
            ('bootstrap/reservation/intent/update/request/contractVersion', True),
            ('bootstrap/reservation/intent/update/request/source/sourceCommit', 'a'*40),
            ('bootstrap/reservation/intent/update/request/expected/baselineManifestSha256', 'c'*64),
            ('bootstrap/report/supervisor/phase', 'ready'), ('bootstrap/report/supervisor/revision', 4),
            ('bootstrap/report/supervisor/spec/worker/process/birth', '2000'),
            ('bootstrap/report/supervisor/spec/worker/context/instanceId', 'foreign'),
            ('bootstrap/report/supervisor/spec/worker/build/sourceDirty', True),
            ('baseline/runtimeBaseline/workerImageSha256', 'f'*64), ('baseline/runtimeBaseline/phase', 'pending'),
            ('preimages/runtimePreimages/fileCount', 4), ('preimages/runtimePreimages/directory', 'K:\\other'),
            ('source/source/workerSourceSpec/projects', ['bootstrap-fixture']), ('source/source/workerSourceSpec/updaterEpoch', 8),
            ('source/source/workerSourceSpec/baselineManifestSha256', 'c'*64), ('source/source/workerLeaseRevision', True),
            ('source/source/totalFiles', False), ('source/sourceAppliedFiles', 8), ('source/source/planSha256', 'X'*64),
            ('source/source/sourceDirectory', r'K:\fixture\shutdown-main-cases\None\source'),
            ('source/source/runtimeDirectory', r'K:\_proj-26\winbridge\runtime'),
            ('build/build/cleanupVerified', False), ('build/build/outcome', 'failed'), ('build/build/exitCode', True),
            ('build/build/spec/workerLeaseRevision', 5), ('build/build/spec/sourceManifestSha256', 'b'*64),
            ('build/build/spec/command/workingDirectory', 'K:\\other'), ('build/build/spec/jobName', 'Global\\foreign'),
            ('build/build/stdout/error', 'read failure'), ('build/build/stderr/retainedBytes', 0),
            ('health/candidateHealth/cleanupVerified', False), ('support/candidateSupport/report/buildFlavor', 'standard'),
            ('support/candidateSupport/report/updaterJournalSchema', 24),
            ('support/candidateSupport/report/descriptor/build/sourceCommit', 'b'*40),
            ('support/candidateSupport/report/descriptor/build/buildId', ''),
            ('support/candidateSupport/report/descriptor/role', 'worker'),
            ('support/candidateSupport/report/descriptor/targetOs', 'linux'),
            ('support/candidateSupport/report/queryContract', True),
            ('support/candidateSupport/report/process/birth', '02000'),
            ('support/candidateSupport/report/process/processId', 0),
            ('support/candidateSupport/report/process/hostId', ' '),
            ('support/candidateSupport/report/activationContract', 18), ('support/candidateSupport/assessment/blockers', []),
            ('support/candidateSupport/assessment/blockers/0/kind', 'missing_contract'),
            ('admissionPolicy/mode', 'production_v19'), ('admissionPolicy/drainContract', 19),
            ('admissionPolicy/productionAdmissionPassed', True), ('admissionPolicy/productionAdmissionPassed', 0),
            ('admissionPolicy/productionRefusalRequiredSeparately', False), ('admissionPolicy/v19DecisionAbsentBeforeNativeDrain', False),
            ('drain/candidateDrain/confirmedCommands', True), ('drain/candidateDrain/phase', 'waiting_accepted'),
            ('shutdownView/candidateShutdown/physicalCustodyHeld', False), ('shutdownView/candidateShutdown/phase', 'running'),
            ('root/updateId', '66666666-6666-4666-8666-666666666666'),
        ]
        for path, value in faults:
            args = list(fixture()); change(args[0], path, value)
            save_views(args)
            with self.subTest(path=path, value=value), self.assertRaises((ValueError, KeyError, TypeError)):
                p.verify(*args)

    def test_each_stage_requires_immutable_scope_order_and_exact_traces(self):
        for key, stage, *_ in p.STAGES:
            for field, value in (('driverActive', True), ('driverError', 'unknown'), ('schemaVersion', True),
                                 ('update/revision', -1), ('update/updatedAtMs', 0), ('observedAtMs', 0),
                                 ('update/request/source/sourceCommit', 'd'*40)):
                args = list(fixture()); change(args[0][key], field, value)
                save_views(args)
                with self.subTest(stage=stage, field=field), self.assertRaises((ValueError, KeyError, TypeError)):
                    p.verify(*args)
            args = list(fixture()); name = 'None-generation-'+args[0]['root']['updateId']+'-'+stage
            for suffix in ('.json', '-intent.json', '-sent.json'):
                missing = copy.deepcopy(args); del missing[-1][name+suffix]
                with self.subTest(stage=stage, missing=suffix), self.assertRaises(KeyError):
                    p.verify(*missing)
            for suffix, field, value in (('-intent.json', 'dispatchAttempt', 2), ('-intent.json', 'contractVersion', 19),
                                         ('-intent.json', 'expectedRevision', True), ('-intent.json', 'updateId', 'foreign'),
                                         ('-sent.json', 'sendCount', 2), ('-sent.json', 'requestSha256', '0'*64),
                                         ('-sent.json', 'replyDiscarded', False), ('-sent.json', 'frameWritten', 1)):
                bad = copy.deepcopy(args); trace = json.loads(bad[-1][name+suffix]); trace[field] = value
                bad[-1][name+suffix] = encoded(trace)
                with self.subTest(stage=stage, suffix=suffix, field=field), self.assertRaises(ValueError):
                    p.verify(*bad)

    def test_actual_compiler_streams_cannot_be_missing_or_replaced(self):
        for stream in ('stdout', 'stderr'):
            name = 'None-main33-build-'+stream+'.bin'
            for raw in (None, b'other output', b' '*(16*1024*1024+1)):
                args = list(fixture())
                if raw is None:
                    del args[-1][name]
                else:
                    args[-1][name] = raw
                with self.subTest(stream=stream, replacement=raw is not None), self.assertRaises((KeyError, ValueError)):
                    p.verify(*args)


if __name__ == '__main__':
    unittest.main()
