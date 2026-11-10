"""Data-only reader for one original SDK25 session and two real child26 closures.

Discovery is explicitly stubbed. This is not production installation readiness.
"""
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import uuid

spec=importlib.util.spec_from_file_location('original_session_trace',Path(__file__).with_name('update-native-trace-proof.py'))
trace=importlib.util.module_from_spec(spec);spec.loader.exec_module(trace)
need=trace.need
TEST='actual_parent5_original_session_aborts_before_sql_then_closes_migrated_reentry'


def profile_schemas(profile):
    need(profile=='worker19-updater25','Original session parent must be worker19/updater25')
    return 19,25


def digest(domain,value):
    return hashlib.sha256(domain.encode()+json.dumps(value,sort_keys=True,ensure_ascii=False,separators=(',',':')).encode()).hexdigest()


def binding(report):
    return dict(sessionId=report['abort']['sessionId'],launchId=report['abort']['launchId'],
                ticketSha256=report['creation']['ticketSha256'],envelopeSha256=report['creation']['envelopeSha256'],
                abortRequestId=report['abort']['requestId'])


def verify(case,candidate,worker_build):
    return _verify(case,candidate,worker_build,admitted=False)


def verify_admitted(case,candidate,worker_build):
    return _verify(case,candidate,worker_build,admitted=True)


