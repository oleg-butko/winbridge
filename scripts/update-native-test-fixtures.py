"""Synthetic native-report builders for reader tests ONLY.

These constructors never load saved Windows reports, launch a process, write a
file, or issue a grant. Readers must not import this module in actual audits.
"""
import copy
import hashlib
import importlib.util
import json
import sqlite3
from pathlib import Path, PureWindowsPath
import uuid


def load(name, file):
    spec = importlib.util.spec_from_file_location(name, Path(__file__).with_name(file))
    module = importlib.util.module_from_spec(spec); spec.loader.exec_module(module)
    return module


keeper_fixture = load('native_fixture_keeper', 'test-update-activation-keeper-proof.py')
pipeline_fixture = load('native_fixture_pipeline', 'test-update-two-generations-pipeline-proof.py')
queue_fixture = load('native_fixture_queue', 'test-update-two-generations-queue-proof.py')
sentinel_reader = load('native_fixture_sentinel', 'update-two-generations-sentinel-proof.py')
f = keeper_fixture.p.f
uid = lambda n: str(uuid.UUID(int=n))


def encoded(value):
    return json.dumps(value, sort_keys=True, ensure_ascii=False).encode()


def detach(value):
    return json.loads(json.dumps(value))


def bootstrap(first, target, following, process):
    old = first['activationKeeper']; binding = old['first']['binding']
    at = old['role']['updatedAtMs']+100
    launch, owner, child_owner = (str(uuid.uuid4()) for _ in range(3))
    epoch = old['newOwner']['ownerEpoch']+1
    config = first['activationFinalization']['record']['state']['receipt']['compatibility']['workerConfigSha256']
    request = dict(contractVersion=1, idempotencyKey='synthetic-main33-next', source=target,
        expected=dict(installationId=old['before']['installationId'], scopeSha256=old['before']['scopeSha256'],
                      workerBuildId=old['infoAfter']['build']['buildId'], workerConfigSha256=config,
                      baselineManifestSha256=old['infoAfter']['build']['sourceManifestSha256']))
    root = dict(updateId=following, request=request, phase='requested', revision=0, acceptedAtMs=at, updatedAtMs=at, reason=None)
    worker = dict(context=binding['context'], generation=binding['generation'], process=binding['worker'], build=old['infoAfter']['build'], configSha256=config)
    spec = dict(updateId=following, launchId=launch, parent=binding['worker'], imageSha256='b'*64,
                imageIdentity='synthetic-B-image', excludedDomain='synthetic-task-domain', worker=worker)
    def record(phase, revision, offset, owned=False):
        return dict(schemaVersion=1, spec=spec, phase=phase, revision=revision, process=process,
                    ownerEpoch=epoch+1 if owned else None, ownerId=child_owner if owned else None, updatedAtMs=at+offset)
    intent = dict(previous=binding, update=root, launchId=launch, parentOwnerId=owner, parentEpoch=epoch, preparedAtMs=at,
                  updaterBuild=dict(version='0.2.0',buildId='synthetic-C-helper',sourceDirty=False,
                                    sourceCommit=target['sourceCommit'],sourceManifestSha256=target['manifestSha256']),
                  image=dict(sha256='b'*64, bytes=10, fileIdentity='synthetic-B-image'), excludedDomain=dict(jobName='synthetic-task-domain'))
    active = record('active',3,6,True)
    start = dict(phase='created', process=process, launchId=launch, expiresAtMs=at+10000)
    names = ['fresh_updater','prepare','admit','start','spawned','release_owner','ready_confirmed','handoff']
    values = [dict(queried=True), dict(phase='files_prepared'), dict(knownOriginalCommit=True), start,
              record('spawned',1,2), dict(writerClosed=True,ownerReleased=True), record('ready',2,5,True), active]
    report = dict(schemaVersion=1, kind='active_worker_bootstrap_validation', passed=True, error=None,
                  worker=binding['worker'], generation=binding['generation'], context=binding['context'], request=request,
                  build=old['infoAfter']['build'], originalRetained=False, originalPhase=None, startAttempted=True,
                  phases=[dict(name=n,elapsedMs=1,data=d) for n,d in zip(names,values)], supervisor=active,
                  bootstrapCreationProved=True, updaterWorkflowProved=False, installedRuntimeApplied=False, windowsOpened=False)
    return detach(dict(report=report, request=request, image=dict(sha256='b'*64,bytes=10),
        reservation=dict(intent=intent,supervisor=dict(spec=spec)), beforeEffects=[dict(schemaVersion=25,ownerEpoch=epoch+1),root],
        originalKeeperAliveAtHandoff=True, outsideOriginalJob=True, outsideTaskDomain=True, insideFixtureGuardian=True, bootstrapCreationProved=True))


