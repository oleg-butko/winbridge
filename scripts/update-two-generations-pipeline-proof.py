"""Independent source-C/native-v13 pipeline component; not a full Main33 pass."""
import hashlib
import importlib.util
from pathlib import Path
import re


def load(name, file):
    spec = importlib.util.spec_from_file_location(name, Path(__file__).with_name(file))
    module = importlib.util.module_from_spec(spec); spec.loader.exec_module(module)
    return module


f = load('pipeline_finalization', 'update-activation-finalization-proof.py')
traces = load('pipeline_traces', 'update-native-trace-proof.py')
need = f.need
STAGES = (
    ('baseline', '01-baseline', 7, 'capture_runtime_baseline', 2, 'requested'),
    ('preimages', '02-preimages', 8, 'archive_runtime_preimages', 3, 'requested'),
    ('source', '03-source', 2, 'prepare_source', 1, 'building'),
    ('build', '04-build', 3, 'build_candidate', 1, 'building'),
    ('artifacts', '05-artifacts', 5, 'verify_candidate_artifacts', 1, 'validating_candidate'),
    ('health', '06-health', 10, 'validate_candidate_health', 4, 'candidate_verified'),
    ('support', '07-support', 18, 'capture_candidate_support', 10, 'candidate_verified'),
    ('drain', '08-drain', 13, 'drain_candidate', 5, 'quiesced'),
    ('shutdownView', '09-shutdown', 15, 'shutdown_candidate_for_backup', 7, 'replacing'),
)


def same(a, b):
    return f.canonical(a) == f.canonical(b)


def sha(value):
    return type(value) is str and re.fullmatch(r'[0-9a-f]{64}', value) is not None


def read_json(files, name):
    value = traces.read_json(files, name)
    f.service.strict(value); f.controller.typed(value)
    return value