def _verify(case,candidate,worker_build,*,admitted,pre_sql=False):
    need(case['ownedJobEmpty'] is True and case['sdk25FutureReaderRefused'] is (admitted or not pre_sql)
         and case['legacyColdProofClaimed'] is False and case['publicInstallEnabled'] is False
         and case['fullWorkflowProved'] is False,'Wrong original session scope/cleanup')
    p=case['originalSession'];r=p['report'];v=r['v2']
    reentry_mode = 'pre_sql_abort' if pre_sql else 'opening_conflict'
    need(all(node.get('reentryMode','opening_conflict') == reentry_mode for node in (p,r,candidate)),
         'Original reentry mode differs from the exact scenario')
    mode='admitted_before_source' if admitted else 'no_sql_attempt'
    need(p.get('firstMode','no_sql_attempt')==r.get('firstMode','no_sql_attempt')==mode
         and p.get('actualV1AdmissionObserved',False)is admitted,'Wrong explicit first scenario')
    need(r['schemaVersion']==1 and type(r['schemaVersion']) is int
         and r['kind']=='winbridge_original_session_validation' and r['passed'] is True
         and r['sameOriginalSession'] is True and r['discoveryStubbed'] is True
         and r['fullWorkflowProved'] is False and r['publicInstallEnabled'] is False
         and r['windowsOpened'] is False and r['build']==worker_build,'Wrong source-bound resident report')
    need(r['triggerSha256']==p['triggerSha256'] and p['source']==candidate['source']
         and p['imageSha256']==candidate['imageSha256'] and p['originalKeeperAlive'] is True
         and p['guardianMembershipCheckedBeforeAuthorization'] is True
         and p['actualNoAdmissionSignalObserved'] is (not pre_sql),'Parent process/source observations differ')
    first_request,second_request=p['firstRequest'],p['reentryRequest']
    need(first_request['expected']==second_request['expected']
         and first_request['source']==second_request['source']==candidate['source']
         and first_request['idempotencyKey']!=second_request['idempotencyKey']
         and v['previousRequestKey']==first_request['idempotencyKey']
         and v['requestKey']==second_request['idempotencyKey']
         and v['registrationHeld'] is True and v['updaterJournalRead'] is False,'Original request/registration changed')
    first,second=v['previousAttempt']['closing'],v['preSqlClosing' if pre_sql else 'openingClosing']
    for observation,version in [(first,1),(second,2)]:
        need(observation['normalExitObserved'] is True and observation['reason'] is None,'Normal child exit missing')
        need(observation['reportSha256']==digest(f'winbridge.keeper.bridge-closing.v{version}\n',observation['report']),'Closing digest changed')
    a,b=first['report'],second['report']
    first_fields={'closingId','creation','abort','originalOwnerId','originalOwnerEpoch','originalJournalSchema','tokenSha256','subject'}
    second_fields={'closingId','creation','abort','origin','originalOwner','updaterJournalSchema','tokenSha256','subject'}
    need(set(a)==first_fields and set(b)==second_fields,'Unknown/missing closing report fields')
    for creation in (a['creation'],b['creation']):
        need(set(creation)=={'sessionId','launchId','ticketSha256','envelopeSha256','process','expiresAtMs','image','config','excludedJob','predecessor'},'Closing creation shape changed')
        for file in (creation['image'],creation['config']):
            need(set(file)=={'sha256','bytes','fileIdentity'} and type(file['bytes'])is int and file['bytes']>0
                 and type(file['fileIdentity'])is str and bool(file['fileIdentity']),'Closing file pin missing')
        need(creation['image']['sha256']==candidate['imageSha256'],'Created image differs from the pinned candidate')
    need(a['creation']['config']==b['creation']['config']
         and a['creation']['image']['fileIdentity']!=b['creation']['image']['fileIdentity'],'Original config changed or child images alias')

    need(a['originalOwnerEpoch']==5 and type(a['originalOwnerEpoch'])is int
         and a['originalJournalSchema']==25,'First child changed original historical parent')
    if admitted:
        subject=a['subject']
        need(set(subject)=={'kind','updateId','ownerId','ownerEpoch','updaterJournalSchema','abortRecordSha256','rootRecordSha256','workerConfirmationSha256'}
             and subject['kind']=='before_source_aborted' and subject['ownerEpoch']==7
             and subject['updaterJournalSchema']==26 and subject['ownerId']!=a['originalOwnerId'],
             'V1 did not close the actual admitted owner7')
        expected_before=dict(ownerId=subject['ownerId'],ownerEpoch=7,journalSchema=26)
        observed=v['attempt']['observed']['currentOwner']
        need(observed==dict(expected_before,sqlClosing=a),'V2 did not receive the SAME actual last SQL closing')
    else:
        need(a['subject']['kind']=='no_sql_attempt','First no-SQL child issued SQL')
        expected_before=dict(ownerId=a['originalOwnerId'],ownerEpoch=5,journalSchema=25)
    need(b['originalOwner']==dict(ownerId=a['originalOwnerId'],ownerEpoch=5,journalSchema=25)
         and b['updaterJournalSchema']==26 and b['origin']['kind']=='reentry'
         and b['origin']['previous']==binding(a)
         and b['origin']['previousReportSha256']==first['reportSha256'],'V2 detached from genuine V1 closing')
    if pre_sql:
        confirmation = verify_pre_sql_reentry(p, a, b, expected_before, admitted=admitted)
        domain = 'winbridge.bridge.pre-sql-cleanup.v2\n'
    else:
        need(b['subject']['kind']=='opened_without_admission','V2 unexpectedly admitted a root')
        opening=b['subject']['opening']
        need(opening['before']==expected_before and opening['phase']=='claimed'
             and opening['current']['journalSchema']==26 and opening['current']['ownerEpoch']==(8 if admitted else 7)
             and type(opening['current']['ownerEpoch'])is int
             and opening['current']['ownerId']!=opening['before']['ownerId'],'Missing the exact first-scenario current-owner migration/claim')
        confirmation=v['fixtureOpeningWorkerConfirmation']
        domain='winbridge.bridge.opening-cleanup.v2\n'
        need(confirmation is not None and confirmation['challengeSha256']==digest(domain,v['openingCleanup']['challenge']),
             'V2 confirmation belongs to another opening')
        need(v['openingCleanup']['challenge']['opening']==opening
             and v['openingCleanup']['challenge']['creationSha256']==b['origin']['creationSha256'],'Opening differs from retained native challenge')
    need(v['fixturePreviousWorkerConfirmation'] is not None,'Missing first outside worker confirmation')
    worker=confirmation['worker']
    need(worker['process']==r['worker'] and worker['generation']==r['generation']
         and worker['build']==r['build'],'Original worker confirmation changed physical worker/source')
    preparation=[x for x in p['phaseFiles'] if x['step']=='confirm_cleanup_v1']
    need(len(preparation)==1,'Missing first original cleanup challenge')
    challenge=preparation[0]['v1']['fixtureCleanupObservation']['challenge']
    if admitted:
        c=challenge['subject'];subject=a['subject']
        need(set(c)=={'kind','updateId','ownerId','ownerEpoch','updaterJournalSchema','intentSha256'}
             and c['kind']=='before_source' and all(c[k]==subject[k] for k in ('updateId','ownerId','ownerEpoch','updaterJournalSchema'))
             and type(c['intentSha256'])is str and len(c['intentSha256'])==64,
             'Before-source challenge detached from actual owner7')
    else:
        need(challenge['subject']=={'kind':'no_sql_attempt'},'No-SQL challenge changed')
    need(challenge['abort']==a['abort'] and challenge['updater']==a['creation']['process']
         and v['fixturePreviousWorkerConfirmation']['lease'] is None
         and v['fixturePreviousWorkerConfirmation']['challengeSha256']==digest('winbridge.bridge.abort.cleanup.v1\n',challenge),
         'First confirmation belongs to another cleanup or issued a lease release')
    need(a['subject']['workerConfirmationSha256']==digest('winbridge.bridge.abort.cleanup.v1\n',v['fixturePreviousWorkerConfirmation'])
         and b['subject']['workerConfirmationSha256']==digest(domain,confirmation),
         'Closing uses another worker confirmation')
    children=p['children']
    need(len(children)==2 and children[0]!=children[1]
         and a['creation']['process']==children[0] and b['creation']['process']==children[1], 'Created/held children differ')
    need(a['creation']['sessionId']!=b['creation']['sessionId'] and b['creation']['sessionId']==v['sessionId'], 'Child session identities alias')
    d=v['previousAttempt']['files']['updaterDescriptor']
    need(d['build']['sourceCommit']==candidate['source']['sourceCommit']
         and d['build']['sourceManifestSha256']==candidate['source']['manifestSha256']
         and d['build']['sourceDirty'] is False,'Child image source differs')
    expected=['bind_v1','start_v1','observe_start_v1','wait_guardian_v1','park_v1','abort_v1',
              'observe_abort_v1','prepare_cleanup_v1','observe_preparation_v1','confirm_cleanup_v1','observe_cleanup_v1','closing_v1',
              'prepare_v2','start_v2','observe_start_v2','wait_guardian_v2','authorize_v2','wait_sql_failure_signal',
              'abort_v2','observe_abort_v2','prepare_cleanup_v2','observe_preparation_v2','confirm_cleanup_v2','closing_v2']
    if admitted: expected[4:5]=['authorize_v1','wait_admission_v1']
    if pre_sql:
        index = expected.index('authorize_v2')
        expected[index:] = ['wait_pre_sql_receiver_v2','abort_v2','observe_abort_v2',
                            'prepare_pre_sql_v2','observe_pre_sql_preparation_v2',
                            'confirm_pre_sql_v2','closing_pre_sql_v2']
    need([x['step'] for x in r['phases']]==expected
         and all(x['next']==n for x,n in zip(r['phases'],expected[1:]+['complete'])),'Resident sequence changed or repeated a command')
    phase=[x for x in p['phaseFiles'] if x['step']=='abort_v1']
    need(len(phase)==1,'Missing parked original frame')
    authorization=phase[0]['v1']['authorization']
    if admitted:
        need(authorization['originalGrantHeld']is True and authorization['fixture']['captureAttempted']is False
             and authorization['fixture']['parked']is None,'Admitted V1 did not receive its genuine worker grant')
    else:
        need(authorization['originalGrantHeld'] is False and authorization['fixture']['captureAttempted'] is True
             and authorization['fixture']['parked']['validated'] is True
             and authorization['fixture']['parked']['replySent'] is False
             and authorization['fixture']['parked']['peerPid']==children[0]['processId'],'First frame not held before grant/SQL')