def source_case(*, target, worker, coordinator, worker_epoch, owner_epoch, update_id, launch_id, owner_id,
                generation, at_offset=0, session_id=None):
    case = keeper_fixture.base.base.fixture()
    original = case['activationLifetime']['record']['command']['binding']
    context = original['compatibility']['context']
    mapping = {original['updateId']:update_id, original['launchId']:launch_id, original['updaterOwnerId']:owner_id,
               original['compatibility']['generation']:generation,
               uid(8):session_id or uid(8),
               'a'*40:target['sourceCommit'], 'b'*64:target['manifestSha256'],
               original['jobName']:'Global\\WinBridge-Activation-'+hashlib.sha256(update_id.encode()).hexdigest()}
    old_worker = original['compatibility']['identity']['process']; old_coordinator = original['keeper']
    def transform(value):
        if isinstance(value, dict):
            if value == old_worker:
                return copy.deepcopy(worker)
            if value == old_coordinator:
                return copy.deepcopy(coordinator)
            result = {k:(v+at_offset if k.endswith('AtMs') and type(v) is int else transform(v)) for k,v in value.items()}
            for key in ('updaterEpoch','ownerEpoch'):
                if key in result:
                    result[key] = owner_epoch
            if set(result) == {'incarnation','epoch','fingerprintSha256'}:
                result.update(epoch=worker_epoch, fingerprintSha256=hashlib.sha256(str(worker_epoch).encode()).hexdigest())
            return result
        if isinstance(value, list):
            return [transform(v) for v in value]
        return mapping.get(value,value) if type(value) is str else value
    case = transform(case)
    local = case['activationWriter']['record']; local['local']['identity']['image'] = dict(sha256=hashlib.sha256(generation.encode()).hexdigest())
    local['stateOwned']['observedAtMs'] = 80+at_offset
    local['intent']['context']['workerState'] = dict(stateDirectory=r'K:\fixture\state')
    local['intent']['source'].update(runtimeIdentity='synthetic-runtime', updaterConfigSha256='c'*64)
    assert case['activationLifetime']['record']['command']['binding']['compatibility']['context'] == context
    return case


