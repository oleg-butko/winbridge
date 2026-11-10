"""Independent Main33 OS-observation/report binding. JSON never grants custody."""
import importlib.util
from pathlib import Path
import re

_spec = importlib.util.spec_from_file_location('sentinel_finalization_reader', Path(__file__).with_name('update-activation-finalization-proof.py'))
f = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(f)
need = f.need
_trace_spec = importlib.util.spec_from_file_location('sentinel_traces', Path(__file__).with_name('update-native-trace-proof.py'))
traces = importlib.util.module_from_spec(_trace_spec)
_trace_spec.loader.exec_module(traces)


def same(a, b):
    return f.canonical(a) == f.canonical(b)


def uint(value, maximum, minimum=0):
    return type(value) is int and minimum <= value <= maximum


def process_stamp(value):
    need(type(value['hostId']) is str and bool(value['hostId']) and len(value['hostId']) <= 128
         and uint(value['sessionId'], 2**32-1) and uint(value['processId'], 2**32-1, 1)
         and type(value['birth']) is str and re.fullmatch(r'[1-9][0-9]*', value['birth']) is not None
         and int(value['birth']) <= 2**63-1, 'Not an exact host/session/PID/birth stamp')


def identity(stamp, job):
    process_stamp(stamp)
    return dict(jobName=job, hostId=stamp['hostId'], sessionId=stamp['sessionId'],
                processId=stamp['processId'], creationTime=int(stamp['birth']))


def parse_json(raw):
    value = traces.parse_json(raw)
    f.service.strict(value); f.controller.typed(value)
    return value


def read_json(files, name):
    return parse_json(files[name])


def read_text(files, name):
    return traces.read_text(files, name)


def verify(first, second, reservation, marker_sha256, retirement, files):
    return _verify(first,second,reservation,marker_sha256,retirement,files,scenario='native-main-two-generations')

def verify_parent5(first,second,reservation,marker_sha256,retirement,files):
    return _verify(first,second,reservation,marker_sha256,retirement,files,scenario='native-original-session-parent5')