def verify(second, previous_binding, previous_image_sha256, baseline, target, reservation, files, *, updater_schema=25):
    f.service.strict(second); f.controller.typed(second)
    boot = second['bootstrap']; supervisor = boot['report']['supervisor']
    requested = boot['reservation']['intent']['update']; uid = requested['updateId']
    need(f.uuid_string(uid) and requested['phase'] == 'requested' and f.integer(requested['revision'], 0)
         and f.integer(requested['request']['contractVersion'], 1)
         and requested['request']['source'] == target and baseline != target and sha(previous_image_sha256),
         'Second pipeline lost its Requested C or loaded B pin')
    need(requested['request']['expected']['baselineManifestSha256'] == baseline['manifestSha256'], 'Source baseline rebound to C')
    worker = supervisor['spec']['worker']
    need(supervisor['phase'] == 'active' and f.integer(supervisor['revision'], 3) and supervisor['spec']['updateId'] == uid
         and same(worker['context'], previous_binding['context']) and same(worker['process'], previous_binding['worker'])
         and worker['generation'] == previous_binding['generation'] and worker['build']['sourceDirty'] is False
         and worker['build']['sourceCommit'] == baseline['sourceCommit'] and worker['build']['sourceManifestSha256'] == baseline['manifestSha256']
         and worker['configSha256'] == requested['request']['expected']['workerConfigSha256'], 'Pipeline not bound to original Active B/W1')
    prefix = 'None-generation-'+uid+'-'
    immutable = {k:v for k,v in requested.items() if k not in ('phase', 'revision', 'updatedAtMs', 'reason')}
    last_revision, last_time = 0, requested['acceptedAtMs']
    for key, stage, version, action, schema, phase in STAGES:
        view = second[key]; root = view['update']
        need(f.integer(view['schemaVersion'], schema) and root['phase'] == phase
             and view['driverActive'] is False and view['driverError'] is None
             and same({k:v for k,v in root.items() if k not in ('phase','revision','updatedAtMs','reason')}, immutable)
             and f.integer(root['revision']) and root['revision'] >= last_revision
             and f.integer(root['updatedAtMs']) and root['updatedAtMs'] >= last_time
             and f.integer(view['observedAtMs']) and view['observedAtMs'] >= root['updatedAtMs'],
             'Second pipeline scope/order/incomplete driver: '+stage)
        need(same(read_json(files, prefix+stage+'.json'), view), 'Saved typed stage differs: '+stage)
        intent = read_json(files, prefix+stage+'-intent.json')
        sent = read_json(files, prefix+stage+'-sent.json')
        need(set(intent) == {'schemaVersion','updateId','launchId','expectedRevision','contractVersion','action','requestSha256','dispatchAttempt','state'}
             and f.integer(intent['schemaVersion'], 1) and intent['updateId'] == uid
             and intent['launchId'] == supervisor['spec']['launchId'] and f.integer(intent['expectedRevision'], supervisor['revision'])
             and f.integer(intent['contractVersion'], version) and intent['action'] == action
             and sha(intent['requestSha256']) and f.integer(intent['dispatchAttempt'], 1) and intent['state'] == 'prepared_before_send',
             'Missing/scoped single-dispatch intent: '+stage)
        need(set(sent) == {'schemaVersion','updateId','launchId','action','requestSha256','sendCount','frameWritten','replyDiscarded'}
             and f.integer(sent['schemaVersion'], 1) and sent['updateId'] == uid
             and sent['launchId'] == intent['launchId'] and sent['action'] == action
             and sent['requestSha256'] == intent['requestSha256'] and f.integer(sent['sendCount'], 1)
             and sent['frameWritten'] is True and sent['replyDiscarded'] is True, 'Lost ACK caused absent/repeated/mis-scoped send: '+stage)
        last_revision, last_time = root['revision'], root['updatedAtMs']
    need(same(second['root'], second['shutdownView']['update']), 'Replacing root changed before backup')
    base = second['baseline']['runtimeBaseline']
    need(base['phase'] == 'verified' and same(base['workerProcess'], previous_binding['worker'])
         and base['workerImageSha256'] == previous_image_sha256, 'Baseline is not actual loaded W1')
    preimages = second['preimages']['runtimePreimages']
    runtime = f.windows_path(reservation['runtimeDirectory'])
    source_root = f.windows_path(reservation['runDirectory'])/'source'
    need(preimages['phase'] == 'verified' and f.integer(preimages['fileCount'], 5)
         and f.windows_path(preimages['directory']) == runtime/'update'/uid/'previous-runtime', 'No complete B preimages')
    source = second['source']['source']; ws = source['workerSourceSpec']
    expected_ws = dict(updateId=uid, instanceId=previous_binding['context']['instanceId'],
        journalIncarnation=previous_binding['context']['journalIncarnation'], workerGeneration=previous_binding['generation'],
        updaterOwnerId=supervisor['ownerId'], updaterEpoch=supervisor['ownerEpoch'], sourceDirectory=ws['sourceDirectory'],
        baselineManifestSha256=baseline['manifestSha256'], targetManifestSha256=target['manifestSha256'], projects=['source'])
    need(f.integer(source['schemaVersion'], 1) and source['phase'] == 'verified' and source['updateId'] == uid
         and same(ws, expected_ws) and f.windows_path(ws['sourceDirectory']) == source_root
         and f.windows_path(source['sourceDirectory']) == source_root and f.windows_path(source['runtimeDirectory']) == runtime
         and sha(source['planSha256']) and f.integer(source['totalFiles']) and source['totalFiles'] <= 2**32-1,
         'Source transaction escaped B→C/source lease scope')
    for key in ('source', 'build', 'artifacts', 'health', 'support', 'drain', 'shutdownView'):
        need(same(second[key]['source'], source) and f.integer(second[key]['sourceAppliedFiles'], source['totalFiles']), 'Source history changed: '+key)
    build = second['build']['build']; spec = build['spec']
    need(build['phase'] == 'completed' and build['outcome'] == 'succeeded' and f.integer(build['exitCode'], 0)
         and build['cleanupVerified'] is True and spec['updateId'] == uid
         and spec['ownerId'] == supervisor['ownerId'] and spec['ownerEpoch'] == supervisor['ownerEpoch']
         and same(spec['workerSourceSpec'], ws) and f.integer(source['workerLeaseRevision'])
         and f.integer(spec['workerLeaseRevision'], source['workerLeaseRevision'])
         and spec['sourceManifestSha256'] == target['manifestSha256'] and spec['platform'] == 'windows'
         and spec['requestKey'] == 'supervisor-candidate-build-v1' and f.uuid_string(spec['attemptId'])
         and spec['jobName'] == 'Global\\WinBridge-UpdateBuild-'+hashlib.sha256(spec['attemptId'].encode()).hexdigest()
         and f.windows_path(spec['sourceDirectory']) == source_root and f.windows_path(spec['runtimeDirectory']) == runtime
         and f.windows_path(spec['command']['workingDirectory']) == source_root, 'Compiler not bound to C/source/owner or cleanup')
    for key in ('build', 'artifacts', 'health', 'support', 'drain', 'shutdownView'):
        need(same(second[key]['build'], build), 'Completed compiler record changed: '+key)
    for stream in ('stdout', 'stderr'):
        output = build[stream]; raw = files['None-main33-build-'+stream+'.bin']
        need(type(raw) is bytes and len(raw) <= 16*1024*1024 and output['error'] is None
             and f.integer(output['retainedBytes'], len(raw)) and f.integer(output['observedBytes'])
             and output['observedBytes'] >= len(raw) and hashlib.sha256(raw).hexdigest() == output['sha256'], 'Actual compiler output differs: '+stream)
    health = second['health']['candidateHealth']
    need(health['phase'] == 'verified' and health['cleanupVerified'] is True, 'Candidate health incomplete')
    support = second['support']['candidateSupport']; report = support['report']; assessment = support['assessment']
    descriptor = report['descriptor']; process = report['process']
    need(support['phase'] == 'checked' and support['cleanupVerified'] is True and report['buildFlavor'] == 'validation'
         and f.integer(report['schemaVersion'], 1) and f.integer(report['queryContract'], 1)
         and report['kind'] == 'winbridge_updater_runtime_support' and f.integer(report['updaterJournalSchema'], updater_schema)
         and f.integer(descriptor['schemaVersion'], 1) and f.integer(descriptor['queryContract'], 1)
         and descriptor['kind'] == 'winbridge_artifact' and descriptor['role'] == 'updater'
         and descriptor['targetOs'] == 'windows' and descriptor['targetArch'] == 'x86_64'
         and type(descriptor['build']['buildId']) is str and bool(descriptor['build']['buildId'])
         and descriptor['build']['sourceDirty'] is False
         and descriptor['build']['sourceCommit'] == target['sourceCommit']
         and descriptor['build']['sourceManifestSha256'] == target['manifestSha256']
         and type(process['processId']) is int and 0 < process['processId'] <= 2**32-1
         and type(process['sessionId']) is int and 0 <= process['sessionId'] <= 2**32-1
         and type(process['hostId']) is str and bool(process['hostId'].strip()) and len(process['hostId']) <= 128
         and type(process['birth']) is str and re.fullmatch(r'[1-9][0-9]*', process['birth']) is not None
         and int(process['birth']) <= 2**64-1, 'Support did not query the exact C')
    blockers = [dict(kind='validation_executor'),dict(kind='validation_build')]+[dict(kind=kind,contract=contract)
        for contract in ('activation','controller_confirmation','desktop_update') for kind in ('missing_contract','driver_not_implemented')]
    need(same(assessment, dict(schemaVersion=1,policy='same_schema_install_v1',expectedUpdaterJournalSchema=updater_schema,blockers=blockers))
         and same([report[k] for k in ('finalStateBackupContract','runtimePreparationContract','runtimeReplacementContract','activationContract','controllerConfirmationContract','desktopUpdateContract')],
                  [15,16,17,None,None,None]), 'Production blockers were hidden/fabricated')
    need(same(second['admissionPolicy'], dict(mode='isolated_native_v13',drainContract=13,productionAdmissionPassed=False,
         productionRefusalRequiredSeparately=True,v19DecisionAbsentBeforeNativeDrain=True,assessment=assessment)), 'Native proof overstates production admission')
    need(second['drain']['candidateDrain']['phase'] == 'quiesced' and f.integer(second['drain']['candidateDrain']['confirmedCommands'], 3)
         and second['shutdownView']['candidateShutdown']['phase'] == 'exited'
         and second['shutdownView']['candidateShutdown']['physicalCustodyHeld'] is True, 'No exact drain/quiesced/shutdown custody')
    return dict(stagesVerified=9, singleSendTraces=9, sourceCVerified=True, productionAdmissionPassed=False, fullMain33=False)