def writer_history(case, rows, files, source, *, scope):
    writer = case['activationWriter']; after = case['activationFinalization']['record']['state']['receipt']['authority']
    before = dict(after, epoch=after['epoch']-1, fingerprintSha256=hashlib.sha256(str(after['epoch']-1).encode()).hexdigest())
    snapshot = dict(sha256='e'*64, tasks=len(rows), output=sum(len(r['output']) for r in rows))
    writer.update(workerAuthorityBefore=before, workerAuthorityAfter=after, oldCachedAuthorityRefused=True,
                  actualWorkerReceipt=dict(authority=after, committedAtMs=1000), preservedRowsBefore=snapshot,
                  preservedRowsAfter=copy.deepcopy(snapshot), normalHistory=rows,
                  resourcePolicyReconciliation=dict(schemaVersion=1, normalizedColumn='resource_policy.epoch',
                                                   beforeEpoch=before['epoch'], afterEpoch=after['epoch'], policyUnchanged=True))
    case['beforeReplacement']['finalStateBackup'] = dict(record=dict(report=dict(sourceAuthority=before)))
    local = writer['record']; offset = local['intent']['admittedAtMs']-10
    command = dict(commandId=str(uuid.uuid4()), issuedAtMs=95+offset)
    writer['actualWorkerReceipt']['committedAtMs'] = 1000+offset
    writer['writerRecord'] = dict(command=command)
    held = dict(local, revision=5, updatedAtMs=70+offset)
    owned = dict(local, revision=6)
    writer['history'] = [None]*5+[held,owned]
    saved = local['intent']['source']
    public_input = dict(schemaVersion=1, kind='winbridge_activation_process_validation', updateId=saved['updateId'],
        launchId=saved['launchId'], ownerId=saved['ownerId'], ownerEpoch=saved['ownerEpoch'], attemptId=local['intent']['attemptId'],
        runtimeIdentity=saved['runtimeIdentity'], updaterConfigSha256=saved['updaterConfigSha256'], stateTraceOnly=True)
    raw = f.canonical(public_input).decode()
    common = dict(schemaVersion=1, processId=local['intent']['context']['supervisor']['processId'],
        build=dict(sourceCommit=source['sourceCommit'], sourceManifestSha256=source['manifestSha256'], sourceDirty=False),
        input=public_input, inputEncoded=raw, inputSha256=hashlib.sha256(raw.encode()).hexdigest())
    prefix = 'None-' if scope is None else 'None-generation-'+scope+'-'
    for phase, available, at in (('before_release',False,71+offset), ('after_release',True,72+offset)):
        marker = dict(common, kind='activation_state_lock_boundary', phase=phase, record=held, lockAvailable=available,
                      observedState=local['intent']['context']['workerState'], observedAtMs=at,
                      recordSha256=f.digest('winbridge.activation.barrier.record.v1',held),
                      handoffRecordSha256=f.digest('winbridge.activation.state-handoff.v1',held))
        files[prefix+'activation-state-'+phase+'.json'] = encoded(marker)
    marker = dict(common, kind='activation_writer_before_send', record=owned, observedAtMs=96+offset,
                  recordSha256=f.digest('winbridge.activation.barrier.record.v1',owned), commandId=command['commandId'],
                  commandSha256=f.digest('winbridge.activation.writer-command.v1',command))
    files[prefix+'activation-writer-before-send.json'] = encoded(marker)


