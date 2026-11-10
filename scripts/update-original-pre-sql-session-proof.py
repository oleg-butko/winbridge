"""Read actual original-session pre-SQL proof without loading a journal model."""
import copy
import importlib.util
from pathlib import Path

spec = importlib.util.spec_from_file_location(
    'pre_sql_admitted_rows', Path(__file__).with_name('update-original-admitted-session-proof.py'))
rows = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rows)
base = rows.base
trace = base.trace
need = base.need
digest = base.digest


def verify(case, candidate, worker_build, *, admitted):
    base._verify(case, candidate, worker_build, admitted=admitted, pre_sql=True)
    cold = case['afterOwnedExit']
    current = case['originalSession']['report']['v2']['preSqlCleanup']['challenge']['currentOwner']
    need(cold['updaterSchema'] == (26 if admitted else 25)
         and cold['currentOwnerEpoch'] == (7 if admitted else 5)
         and cold['currentOwnerId'] == current['ownerId']
         and cold['workerRowsUnchanged'] is True and cold['previousRootRecordsUnchanged'] is True
         and cold['fixtureReadOnlySqlite'] is True and cold['sdk25FutureReaderUsed'] is False
         and cold['nativeGrantCreated'] is False,
         'Readonly SQL state did not preserve the actual pre-V2 owner/schema/history')
    if admitted:
        return rows.verify_admitted_rows(case, worker_build, current)
    need(cold['rootRecordsUnchanged'] is True and cold['rootCount'] == cold['previousRootCount']
         and all(cold[field] is None for field in ('previousRootRows','rootRows','admittedRoot')),
         'Pre-SQL scene with original keeper5 changed root records')
    return dict(admittedPredecessorScenario=False, actualOwnerLineage=[5],
                originalRootCount=cold['rootCount'], addedV1Roots=0, readOnlyFutureRows=False,
                fullWorkflowProved=False, publicInstallEnabled=False)


def audit(case, candidate, worker_build, *, admitted):
    def check(value):
        return verify(value, candidate, worker_build, admitted=admitted)

    result = check(case)
    resident = 'originalSession/report/v2/'
    vectors = [
        ('ownedJobEmpty',False), ('sdk25FutureReaderRefused',not admitted),
        ('originalSession/reentryMode','opening_conflict'),
        ('originalSession/preSqlReceiversObserved',False),
        ('originalSession/actualNoAdmissionSignalObserved',True),
        ('originalSession/report/sameOriginalSession',False),
        (resident+'authorization/originalV2GrantHeld',True),
        (resident+'attempt/readyObserved',True),
        (resident+'attempt/abortObservation',None),
        (resident+'openingCleanup',{}),
        (resident+'preSqlClosing/normalExitObserved',False),
        (resident+'preSqlClosing/report/subject/sqlAttempted',True),
        (resident+'preSqlCleanup/challenge/currentOwner/ownerEpoch',8),
        (resident+'preSqlCleanup/challenge/creationSha256','0'*64),
        (resident+'fixturePreSqlWorkerConfirmation/challengeSha256','0'*64),
        (resident+'preSqlWorker/workerWritesIssued',True),
        (resident+'preSqlWorker/updaterJournalRead',True),
        ('afterOwnedExit/updaterSchema',25 if admitted else 26),
        ('afterOwnedExit/currentOwnerEpoch',8),
        ('afterOwnedExit/nativeGrantCreated',True),
    ]
    for path, value in vectors:
        changed = copy.deepcopy(case)
        node = changed
        keys = path.split('/')
        for key in keys[:-1]:
            node = node[key]
        need(node[keys[-1]] != value, 'No-op pre-SQL audit: '+path)
        node[keys[-1]] = value
        try:
            check(changed)
        except (ValueError, KeyError, TypeError, IndexError):
            continue
        raise ValueError('Pre-SQL reader accepted mutation '+path)
    result.update(preSqlReentry=True, finalSchema=case['afterOwnedExit']['updaterSchema'],
                  negativeAudits=len(vectors), discoveryStubbed=True)
    if admitted:
        result['negativeAudits'] += rows.audit_admitted_rows(case, check)
    return result