def _verify(first,second,reservation,marker_sha256,retirement,files,*,scenario):
    f.service.strict(second); f.controller.typed(second)
    previous = first['activationKeeper']['first']['binding']
    following = second['activationKeeper']['first']['binding']
    need(f.uuid_string(previous['updateId']) and f.uuid_string(following['updateId']) and previous['updateId'] != following['updateId'],
         'Retirement requires two distinct canonical update IDs')
    job1, job2 = (case['activationWriter']['actualJob'] for case in (first, second))
    need(same(job1, identity(previous['worker'], previous['jobName'])) and same(job2, identity(following['worker'], following['jobName'])),
         'Activation Job detached from original worker birth')
    need(same(following['coordinator'], second['bootstrap']['report']['supervisor']['process']), 'K1 is not the original B')
    for key in ('previousWorkerExited', 'previousKeeperExited', 'previousJobEmpty', 'coordinatorSurvivedPreviousKeeper'):
        need(second[key] is True, 'Previous custody/exit unknown: '+key)
    need(same(second['previousJob'], job1) and type(second['previousJobEmptyReason']) is str and bool(second['previousJobEmptyReason']),
         'No independent observation of the original previous Job')
    exit_event = second['previousKeeperExit']
    need(exit_event['event'] == 'original_keeper_exit' and uint(exit_event['keeperPid'], 2**32-1, 1)
         and uint(exit_event['workerPid'], 2**32-1, 1) and exit_event['keeperPid'] == previous['coordinator']['processId']
         and exit_event['workerPid'] == previous['worker']['processId']
         and all(exit_event[key] is True for key in ('successorReadyKnown', 'jobTreeEmpty', 'readersFinished'))
         and exit_event['workerAlive'] is False and type(exit_event['outputIncomplete']) is bool
         and exit_event['outputReadFailed'] is False,
         'Original K0 did not finish its exact worker/Job/readers')
    events = []
    for line in read_text(files, 'None-supervisor-stderr.log').splitlines():
        if line == 'WinBridge keeper validation: hold known role before driver completion':
            # Test-only hold diagnostic from activation_keeper.rs, not a JSON
            # observation. All other keeper lines still require strict JSON.
            continue
        if line.startswith('WinBridge keeper '):
            event = parse_json(line[len('WinBridge keeper '):].encode())
            need(event['event'] != 'original_keeper_exit_observation_unknown', 'K0 exit observation became unknown')
            if event['event'] == 'original_keeper_exit':
                events.append(event)
    need(len(events) == 1 and f.canonical(events[0]) == f.canonical(exit_event), 'K0 exit event missing/repeated or differs from actual stderr')

    retired = second['sentinelRetirement']; survived = retired['survived']
    process = survived['process']; own = survived['identity']; image = survived['image']
    process_stamp(process)
    own_name = own['jobName']
    prefix = 'WinBridge-shutdown-sentinel-validation-'
    need(type(own_name) is str and own_name.startswith(prefix) and f.uuid_string(own_name[len(prefix):])
         and same(own, identity(process, own_name)), 'Sentinel original physical identity changed')
    roles = [previous['coordinator'], previous['worker'], following['coordinator'], following['worker'], process]
    for stamp in roles:
        process_stamp(stamp)
        need(stamp['hostId'] == process['hostId'] and stamp['sessionId'] == process['sessionId'], 'Foreign process host/session')
    need(len({(s['processId'], s['birth']) for s in roles}) == 5, 'A role reused another live/original process')
    need(process['processId'] not in {s['processId'] for s in roles[:-1]}, 'A live sentinel PID was reused by another role')
    guardian, = survived['outsideJobs']
    prefix = 'WinBridge-shutdown-main-validation-'
    need(type(guardian) is str and guardian.startswith(prefix) and f.uuid_string(guardian[len(prefix):]), 'Unknown fixture guardian')
    need(all(re.fullmatch(r'Global\\WinBridge-Activation-[0-9a-f]{64}', job['jobName']) is not None for job in (job1, job2)), 'Unknown activation Job role')
    expected_jobs = [guardian, job1['jobName'], job2['jobName'], own_name]
    need(len(set(expected_jobs)) == 4, 'Job roles overlap')
    expected_directory = f.windows_path(reservation['runDirectory'])/'None'/'sentinel-fixture'
    need(f.windows_path(image['path']) == expected_directory/'winbridge-fixture.exe' and uint(image['bytes'], 2**63-1, 1)
         and type(image['sha256']) is str and re.fullmatch(r'[0-9a-f]{64}', image['sha256']) is not None,
         'Sentinel image overlaps runtime/source or lacks a byte pin')
    old_fixture, = [entry['spec']['old'] for entry in first['replacement']['record']['batch']['files'] if entry['spec']['file'] == 'fixture']
    need(uint(old_fixture['bytes'], 2**63-1, 1) and image['sha256'] == old_fixture['sha256'] and image['bytes'] == old_fixture['bytes']
         and image['fileIdentity'] != old_fixture['fileIdentity'], 'Sentinel is not an independent copy of the initial fixture')
    stages = [
        ('beforeSecondWorkflow', 'before-second-workflow', [guardian, job1['jobName']]),
        ('afterPreviousKeeperExit', 'after-previous-keeper-exit', [guardian]),
        ('afterSecondKeeper', 'after-second-keeper', [guardian, job2['jobName']]),
    ]
    views = [(second['sentinel'][key], stage, excluded) for key, stage, excluded in stages]
    views.append((survived, 'after-main-guardian-cleanup', [guardian]))
    for view, stage, excluded in views:
        need(f.integer(view['schemaVersion'], 1) and view['stage'] == stage and same(view['process'], process)
             and same(view['identity'], own) and same(view['image'], image) and view['alive'] is True
             and view['ownJobMembership'] is True and view['outsideJobs'] == excluded, 'Sentinel lost original identity/exclusion at '+stage)
        need(f.canonical(read_json(files, 'None-sentinel-'+stage+'.json')) == f.canonical(view), 'Sentinel exported stage differs: '+stage)
    initial = read_json(files, 'None-sentinel-before-resume.json')
    need(f.integer(initial['schemaVersion'], 1) and same(initial['image'], image) and same(initial['identity'], own) and same(initial['process'], process)
         and initial['mainJob'] == guardian and initial['outsideMainJob'] is True
         and f.windows_path(initial['command']['executable']) == f.windows_path(image['path'])
         and initial['command']['arguments'] == ['long'] and f.integer(initial['command']['timeoutMs'], 5400000)
         and f.windows_path(initial['command']['workingDirectory']) == expected_directory,
         'Sentinel custody/image/command was not fixed before resume')
    need(f.integer(retired['schemaVersion'], 1) and same(retired['identity'], own)
         and all(retired[key] is True for key in ('processExited', 'jobEmpty', 'readersFinished', 'originalOwnerCleanupOnly'))
         and f.canonical(read_json(files, 'None-sentinel-retired.json')) == f.canonical(retired), 'Original sentinel cleanup unknown')
    need(read_text(files, 'None-main33-sentinel-runs.log').splitlines() == [str(process['processId'])+' long'], 'Sentinel was started more than once')
    stdout = read_text(files, 'None-sentinel-stdout.log').splitlines()
    need(stdout and stdout[0] == f"fixture pid={process['processId']} mode=long"
         and f"heartbeat pid={process['processId']}" in stdout and files['None-sentinel-stderr.log'] == b'', 'Sentinel output/readers not complete')
    f.service.strict(retirement); f.controller.typed(retirement)
    need(f.integer(retirement['schemaVersion'], 1) and retirement['kind'] == 'winbridge_activation_runtime_retirement'
         and retirement['scenario'] == scenario and retirement['newActivationPermit'] is False
         and all(retirement[key] is True for key in ('nativeExitConfirmed', 'executionBodyCompleted', 'archivalOnly'))
         and retirement['reservationId'] == reservation['reservationId'] and retirement['sourceCommit'] == reservation['sourceCommit']
         and retirement['markerSha256'] == marker_sha256 and re.fullmatch(r'[0-9a-f]{64}', marker_sha256) is not None
         and all(f.windows_path(retirement[key]) == f.windows_path(reservation[key]) for key in ('runtimeDirectory', 'runDirectory'))
         and retirement['jobNames'] == expected_jobs
         and same(retirement['activationJobs'], [dict(updateId=previous['updateId'], identity=job1), dict(updateId=following['updateId'], identity=job2)])
         and f.canonical(retirement['sentinelRetirement']) == f.canonical(retired), 'Retirement omitted/rebound an original Job or reservation')
    return dict(originalKeeperExited=True, sentinelSurvived=True, sentinelCleaned=True, retiredJobs=4, fullMain33=False)