def production_refusal(source, target, expected_root):
    """Construct the complete passive support ledger, including blocked v19."""
    update_id, launch_id, attempt_id, owner_id = (str(uuid.uuid4()) for _ in range(4))
    runtime = str(PureWindowsPath(expected_root)/'support-main-cases'/'None'/'runtime')
    build = dict(sourceCommit=source['sourceCommit'],sourceManifestSha256=source['manifestSha256'],sourceDirty=False,buildId='synthetic-source-A')
    candidate_build = dict(sourceCommit=target['sourceCommit'],sourceManifestSha256=target['manifestSha256'],sourceDirty=False,buildId='synthetic-candidate-C')
    def descriptor(build):
        return dict(schemaVersion=1,queryContract=1,kind='winbridge_artifact',role='updater',targetOs='windows',targetArch='x86_64',build=build)
    context = dict(instanceId='synthetic-refusal',journalIncarnation=str(uuid.uuid4()))
    process = dict(hostId='c'*64,sessionId=1,processId=50,birth='5000')
    worker_process = dict(process,processId=51,birth='5100')
    worker = dict(process=worker_process,context=context,generation=str(uuid.uuid4()),build=build,configSha256='8'*64)
    root = dict(updateId=update_id,phase='candidate_verified',revision=6,request=dict(source=target,
        expected=dict(installationId=str(uuid.uuid4()),scopeSha256='c'*64)))
    sup = dict(ownerId=owner_id,ownerEpoch=2,spec=dict(launchId=launch_id,runtimeDirectory=runtime,
        configPath=runtime+'\\winbridge-update.local.json',imagePath=runtime+'\\update\\'+update_id+'\\supervisor\\winbridge-update.exe',
        configSha256='a'*64,imageSha256='b'*64))
    drivers = dict(schemaVersion=1,buildFlavor='standard',finalStateBackup=15,runtimePreparation=16,runtimeReplacement=17,
                   activation=None,controllerConfirmation=None,desktopUpdate=None)
    intent = dict(updateId=update_id,installationId=root['request']['expected']['installationId'],scopeSha256='c'*64,
        attemptId=attempt_id,launchId=launch_id,ownerId=owner_id,ownerEpoch=2,parentRevision=6,expectedUpdaterJournalSchema=25,
        configSha256='a'*64,supervisorImageSha256='b'*64,sourceSha256='c'*64,healthSha256='d'*64,artifactsSha256='e'*64,
        workerConfig=dict(path=runtime+'\\winbridge-worker.local.json',sha256='8'*64),
        image=dict(path=runtime+'\\update\\'+update_id+'\\candidate\\payload\\winbridge-update.exe',sha256='9'*64),
        descriptor=descriptor(candidate_build),executor=descriptor(build),drivers=drivers,admittedAtMs=100)
    command = dict(executable=intent['image']['path'],arguments=['--runtime-support'],timeoutMs=10000,
                   workingDirectory=str(PureWindowsPath(intent['image']['path']).parent))
    probe = dict(command=command,process=process,jobName='Global\\WinBridge-UpdaterSupport-'+'f'*64,
                 resumeGranted=True,resumeAcknowledged=True,cleanup=dict(process=process,jobName='Global\\WinBridge-UpdaterSupport-'+'f'*64,
                    creationConfirmed=True,resumeRequested=True,treeEmpty=True,captureComplete=True,noProcessCreated=False,
                    outputExceeded=False,exitCode=0,failure=None))
    report = dict(schemaVersion=1,queryContract=1,kind='winbridge_updater_runtime_support',process=process,
        descriptor=descriptor(candidate_build),updaterJournalSchema=25,buildFlavor='standard',finalStateBackupContract=15,
        runtimePreparationContract=16,runtimeReplacementContract=17,activationContract=None,controllerConfirmationContract=None,desktopUpdateContract=None)
    assessment = dict(schemaVersion=1,policy='same_schema_install_v1',expectedUpdaterJournalSchema=25,
        blockers=[dict(kind=kind,contract=contract) for contract in ('activation','controller_confirmation','desktop_update')
                  for kind in ('missing_contract','driver_not_implemented')])
    image = dict(path=runtime+'\\winbridge-worker.exe',sha256='1'*64)
    final = dict(schemaVersion=1,kind='worker_runtime_compatibility',context=context,generation=worker['generation'],
        workerConfigSha256='8'*64,workerConfigSchema=1,protocolVersion=1,workerJournalSchema=19,updaterJournalSchema=25,observedAtMs=110,
        identity=dict(process=worker_process,descriptor=dict(build=build,role='worker'),image=image))
    result = dict(outcome='checked',report=report,assessment=assessment,finalWorker=final,completedAtMs=120,reason='Required production drivers not implemented')
    record = dict(schemaVersion=1,revision=5,intent=intent,phase='finished',probe=probe,result=result)
    history = []
    for index, phase in enumerate(('admitted','creating','resume_granted','running','captured','finished')):
        p = None if index == 0 else dict(probe,process=None if index == 1 else process,
            resumeGranted=index>=2,resumeAcknowledged=index>=3,cleanup=probe['cleanup'] if index>=4 else None)
        history.append(dict(record,revision=index,phase=phase,probe=p,result=result if index==5 else None))
    view = dict(phase='checked',revision=5,attemptId=attempt_id,command=command,process=process,report=report,assessment=assessment,cleanupVerified=True,reason=None)
    after = dict(update=root,schemaVersion=10,driverActive=False,driverError=None,candidateSupport=view)
    cold = dict(after,update=dict(root,phase='failed_before_cutover'),schemaVersion=11)
    decision_record = dict(schemaVersion=1,updateId=update_id,attemptId=str(uuid.uuid4()),supportAttemptId=attempt_id,supportRevision=5,
        supportSha256=hashlib.sha256(b'winbridge.compatible-drain.support.v1\n'+f.canonical(record)).hexdigest(),
        ownerId=owner_id,ownerEpoch=2,parentRevision=6,decidedAtMs=121,decision=dict(kind='blocked',outcome='checked',assessment=assessment))
    decision = dict(phase='blocked',attemptId=decision_record['attemptId'],supportAttemptId=attempt_id,supportRevision=5,
                   drainAttemptId=None,decidedAtMs=121,assessment=assessment,reason=result['reason'])
    gate_view = dict(after,schemaVersion=11,compatibleDrain=decision)
    cold['compatibleDrain'] = decision
    before = dict(kind='candidate_support_main_before_cleanup',passed=True,normalMain=True,normalServe=True,requestShutdownCount=0,
        lostAckSentOnce=True,legacyHealthFieldAbsent=True,runtimeApplied=False,installedRuntimeApplied=False,windowsOpened=False,
        productionDrainEnforced=True,before=dict(update=root),after=after,duplicate=after,record=record,supervisor=sup,worker=worker,
        sourceLease=dict(phase='source_held',revision=1,spec=dict(updateId=update_id,instanceId=context['instanceId'],
            journalIncarnation=context['journalIncarnation'],workerGeneration=worker['generation'],updaterOwnerId=owner_id,
            updaterEpoch=2,targetManifestSha256=target['manifestSha256'])),
        compatible=dict(record=decision_record,view=gate_view,duplicate=gate_view,legacyFallbackRejected=True,beginDrainCount=0))
    return detach(dict(schemaVersion=1,kind='compatible_drain_main_native_proof',platform='windows',passed=True,target=target,build=build,
        runtimeApplied=False,installedRuntimeApplied=False,windowsOpened=False,productionDrainEnforced=True,actualNormalIpc=True,oldRuntimeUnchanged=True,
        beforeCleanup=before,record=record,coldRecord=record,coldView=cold,normalIpcGeneration=worker['generation'],normalIpcBuild=build,history=history,
        oldRuntimeImages=[image]+[dict(path=runtime+'\\'+n) for n in ('winbridge-fixture.exe','winbridge-desktop.exe','winbridge-update.exe')],
        cleanup=dict(abort=dict(phase='completed'),supportUnchanged=True,requestShutdownCount=0,fixtureCleanupStop=True),
        ownedFixtureJob=sentinel_reader.identity(worker_process,'WinBridge-support-main-validation-'+str(uuid.uuid4())),
        ownedJobEmpty=True,originalMainExited=True,readersFinished=True))


