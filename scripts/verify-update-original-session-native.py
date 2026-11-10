#!/usr/bin/env python3
"""Readonly first original-session audit; never submits, adopts or restarts."""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path, PureWindowsPath
import re
import zipfile

ROOT=Path(__file__).resolve().parents[1]
def load(name,file):
    spec=importlib.util.spec_from_file_location(name,ROOT/'scripts'/file)
    module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module);return module


def verify_pre_sql_artifacts(files, case, checks):
    parent = case['originalSession']
    v2 = parent['report']['v2']
    prefix = 'original-session-original-trigger.'
    raw = files[prefix+'json']
    sha = hashlib.sha256(raw).hexdigest()
    trigger = checks.trace.parse_json(raw)
    need = checks.need
    need(sha == parent['triggerSha256']
         and trigger['reentryMode'] == 'pre_sql_abort'
         and trigger.get('firstMode','no_sql_attempt') == parent['firstMode']
         and trigger['worker'] == parent['report']['worker']
         and trigger['generation'] == parent['report']['generation']
         and trigger['firstRequest'] == parent['firstRequest']
         and trigger['reentryRequest'] == parent['reentryRequest'],
         'Original trigger bytes differ from the actual resident request')
    for marker in ('ready','v2-child-pinned.ready','v2-pre-sql-receiver.ready'):
        need(files[prefix+marker] == sha.encode(), 'Pre-SQL barrier changed: '+marker)

    diagnostics = []
    for name, raw in files.items():
        if name.startswith('original-child-') and name.endswith('-stderr.log'):
            for line in raw.splitlines():
                if line.startswith(b'{'):
                    item = checks.trace.parse_json(line)
                    if item.get('kind') == 'winbridge_bridge_reentry_owner':
                        diagnostics.append(item)
    need(diagnostics and all(item['state']['sqlAttempted'] is False
                             and item['state']['ownerRetained'] is False
                             and item['state']['readySent'] is False for item in diagnostics),
         'Actual V2 diagnostic trace opened SQL, changed owner, or sent Ready')
    bound = [item for item in diagnostics if item['phase'] == 'binding']
    retired = [item for item in diagnostics if item['phase'] == 'pre_sql_authority_retired']
    need(len(bound) == len(retired) == 1, 'Actual receiver binding or retirement missing')
    auth = bound[0]['state']['originalAuthorization']
    need(bound[0]['message'] is None and auth['preparationError'] is None
         and auth['abortReceiverBound'] is True and auth['preSqlCleanupReceiverBound'] is True
         and auth['attempted'] is False, 'Actual early receiver pair was not established')
    cleanup = retired[0]['state']['preSqlCleanup']
    need(cleanup['retired'] is True and cleanup['updaterJournalRead'] is False
         and cleanup['state']['challenge'] == v2['preSqlCleanup']['challenge']
         and cleanup['state']['workerConfirmed'] is True
         and cleanup['closing']['reportIssued'] is True
         and cleanup['closing']['keeperAcknowledged'] is True
         and cleanup['closing']['reportSha256'] == v2['preSqlClosing']['reportSha256'],
         'Actual child did not retire after the same original keeper acknowledgement')


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--profile',choices=['worker19-updater25'],required=True)
    parser.add_argument('--run-info',type=Path,required=True)
    parser.add_argument('--source-archive',type=Path,required=True)
    parser.add_argument('--target-archive',type=Path,required=True)
    parser.add_argument('--second-target-archive',type=Path,required=True)
    parser.add_argument('--admitted-predecessor',action='store_true',help='Require genuine V1 admission/owner7 closing then claim8; default remains no-SQL')
    parser.add_argument('--pre-sql-reentry', action='store_true',
                        help='Require explicit V2 abort before SQL and preservation of the current owner')
    args=parser.parse_args()
    if args.pre_sql_reentry:
        checks = load('session_checks','update-original-pre-sql-session-proof.py')
        namespace = 'original-session-admitted-pre-sql-203' if args.admitted_predecessor else 'original-session-pre-sql-parent5-203'
        kind = 'original_session_admitted_pre_sql_parent5' if args.admitted_predecessor else 'original_session_pre_sql_parent5'
        test = 'actual_parent5_original_session_closes_v2_before_sql_from_owner7' if args.admitted_predecessor else 'actual_parent5_original_session_closes_v2_before_sql_from_owner5'
    else:
        checks=load('session_checks','update-original-admitted-session-proof.py' if args.admitted_predecessor else 'update-original-session-native-proof.py')
        namespace = 'original-session-admitted-203' if args.admitted_predecessor else 'original-session-parent5-203'
        kind = 'original_session_admitted_parent5' if args.admitted_predecessor else 'original_session_parent5'
        test = checks.TEST
    health=load('session_archives','validate-update-health-actor-native.py')
    reader=load('session_files','summarize-update-timings.py')
    prefix=load('session_prefix','update-activation-bootstrap-proof.py')
    need=checks.need;local=args.run_info.resolve().parent;meta=json.loads(args.run_info.read_text())
    source,target,second_target=[health.archive_pin(p)for p in (args.source_archive,args.target_archive,args.second_target_archive)]
    need(meta['source']==source and meta['target']==target and meta['secondTarget']==second_target and meta['profile']==args.profile,'Source pins changed')
    for archive in [args.source_archive,args.target_archive,args.second_target_archive]:
        with zipfile.ZipFile(archive)as contents:
            schemas=(health.native.worker_schema_from_source(contents.read('winbridge/apps/worker/src/store.rs')),
                     health.native.updater_schema_from_source(contents.read('winbridge/apps/update/src/journal.rs')))
        need(schemas==(19,25),'Wrong genuine SDK25 source')
    raw=(local/'request.json').read_bytes();request=json.loads(raw)
    need(hashlib.sha256(raw).hexdigest()==meta['requestSha256'],'Saved request changed')
    accepted=json.loads((local/'acceptance.json').read_text());terminal=json.loads((local/'terminal.json').read_text())
    before=json.loads((local/'info-before.json').read_text());after=json.loads((local/'info-after.json').read_text())
    need(request['requestContractVersion']==accepted['requestContractVersion']==2
         and request['context']==accepted['context']==before['fencedRequests']['context']
         and accepted['outcome']=='responded' and accepted['response']['task']['taskId']==meta['taskId']
         and terminal['taskId']==meta['taskId'] and terminal['status']=='succeeded'
         and type(terminal['exitCode'])is int and terminal['exitCode']==0
         and terminal['submission']==request['request']['request']
         and terminal['submission']['idempotencyKey']=='native-'+namespace+'-'+meta['run'],'Wrong original accepted task/context')
    files=reader.verified_files(Path(meta['reportDirectory']))
    report=checks.trace.read_json(files,'report.json')
    need(report['kind']==kind+'_native_gate' and report['passed']is True and report['error']is None
         and report['sourceCommit']==source['sourceCommit'] and report['sourceArchiveSha256']==source['archiveSha256']
         and report['target']==target and report['secondTarget']==second_target and report['originalSession']==meta['originalSessionCandidate']
         and report['productionAdmissionPassed']is False and report['productionRefusalChecked']is True
         and report['windowsOpened']is False and report['installedRuntimeApplied']is False,'Wrong gate scope/source')
    candidate=meta['originalSessionCandidate']
    need(candidate.get('firstMode','no_sql_attempt')==('admitted_before_source' if args.admitted_predecessor else 'no_sql_attempt'),'Candidate mode does not match verifier')
    need(candidate.get('reentryMode','opening_conflict') == ('pre_sql_abort' if args.pre_sql_reentry else 'opening_conflict'),
         'Candidate reentry mode does not match verifier')
    candidate_raw=files['original-session-candidate.json']
    need(hashlib.sha256(candidate_raw).hexdigest()==meta['candidateInputSha256']
         and checks.trace.parse_json(candidate_raw)==candidate,'Candidate input changed')
    win=PureWindowsPath(candidate['archive'])
    candidate_path=Path('/mnt/hgfs/shared')/win.relative_to(PureWindowsPath('K:/VMs/shared'))
    need(health.archive_pin(candidate_path,require_built_ui=False)=={
        'archiveName':candidate['source']['archiveName'],'archiveSha256':candidate['source']['archiveSha256'],
        'manifestSha256':candidate['source']['manifestSha256'],'sourceCommit':candidate['source']['sourceCommit']},'Candidate26 archive differs')
    with zipfile.ZipFile(candidate_path)as contents:
        need(health.native.updater_schema_from_source(contents.read('winbridge/apps/update/src/journal.rs'))==26,'Candidate26 source schema differs')
    commands=report['commands']
    need(all(type(c['exitCode'])is int and c['exitCode']==0 for c in commands),'Native prerequisite failed')
    for name in ['original-session-input-policy','original-session-candidate-preflight','original-session-archive-policy','original-session-parent5-archive-policy','original-session-retirement-metadata-policy']:
        required=[c for c in commands if c['name']==name]
        need(len(required)==1,'Missing/repeated original-session prerequisite '+name)
        log=files[required[0]['log']].decode('utf-8-sig')
        if name.endswith('input-policy'):
            need('fixture_export_policy' in required[0]['arguments'] and 'keeper_prefix_projection' in required[0]['arguments']
                 and all(name in required[0]['arguments'] for name in ('original_session_fixture_input','original_session_signal','original_session_dispatch','original_session_phase','retired_owner_probe','resident_observation_retry'))
                 and sum(map(int,re.findall(r'test result: ok\. ([0-9]+) passed; 0 failed;',log)))>=21,
                 'Optional environment and strict input policy not executed')
        elif name.endswith('preflight'):
            need('original_session_candidate_is_pinned_before_runtime_reservation'in required[0]['arguments']
                 and 'test result: ok. 1 passed; 0 failed;'in log,'Candidate preflight not executed')
            if args.pre_sql_reentry:
                label = 'Original pre-SQL helper discovery: '
                queries = [checks.trace.parse_json(line.split(label,1)[1].encode())
                           for line in log.splitlines() if label in line]
                need(len(queries)==1, 'Expected one actual pinned query3 response in preflight')
                query = queries[0]
                descriptor = query['descriptor']
                need(query['kind']=='winbridge_updater_pre_sql_cleanup_support'
                     and query['schemaVersion']==1 and query['queryContract']==3
                     and query['preSqlCleanupContract']==2 and query['updaterJournalSchema']==26
                     and query['buildFlavor']=='validation' and descriptor['role']=='updater'
                     and descriptor['build']['sourceCommit']==candidate['source']['sourceCommit']
                     and descriptor['build']['sourceManifestSha256']==candidate['source']['manifestSha256']
                     and descriptor['build']['sourceDirty'] is False,
                     'Actual helper preflight changed build identity or support')
        else:
            count=14 if name=='original-session-retirement-metadata-policy' else 9 if name=='original-session-parent5-archive-policy' else 7
            need('"passed":true'in log and ('"checks":'+str(count))in log,'Exact archive policy checks not executed')
    selected=[c for c in commands if c['name']=='shutdown-main-pipeline'];need(len(selected)==1,'Main selector missing/repeated')
    command=selected[0];expected=['test','-p','winbridge-worker','--features','bundled-sqlite,update-validation',
        '--test','update_shutdown','--locked','--offline','--','--exact',test,'--ignored','--test-threads=1','--nocapture']
    need(command['arguments']==expected,'Wrong exact original-session selector')
    text=re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]','',files[command['log']].decode('utf-8-sig'))
    need(len(re.findall(r'^test '+re.escape(test)+r' \.\.\.',text,re.M))==1
         and 'test result: ok. 1 passed; 0 failed; 0 ignored;'in text,'Exact native scenario not executed')
    proof=checks.trace.read_json(files,'candidate-health-actor-proof.json')
    need(proof['kind']==kind+'_native_proof' and proof['passed']is True
         and proof['target']==target and proof['installedRuntimeApplied']is False and len(proof['cases'])==1,'Wrong proof namespace/coverage')
    case=proof['cases'][0];build=case['originalSession']['report']['build']
    need(build['sourceCommit']==second_target['sourceCommit'] and build['sourceManifestSha256']==second_target['manifestSha256']
         and build['sourceDirty']is False,'Actual resident worker differs from final target C')
    if args.pre_sql_reentry:
        result = checks.audit(case,candidate,build,admitted=args.admitted_predecessor)
        verify_pre_sql_artifacts(files,case,checks)
    else:
        result = checks.audit(case,candidate,build)
    original_worker=case['prefixBeforeMigration']['secondWorkflow']['activationKeeper']['first']['binding']
    need(case['originalSession']['report']['worker']==original_worker['worker']
         and case['originalSession']['report']['generation']==original_worker['generation'], 'Resident worker detached from actual final C activation')
    cold=case['afterOwnedExit'];v2=case['originalSession']['report']['v2']
    if args.pre_sql_reentry:
        current=v2['preSqlCleanup']['challenge']['currentOwner']
    else:
        current=v2['openingClosing']['report']['subject']['opening']['current']
    need(cold['updaterSchema']==current['journalSchema'] and cold['currentOwnerEpoch']==current['ownerEpoch'] and cold['currentOwnerId']==current['ownerId']
         and cold['rootRecordsUnchanged']is (not args.admitted_predecessor) and cold['workerRowsUnchanged']is True
         and cold['sdk25FutureReaderUsed']is False and cold['nativeGrantCreated']is False,'Final readonly actual state differs')
    old_roots=json.loads(files['None-original-roots-before.json'].decode('utf-8-sig'))
    old_worker=json.loads(files['None-original-worker-rows-before.json'].decode('utf-8-sig'))
    need(type(old_roots)is list and all(type(row)is str for row in old_roots)
         and cold['rootCount']==len(old_roots)+(1 if args.admitted_predecessor else 0)
         and (not args.admitted_predecessor or cold['previousRootRows']==old_roots)
         and cold['legacyRootRecordsSha256']==checks.digest('',old_roots)
         and cold['workerRows']==old_worker,'Previous root/task/output history changed')
    retirement=checks.trace.read_json(files,'runtime-retirement.json')
    need(retirement['scenario']=='native-original-session-parent5' and retirement['nativeExitConfirmed']is True
         and retirement['executionBodyCompleted']is True and retirement['newActivationPermit']is False
         and retirement['reservationId']==report['activationReservation']['reservationId']
         and retirement['markerSha256']==report['activationMarkerSha256'] and len(retirement['jobNames'])==4,'Actual retirement scope differs')
    saved_jobs=checks.trace.parse_json_array(files['None-original-activation-jobs.json'])
    need(saved_jobs==retirement['activationJobs'] and files['None-original-activation-jobs.ready']==hashlib.sha256(files['None-original-activation-jobs.json']).hexdigest().encode(),
         'Saved pre-SQL26 activation Job evidence changed or was incomplete')
    archive=report['runtimeArchive'];plan=checks.trace.read_json(files,'runtime-archive-plan.json')
    completion=checks.trace.read_json(files,'runtime-archive-complete.json')
    control=checks.trace.read_json(files,'runtime-archive-slot-control.json')
    need(hashlib.sha256(files['runtime-archive-plan.json']).hexdigest()==archive['planSha256']==completion['planSha256']
         and plan['retirementProofSha256']==hashlib.sha256(files['runtime-retirement.json']).hexdigest()
         and plan['binding']==report['activationReservation'] and completion['passed']is True
         and completion['oldPathsNotRewritten']is True and completion['entries']==len(plan['entries'])
         and control['schemaVersion']==1 and control['planSha256']==archive['planSha256']
         and control['archiveDirectory']==archive['directory']
         and 'update-bridge'in[e['name']for e in plan['entries']],'Original lease archive incomplete')
    parent5=load('genuine_parent5','update-original-parent5-prefix-proof.py')
    prefix_before=case['prefixBeforeMigration']
    need(all('readonlyRetries'in part['activationResident']for part in (prefix_before,prefix_before['secondWorkflow'])),'Current source omitted resident retry observations')
    prefix_args = (proof,source,target,second_target,report['activationReservation'],files,retirement,report['activationMarkerSha256'])
    if args.pre_sql_reentry:
        graph=parent5.audit_pre_sql(*prefix_args,admitted=args.admitted_predecessor)
    else:
        graph=(parent5.audit_admitted if args.admitted_predecessor else parent5.audit)(*prefix_args)
    parent5.two.verify_two_generation_boundaries(commands,files)
    result['parent5Prefix']=graph
    # Bind the separately exported immutable phase/ready files to the native result.
    phases=[checks.trace.parse_json(raw) for name,raw in files.items() if name.startswith('original-session-original-trigger.phase-') and name.endswith('.json')]
    for phase in case['originalSession']['phaseFiles']:
        need(phase in phases,'A native phase was not exported unchanged')
    saved=checks.trace.read_json(files,'original-session-original-trigger.result.json')
    marker=checks.trace.read_json(files,'original-session-original-trigger.result.ready.json')
    need(saved==case['originalSession']['report'] and marker['sha256']==hashlib.sha256(files['original-session-original-trigger.result.json']).hexdigest(),'Original result/ready bytes changed')
    # Independent existing WS activity reader binds actual normal connections.
    activity=(local/'controller-activity.jsonl').read_bytes()
    receipt=case['prefixBeforeMigration']['secondWorkflow']['activationController']['record']['state']['receipt']
    prefix.verify_activity(activity,json.loads((local/'controller-activity-sources.json').read_text()),
        json.loads((local/'controller-final-status.json').read_text()),json.loads((local/'controller-exit.json').read_text()),meta,receipt)
    need(before['generation']==after['generation'] and before['build']==after['build']
         and before['fencedRequests']['context']==after['fencedRequests']['context'] and after['activeTaskCount']==0
         and not after.get('maintenanceError') and not after.get('journalRecoveryRequired'),'Installed worker changed/unhealthy')
    need(reader.verified_files(Path(meta['reportDirectory']))==files,'Report changed on reread')
    result.update(run=meta['run'],taskId=meta['taskId'],filesVerifiedTwice=len(files),
        reportSha256=hashlib.sha256(files['report.json']).hexdigest(),proofSha256=hashlib.sha256(files['candidate-health-actor-proof.json']).hexdigest(),
        installedWorkerUnchanged=True,runtimeArchive=archive,storage=report['storage'])
    print(json.dumps(result,indent=2))

if __name__=='__main__':main()
