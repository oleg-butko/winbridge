"""Synthetic sentinel/retirement graph; never a Windows execution proof."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('sentinel_reader', Path(__file__).with_name('update-two-generations-sentinel-proof.py'))
p = importlib.util.module_from_spec(spec)
spec.loader.exec_module(p)


def encoded(value):
    return json.dumps(value, sort_keys=True).encode()


def fixture():
    def stamp(pid):
        return dict(hostId='fixture-host', sessionId=1, processId=pid, birth=str(pid*100))
    guardian = 'WinBridge-shutdown-main-validation-aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa'
    own_name = 'WinBridge-shutdown-sentinel-validation-bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb'
    k0, w1, b, w2, sentinel = map(stamp, (10, 11, 12, 13, 14))
    job1 = p.identity(w1, 'Global\\WinBridge-Activation-'+'c'*64)
    job2 = p.identity(w2, 'Global\\WinBridge-Activation-'+'d'*64)
    own = p.identity(sentinel, own_name)
    previous = dict(coordinator=k0, worker=w1, jobName=job1['jobName'], updateId='11111111-1111-4111-8111-111111111111')
    following = dict(coordinator=b, worker=w2, jobName=job2['jobName'], updateId='22222222-2222-4222-8222-222222222222')
    reservation = dict(reservationId='33333333-3333-4333-8333-333333333333', sourceCommit='1'*40,
                       runtimeDirectory=r'K:\_proj-26\winbridge\runtime-test-204', runDirectory=r'K:\fixture\shutdown-main-cases')
    directory = reservation['runDirectory']+r'\None\sentinel-fixture'
    image = dict(path=directory+r'\winbridge-fixture.exe', bytes=123, sha256='e'*64, fileIdentity='new-identity', querySupported=True)
    old = dict(image, path=reservation['runtimeDirectory']+r'\winbridge-fixture.exe', fileIdentity='old-identity')
    first = dict(activationKeeper=dict(first=dict(binding=previous)), activationWriter=dict(actualJob=job1),
                 replacement=dict(record=dict(batch=dict(files=[dict(spec=dict(file='fixture', old=old))]))))
    files = {}
    def view(stage, jobs):
        result = dict(schemaVersion=1, stage=stage, process=sentinel, identity=own, image=image,
                      alive=True, ownJobMembership=True, outsideJobs=jobs)
        files['None-sentinel-'+stage+'.json'] = encoded(result)
        return result
    views = dict(beforeSecondWorkflow=view('before-second-workflow', [guardian, job1['jobName']]),
                 afterPreviousKeeperExit=view('after-previous-keeper-exit', [guardian]),
                 afterSecondKeeper=view('after-second-keeper', [guardian, job2['jobName']]))
    survived = view('after-main-guardian-cleanup', [guardian])
    retired = dict(schemaVersion=1, survived=survived, identity=own, processExited=True, jobEmpty=True,
                   readersFinished=True, originalOwnerCleanupOnly=True)
    files['None-sentinel-retired.json'] = encoded(retired)
    initial = dict(schemaVersion=1, image=image, identity=own, process=sentinel, mainJob=guardian, outsideMainJob=True,
                   command=dict(executable=image['path'], arguments=['long'], workingDirectory=directory, timeoutMs=5400000))
    files['None-sentinel-before-resume.json'] = encoded(initial)
    event = dict(event='original_keeper_exit', keeperPid=10, workerPid=11, successorReadyKnown=True,
                 workerAlive=False, jobTreeEmpty=True, readersFinished=True, outputIncomplete=False,
                 outputReadFailed=False)
    files['None-supervisor-stderr.log'] = b'WinBridge keeper '+encoded(event)+b'\n'
    files['None-main33-sentinel-runs.log'] = b'14 long\r\n'
    files['None-sentinel-stdout.log'] = b'fixture pid=14 mode=long\nheartbeat pid=14\n'
    files['None-sentinel-stderr.log'] = b''
    second = dict(activationKeeper=dict(first=dict(binding=following)), activationWriter=dict(actualJob=job2),
                  bootstrap=dict(report=dict(supervisor=dict(process=b))), sentinel=views, sentinelRetirement=retired,
                  previousWorkerExited=True, previousKeeperExited=True, previousJobEmpty=True,
                  coordinatorSurvivedPreviousKeeper=True, previousJob=job1, previousJobEmptyReason='Actual empty original Job', previousKeeperExit=event)
    marker = 'f'*64
    retirement = dict(schemaVersion=1, kind='winbridge_activation_runtime_retirement', scenario='native-main-two-generations',
                      newActivationPermit=False, nativeExitConfirmed=True, executionBodyCompleted=True, archivalOnly=True,
                      reservationId=reservation['reservationId'], sourceCommit=reservation['sourceCommit'], markerSha256=marker,
                      runtimeDirectory=reservation['runtimeDirectory'], runDirectory=reservation['runDirectory'],
                      jobNames=[guardian, job1['jobName'], job2['jobName'], own_name],
                      activationJobs=[dict(updateId=previous['updateId'], identity=job1), dict(updateId=following['updateId'], identity=job2)],
                      sentinelRetirement=retired)
    # No shared aliases between independently captured facts after serialization.
    return (*json.loads(json.dumps([first, second, reservation, marker, retirement])), files)


def change(root, path, value):
    parts = path.split('/')
    for part in parts[:-1]:
        root = root[int(part)] if isinstance(root, list) else root[part]
    root[int(parts[-1]) if isinstance(root, list) else parts[-1]] = value


class SentinelReader(unittest.TestCase):
    def test_declared_hold_diagnostic_is_not_an_exit_observation(self):
        args = fixture()
        name = 'None-supervisor-stderr.log'
        diagnostic = b'WinBridge keeper validation: hold known role before driver completion\n'
        args[-1][name] = diagnostic + args[-1][name]
        self.assertTrue(p.verify(*args)['originalKeeperExited'])
        args[-1][name] = diagnostic
        with self.assertRaises(ValueError): p.verify(*args)
        for line in (b'WinBridge keeper validation: unknown\n', b'WinBridge keeper {\n'):
            args = fixture(); args[-1][name] = line + args[-1][name]
            with self.subTest(line=line), self.assertRaises(ValueError): p.verify(*args)

    def test_consistent_original_handles_exported_traces_and_all_four_jobs(self):
        result = p.verify(*fixture())
        self.assertTrue(result['sentinelSurvived'])
        self.assertTrue(result['originalKeeperExited'])
        self.assertEqual(result['retiredJobs'], 4)
        self.assertFalse(result['fullMain33'])

    def test_foreign_exited_incomplete_and_missing_roles_are_rejected(self):
        faults = [
            ('previousWorkerExited', False), ('previousKeeperExited', 1), ('previousJobEmpty', False),
            ('coordinatorSurvivedPreviousKeeper', False), ('previousJob/processId', 100), ('previousJobEmptyReason', ''),
            ('previousKeeperExit/keeperPid', 99), ('previousKeeperExit/workerPid', True), ('previousKeeperExit/successorReadyKnown', False),
            ('previousKeeperExit/jobTreeEmpty', False), ('previousKeeperExit/readersFinished', False),
            ('previousKeeperExit/workerAlive', True), ('previousKeeperExit/outputIncomplete', None),
            ('previousKeeperExit/outputReadFailed', True), ('previousKeeperExit/outputReadFailed', 0),
            ('bootstrap/report/supervisor/process/birth', '1'), ('sentinelRetirement/identity/creationTime', True),
            ('sentinelRetirement/processExited', 1), ('sentinelRetirement/jobEmpty', False), ('sentinelRetirement/readersFinished', False),
            ('sentinelRetirement/originalOwnerCleanupOnly', False), ('sentinelRetirement/survived/alive', False),
            ('sentinelRetirement/survived/process/sessionId', True), ('sentinelRetirement/survived/process/birth', '01400'),
            ('sentinel/beforeSecondWorkflow/outsideJobs/1', 'foreign'), ('sentinel/afterPreviousKeeperExit/alive', False),
            ('sentinel/afterSecondKeeper/identity/creationTime', 1401), ('sentinel/afterSecondKeeper/image/sha256', '0'*64),
            ('sentinel/beforeSecondWorkflow/ownJobMembership', False), ('sentinel/afterSecondKeeper/process/processId', 999),
        ]
        for path, value in faults:
            args = fixture(); change(args[1], path, value)
            with self.assertRaises(ValueError, msg=path):
                p.verify(*args)

    def test_retirement_scope_full_coverage_and_no_new_grant(self):
        faults = [('jobNames', []), ('activationJobs', []), ('newActivationPermit', True), ('archivalOnly', 1),
                  ('nativeExitConfirmed', False), ('executionBodyCompleted', False), ('scenario', 'native-main'),
                  ('reservationId', 'foreign'), ('sourceCommit', '0'*40), ('markerSha256', '0'*64),
                  ('runtimeDirectory', r'K:\foreign'), ('runDirectory', r'K:\foreign'),
                  ('activationJobs/1/updateId', '11111111-1111-4111-8111-111111111111'),
                  ('activationJobs/0/identity/sessionId', True), ('sentinelRetirement/processExited', False)]
        for path, value in faults:
            args = fixture(); change(args[4], path, value)
            with self.assertRaises(ValueError, msg=path):
                p.verify(*args)

    def test_exports_missing_differing_duplicated_and_truncated_are_refused(self):
        for name in fixture()[-1]:
            args = fixture(); del args[-1][name]
            with self.assertRaises(KeyError, msg=name):
                p.verify(*args)
        faults = [
            ('None-supervisor-stderr.log', b''),
            ('None-supervisor-stderr.log', b'WinBridge keeper {"event":"original_keeper_exit","event":"original_keeper_exit"}\n'),
            ('None-main33-sentinel-runs.log', b'14 long\n14 long\n'),
            ('None-sentinel-stdout.log', b'fixture pid=99 mode=long\n'),
            ('None-sentinel-stderr.log', b'unexpected error'),
            ('None-sentinel-before-resume.json', b'{"schemaVersion":1,"schemaVersion":1}'),
            ('None-sentinel-retired.json', b'{}'),
        ]
        for name, raw in faults:
            args = fixture(); args[-1][name] = raw
            with self.assertRaises(ValueError, msg=name):
                p.verify(*args)
        args = fixture(); args[-1]['None-supervisor-stderr.log'] *= 2
        with self.assertRaises(ValueError): p.verify(*args)

    def test_coherent_changed_trace_does_not_validate_foreign_custody(self):
        args = fixture()
        reused = args[0]['activationKeeper']['first']['binding']['updateId']
        args[1]['activationKeeper']['first']['binding']['updateId'] = reused
        args[4]['activationJobs'][1]['updateId'] = reused
        with self.assertRaises(ValueError): p.verify(*args)
        args = fixture()
        stage = args[1]['sentinel']['afterSecondKeeper']
        stage['process']['sessionId'] = True
        args[-1]['None-sentinel-after-second-keeper.json'] = encoded(stage)
        with self.assertRaises(ValueError): p.verify(*args)
        args = fixture()
        args[1]['previousKeeperExit']['outputReadFailed'] = True
        args[-1]['None-supervisor-stderr.log'] = b'WinBridge keeper '+encoded(args[1]['previousKeeperExit'])+b'\n'
        with self.assertRaises(ValueError): p.verify(*args)
        for key, value in [('arguments', ['success']), ('workingDirectory', r'K:\foreign'), ('timeoutMs', 90000)]:
            args = fixture()
            initial = json.loads(args[-1]['None-sentinel-before-resume.json'])
            initial['command'][key] = value
            args[-1]['None-sentinel-before-resume.json'] = encoded(initial)
            with self.assertRaises(ValueError, msg=key): p.verify(*args)

    def test_bounded_tail_can_be_truncated_after_clean_reader_completion(self):
        args = fixture()
        args[1]['previousKeeperExit']['outputIncomplete'] = True
        args[-1]['None-supervisor-stderr.log'] = b'WinBridge keeper '+encoded(args[1]['previousKeeperExit'])+b'\n'
        self.assertTrue(p.verify(*args)['originalKeeperExited'])
        del args[1]['previousKeeperExit']['outputReadFailed']
        with self.assertRaises(KeyError): p.verify(*args)


if __name__ == '__main__':
    unittest.main()