def sentinel(first, second, reservation, old_image, files, marker_sha):
    previous = first['activationKeeper']['first']['binding']; following = second['activationKeeper']['first']['binding']
    job1, job2 = first['activationWriter']['actualJob'], second['activationWriter']['actualJob']
    guardian = 'WinBridge-shutdown-main-validation-'+str(uuid.uuid4())
    own_name = 'WinBridge-shutdown-sentinel-validation-'+str(uuid.uuid4())
    process = dict(previous['worker'],processId=444,birth='44400')
    own = sentinel_reader.identity(process,own_name)
    directory = str(PureWindowsPath(reservation['runDirectory'])/'None'/'sentinel-fixture')
    image = dict(old_image,path=directory+'\\winbridge-fixture.exe',fileIdentity='synthetic-sentinel-copy')
    def view(stage,jobs):
        value = dict(schemaVersion=1,stage=stage,process=process,identity=own,image=image,alive=True,ownJobMembership=True,outsideJobs=jobs)
        files['None-sentinel-'+stage+'.json'] = encoded(value)
        return value
    views = dict(beforeSecondWorkflow=view('before-second-workflow',[guardian,job1['jobName']]),
        afterPreviousKeeperExit=view('after-previous-keeper-exit',[guardian]),
        afterSecondKeeper=view('after-second-keeper',[guardian,job2['jobName']]))
    retired = dict(schemaVersion=1,survived=view('after-main-guardian-cleanup',[guardian]),identity=own,
        processExited=True,jobEmpty=True,readersFinished=True,originalOwnerCleanupOnly=True)
    files['None-sentinel-retired.json'] = encoded(retired)
    files['None-sentinel-before-resume.json'] = encoded(dict(schemaVersion=1,image=image,identity=own,process=process,
        mainJob=guardian,outsideMainJob=True,command=dict(executable=image['path'],arguments=['long'],workingDirectory=directory,timeoutMs=5400000)))
    event = dict(event='original_keeper_exit',keeperPid=previous['coordinator']['processId'],workerPid=previous['worker']['processId'],
        successorReadyKnown=True,workerAlive=False,jobTreeEmpty=True,readersFinished=True,outputIncomplete=False,outputReadFailed=False)
    files['None-supervisor-stderr.log'] = b'WinBridge keeper '+encoded(event)+b'\n'
    files['None-main33-sentinel-runs.log'] = b'444 long\r\n'
    files['None-sentinel-stdout.log'] = b'fixture pid=444 mode=long\nheartbeat pid=444\n'
    files['None-sentinel-stderr.log'] = b''
    second.update(sentinel=views,sentinelRetirement=retired,previousKeeperExit=event,previousJob=job1,previousJobEmpty=True,
        previousJobEmptyReason='Synthetic original Job observed empty',previousWorkerExited=True,previousKeeperExited=True,coordinatorSurvivedPreviousKeeper=True)
    return dict(schemaVersion=1,kind='winbridge_activation_runtime_retirement',scenario='native-main-two-generations',newActivationPermit=False,
        nativeExitConfirmed=True,executionBodyCompleted=True,archivalOnly=True,reservationId=reservation['reservationId'],
        sourceCommit=reservation['sourceCommit'],markerSha256=marker_sha,runtimeDirectory=reservation['runtimeDirectory'],runDirectory=reservation['runDirectory'],
        jobNames=[guardian,job1['jobName'],job2['jobName'],own_name],
        activationJobs=[dict(updateId=previous['updateId'],identity=job1),dict(updateId=following['updateId'],identity=job2)],sentinelRetirement=retired)