def verify_pre_sql_reentry(parent, first, closing, expected_owner, *, admitted):
    v2 = parent['report']['v2']
    attempt = v2['attempt']
    status = attempt['observed']
    need(parent['preSqlReceiversObserved'] is True and v2['authorization']['originalV2GrantHeld'] is False
         and attempt['readyObserved'] is False and attempt['abortIssued'] is True
         and all(v2[name] is None for name in ('openingCleanup','openingClosing','openingWorker','fixtureOpeningWorkerConfirmation')),
         'Pre-SQL reentry acquired authorization, observed Ready, or used opening cleanup')
    need(status['currentOwner'] == dict(expected_owner, sqlClosing=first if admitted else None)
         and status['launch']['phase'] == 'created'
         and status['launch']['process'] == attempt['heldChild'] == closing['creation']['process']
         and status['previous'] == closing['origin']['previous']
         and status['previousReportSha256'] == closing['origin']['previousReportSha256'],
         'Pre-SQL result changed the held child or previous owner')
    evidence = dict(originalOwnerId=first['originalOwnerId'], originalOwnerEpoch=5,
                    originalJournalSchema=25, reentry=status, creation=closing['creation'])
    creation_sha = digest('winbridge.keeper.bridge-reentry-creation.v2\n',evidence)
    cleanup = v2['preSqlCleanup']
    challenge = cleanup['challenge']
    need(cleanup['confirmationIssued'] is True
         and challenge == dict(challengeId=challenge['challengeId'],closingId=closing['closingId'],
             abort=closing['abort'],creationSha256=creation_sha,updater=attempt['heldChild'],
             updaterJournalSchema=26,currentOwner=expected_owner)
         and closing['origin']['creationSha256'] == creation_sha
         and attempt['abortObservation'] == dict(kind='pending',binding=challenge['abort']),
         'Challenge does not bind the SAME latched abort and created child')
    worker = v2['preSqlWorker']
    need(worker['issued'] is True and worker['confirmed'] is True
         and worker['workerWritesIssued'] is False and worker['updaterJournalRead'] is False,
         'Original worker did not retain the readonly result')
    confirmation = v2['fixturePreSqlWorkerConfirmation']
    need(set(confirmation) == {'challengeSha256','observationId','observedAtMs','worker'}
         and type(confirmation['observedAtMs']) is int and confirmation['observedAtMs'] > 0
         and confirmation['challengeSha256'] == digest('winbridge.bridge.pre-sql-cleanup.v2\n',challenge)
         and confirmation['worker']['context'] == parent['keeperBinding']['context']
         and confirmation['worker']['configSha256'] == parent['firstRequest']['expected']['workerConfigSha256'],
         'Pre-SQL confirmation changed the original worker scope or challenge')
    ids = [challenge['challengeId'], closing['closingId'], confirmation['observationId'],
           *(challenge['abort'][key] for key in ('requestId','launchId','sessionId'))]
    need(all(type(value) is str and str(uuid.UUID(value)) == value for value in ids)
         and len(set(ids)) == len(ids), 'Pre-SQL correlation IDs are invalid or aliased')
    subject = closing['subject']
    need(set(subject) == {'kind','sqlAttempted','workerConfirmationSha256'}
         and subject['kind'] == 'no_owner_write' and subject['sqlAttempted'] is False,
         'Pre-SQL closing did not prove no SQL attempt')
    return confirmation