def helper_preparation(target, boot, reservation, files):
    work = PureWindowsPath(reservation['runDirectory'])/'None'/'bootstrap-fixture'/'tmp-fresh-helper'
    command = dict(executable=r'C:\Users\test\.cargo\bin\cargo.exe',
        arguments=['build','-p','winbridge-update','--bin','winbridge-update','--features',
                   'bundled-sqlite,update-validation','--locked','--offline','--target-dir',r'K:\cache\winbridge\target'],
        workingDirectory=str(work/'source'),timeoutMs=900000)
    digest = hashlib.sha256(json.dumps(command,ensure_ascii=False,separators=(',',':')).encode()).hexdigest()
    job = 'WinBridge-main33-helper-build-'+str(uuid.uuid4())
    identity = dict(jobName=job,hostId='c'*64,sessionId=1,processId=777,creationTime=77700)
    started = dict(schemaVersion=1,source=target,command=command,commandSha256=digest,
        jobName=job,state='before_create',runtimeApplied=False,coordinatorCreated=False)
    spawned = dict(schemaVersion=1,commandSha256=digest,identity=identity)
    exited = dict(spawned,processExited=True,jobEmpty=True,readersJoined=True,
        exitCode=0,terminationAttempted=False,error=None)
    descriptor = dict(schemaVersion=1,kind='winbridge_artifact',queryContract=1,role='updater',
        build=boot['reservation']['intent']['updaterBuild'],targetOs='windows',targetArch='x86_64')
    image = dict(boot['image'],path=str(work/'winbridge-update.exe'),fileIdentity='synthetic-C-helper',querySupported=True)
    stdout, stderr = b'', b'synthetic helper compiler output\n'
    report = dict(schemaVersion=1,kind='main33_fresh_helper_preparation',passed=True,source=target,
        archive=dict(archiveSha256=target['archiveSha256'],source=dict(
            sourceCommit=target['sourceCommit'],manifestSha256=target['manifestSha256'])),command=command,commandSha256=digest,
        cleanup=exited,image=image,descriptor=descriptor,
        storage=dict(availableBytesBefore=12*1024**3,availableBytesAfter=11*1024**3),
        stdoutSha256=hashlib.sha256(stdout).hexdigest(),stderrSha256=hashlib.sha256(stderr).hexdigest(),
        outputCaptureLimitBytes=2*1024**2,outputMayBeTruncated=False,
        runtimeApplied=False,coordinatorCreated=False)
    for name,value in (('helper-preparation',report),('helper-preparation-started',started),
                       ('helper-preparation-spawned',spawned),('helper-preparation-exited',exited)):
        files['None-'+name+'.json'] = encoded(value)
    files['None-helper-build-stdout.bin'] = stdout
    files['None-helper-build-stderr.bin'] = stderr
    return report


def parent_prefix(case, producer, files):
    # Synthetic SQLite metadata ONLY. Actual audits never import this builder.
    keeper=case['activationKeeper'];binding=keeper['first']['binding'];launch=binding['launchId'];info=detach(keeper['before']);selected=keeper['selection']['selected']
    db=sqlite3.connect(':memory:');db.executescript('PRAGMA user_version=25;PRAGMA application_id=1463965008;CREATE TABLE installation(singleton INTEGER,installation TEXT,scope TEXT,epoch INTEGER,owner TEXT);CREATE TABLE keeper_selections(launch_id TEXT,selection TEXT CHECK(json_valid(selection)));')
    db.execute('INSERT INTO installation VALUES(1,?,?,?,?)',(info['installationId'],info['scopeSha256'],info['ownerEpoch'],selected['ownerId']));db.execute('INSERT INTO keeper_selections VALUES(?,?)',(launch,json.dumps(keeper['selection'])));db.commit();raw=db.serialize();db.close()
    p=dict(schemaVersion=1,kind='genuine_sdk25_parent_prefix',compiledUpdaterSchema=25,
        producerBuild=dict(sourceDirty=False,sourceCommit=producer['sourceCommit'],sourceManifestSha256=producer['manifestSha256']),
        launchId=launch,updateId=binding['updateId'],selectionSha256=binding['selectionSha256'],info=info,ownerId=selected['ownerId'],
        sourceDirectory=r'K:\synthetic-source',snapshotDirectory=r'K:\synthetic-parent',readOnlySource=True,fullHistoryVerified=True,sourceUnchanged=True,newOwnerClaimed=False,
        sourceSha256Before='e'*64,sourceSha256After='e'*64,sourceFileIdentity='synthetic-source',snapshotFileIdentity='synthetic-snapshot',copyLockIdentity='synthetic-lock',
        sourceBytes=len(raw),snapshotBytes=len(raw),snapshotSha256=hashlib.sha256(raw).hexdigest(),elapsedMs=1)
    keeper['parentPrefix']=p;stem='main33-parent-prefix-'+launch;files[stem+'.json']=encoded(p);files[stem+'.sqlite']=raw