def audit(case,candidate,worker_build):
    return _audit(case,candidate,worker_build,admitted=False)


def audit_admitted(case,candidate,worker_build):
    return _audit(case,candidate,worker_build,admitted=True)


def _audit(case,candidate,worker_build,*,admitted):
    check=verify_admitted if admitted else verify
    check(case,candidate,worker_build)
    vectors=[('ownedJobEmpty',False),('sdk25FutureReaderRefused',False),('fullWorkflowProved',True),
        ('originalSession/report/discoveryStubbed',False),('originalSession/report/sameOriginalSession',False),
        ('originalSession/report/v2/registrationHeld',False),('originalSession/report/v2/updaterJournalRead',True),
        ('originalSession/report/v2/openingClosing/normalExitObserved',False),
        ('originalSession/report/v2/previousAttempt/closing/normalExitObserved',False),
        ('originalSession/report/v2/openingCleanup/challenge/opening/current/ownerEpoch',7 if admitted else 8),
        ('originalSession/guardianMembershipCheckedBeforeAuthorization',False),
        ('originalSession/actualNoAdmissionSignalObserved',False),('originalSession/imageSha256','0'*64)]
    for path,value in vectors:
        bad=copy.deepcopy(case);node=bad;parts=path.split('/')
        for part in parts[:-1]:node=node[part]
        need(node[parts[-1]]!=value,'No-op original audit '+path)
        node[parts[-1]]=value
        try:check(bad,candidate,worker_build)
        except (ValueError,KeyError,TypeError):continue
        raise ValueError('Original-session reader accepted mutation '+path)
    return dict(firstOriginalSessionScenario=not admitted,admittedPredecessorScenario=admitted,negativeAudits=len(vectors),discoveryStubbed=True,fullWorkflowProved=False,publicInstallEnabled=False)