def two_generations(*, reuse_session=False):
    host = 'c'*64
    w1 = dict(processId=42,birth='100',hostId=host,sessionId=1)
    k0 = dict(processId=88,birth='90',hostId=host,sessionId=1)
    runtime = r'K:\_proj-26\winbridge\runtime-test-204'
    old_fixture = dict(path=runtime+'\\winbridge-fixture.exe',bytes=10,sha256='9'*64,fileIdentity='synthetic-old-fixture',querySupported=True)
    old_batch = dict(schemaVersion=1,state=dict(phase='files_moved'),batch=dict(files=[dict(spec=dict(file='fixture',old=old_fixture))]))
    baseline = dict(sourceCommit='a'*40,manifestSha256='b'*64)
    a, source, _, reservation = keeper_fixture.fixture(updater_schema=25,worker_config_sha256='8'*64,replacement_record=old_batch,
        case_factory=lambda:source_case(target=baseline,worker=w1,coordinator=k0,worker_epoch=2,owner_epoch=2,
            update_id=uid(4),launch_id=uid(11),owner_id=uid(12),generation=uid(2)))
    a['kind'] = 'activation_two_generations_main_native_proof'
    first, = a['cases']
    files = {}
    seed_task = dict(taskId=uid(9),status='succeeded',exitCode=0,submission=dict(idempotencyKey='synthetic-seed'))
    seed = dict(taskId=uid(9),task=seed_task,mutationRefused=True,
                output=[dict(sequence=1,stream='stdout',offset=0,bytes=list(b'preserved seed output\n'))])
    writer_history(first,[seed],files,source,scope=None)
    reservation.update(runDirectory=r'K:\fixture\shutdown-main-cases',reservationId=str(uuid.uuid4()),sourceCommit=source['sourceCommit'])
    target = dict(sourceCommit='6'*40,manifestSha256='7'*64,
                  archiveName='winbridge-synthetic-C.zip',archiveSha256='c'*64)
    next_id = str(uuid.uuid4()); next_process = dict(w1,processId=99999,birth='9999900')
    boot = bootstrap(first,target,next_id,next_process)
    preparation = helper_preparation(target,boot,reservation,files)
    binding = first['activationKeeper']['first']['binding']
    previous_image = first['activationFinalization']['record']['state']['receipt']['compatibility']['identity']['image']
    pipeline, *_, raw = pipeline_fixture.fixture(previous=binding,baseline=baseline,target=target,reservation=reservation,
        bootstrap=boot,image_sha=previous_image['sha256'])
    files.update(raw)
    accepted_at = boot['reservation']['intent']['update']['acceptedAtMs']
    q, *_, counter = queue_fixture.fixture(scope=next_id,previous=binding,build=first['activationKeeper']['infoAfter']['build'],
        project_root=str(PureWindowsPath(reservation['runDirectory'])/'None'/'bootstrap-fixture'),time_offset=accepted_at+800)
    b, _, _, _ = keeper_fixture.fixture(updater_schema=25,worker_config_sha256='8'*64,target_pin=target,
        installation_id=first['activationKeeper']['before']['installationId'],shutdown_record=q['shutdown'],root_record=pipeline['root'],
        case_factory=lambda:source_case(target=target,worker=dict(w1,processId=142,birth='200'),coordinator=next_process,
            worker_epoch=3,owner_epoch=boot['report']['supervisor']['ownerEpoch'],update_id=next_id,
            launch_id=boot['report']['supervisor']['spec']['launchId'],owner_id=boot['report']['supervisor']['ownerId'],
            generation=str(uuid.uuid4()),at_offset=600000,session_id=uid(8) if reuse_session else str(uuid.uuid4())))
    second, = b['cases']
    second['helperPreparation'] = preparation
    for name, duplicate, key, marker, label in (
        ('activationFinalization','duplicate','main30-active-once','main30-active-count.txt','ACTIVE'),
        ('activationKeeper','duplicateTask','main31-keeper-active-once','main31-keeper-count.txt','KEEPER')):
        for task in (second[name]['task'],second[name]['accepted']['response']['task'],second[name][duplicate]['response']['task']):
            task['submission']['idempotencyKey'] = f.generations.effect_key(next_id,key)
            task['submission']['command']['arguments'] = ['/d','/c','echo '+label+'>>'+f.generations.effect_file(next_id,marker)]
    second.update(pipeline)
    # The finalization builder adds the exact shutdown lease to the same record.
    second['shutdown'] = copy.deepcopy(second['beforeReplacement']['shutdown'])
    second['beforeReplacement']['root'] = copy.deepcopy(second['root'])
    second['queue'] = q['queue']
    files['None-main33-queue-runs.log'] = counter
    rows = [seed]+[dict(taskId=first[n]['task']['taskId'],task=first[n]['task'],output=[],mutationRefused=True)
                   for n in ('activationFinalization','activationKeeper')]
    rows.append(dict(taskId=q['queue']['doneBeforeCutover']['taskId'],task=q['queue']['doneBeforeCutover'],
                     output=q['queue']['outputBeforeCutover'],mutationRefused=True))
    writer_history(second,detach(rows),files,target,scope=next_id)
    second.update(workerAuthorityBefore=first['activationWriter']['workerAuthorityAfter'],
        workerAuthorityAfter=second['activationWriter']['workerAuthorityAfter'],oldAuthorityRefused=True,secondUpdaterWorkflowProved=True)
    checkpoint = dict(schemaVersion=1,observedAtMs=second['shutdownView']['observedAtMs']+1,
        previousCoordinator=binding['coordinator'],previousWorker=binding['worker'],coordinator=next_process,
        previousJob=first['activationWriter']['actualJob'],originalKeeperExited=True,originalWorkerExited=True,
        originalActivationJobEmpty=True,newCoordinatorAlive=True,beforeSecondWorkerCreated=True)
    second['previousRetirement'] = checkpoint
    files['None-generation-'+next_id+'-previous-retirement.json'] = encoded(checkpoint)
    marker_sha = 'f'*64
    retirement = sentinel(first,second,reservation,old_fixture,files,marker_sha)
    files['main33-production-refusal-proof.json'] = encoded(production_refusal(source,target,PureWindowsPath(reservation['runDirectory']).parent))
    parent_prefix(first,source,files);parent_prefix(second,source,files)
    first['secondWorkflow'] = second; a['secondTarget'] = target
    return (*detach([a,source,baseline,target,reservation]),files,detach(retirement),marker_sha)
