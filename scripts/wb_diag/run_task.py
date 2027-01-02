"""Offline worker receipts for a check-updater run. Never open paths named in receipts."""
from pathlib import PureWindowsPath
import re
import stat

from . import ROOT, catalog
from .attempt_view import same
from .common import MIB, digest, encode, identifier, number, parse, read_file, require

FILES = ('request.json', 'run-info.json', 'acceptance.json', 'accepted-run-info.json', 'terminal.json')
ACTIVE = ('queued', 'running')
FINAL = ('succeeded', 'failed', 'cancelled', 'interrupted', 'indeterminate')


def stamp(path):
    try:
        info = path.lstat()
    except FileNotFoundError:
        return None
    require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1, 'unsafe-receipt')
    return info.st_dev, info.st_ino, info.st_size, info.st_ctime_ns


def receipts(run):
    folder = ROOT
    for part in ('.winbridge', 'updater-dev', run):
        folder = folder / part
        try:
            info = folder.lstat()
        except FileNotFoundError:
            return {}, None
        require(stat.S_ISDIR(info.st_mode), 'unsafe-receipt')
    before = {name: stamp(folder / name) for name in FILES}
    data, hashes = {}, {}
    for name, identity in before.items():
        if identity is not None:
            raw = read_file(folder / name, 4 * MIB)
            data[name] = parse(raw)
            hashes[name] = digest(raw)
    require(before == {name: stamp(folder / name) for name in FILES}, 'source-changed')
    return data, digest(encode(hashes).encode())


def check_request(run, intent, request, expected_mode):
    mode = intent['mode']
    require(type(intent['schemaVersion']) is int and intent['schemaVersion'] == 1
            and intent['taskId'] is None and mode in ('updater-dev', 'full', 'focus')
            and (expected_mode is None or expected_mode == mode)
            and intent['reportDirectory'] == f'/mnt/hgfs/shared/WinBridge/updater-dev/{run}/result',
            'run-metadata-mismatch')
    pin = intent['source']
    require(re.fullmatch('[0-9a-f]{40}', pin['sourceCommit'])
            and re.fullmatch('[0-9a-f]{64}', pin['archiveSha256']), 'invalid-archive-pin')
    require(type(request['requestContractVersion']) is int and request['requestContractVersion'] == 2
            and request['request']['method'] == 'submit' and isinstance(request['context'], dict)
            and request['context'], 'task-context-mismatch')
    submission = request['request']['request']
    command = submission['command']
    args = command['arguments']
    peer = PureWindowsPath('K:/VMs/shared/WinBridge/updater-dev') / run / 'result'
    # Check literal identifiers in the submitted runner template. Do not interpret the script.
    require(submission['idempotencyKey'] == 'updater-dev-' + run and command['kind'] == 'direct'
            and command['executable'] == 'pwsh.exe' and isinstance(args, list) and len(args) == 4
            and args[:3] == ['-NoProfile', '-NonInteractive', '-Command'] and isinstance(args[3], str)
            and f"$peer='{peer}'" in args[3] and f"-Mode '{mode}'" in args[3]
            and f"'{pin['archiveSha256']}'" in args[3], 'submission-mismatch')
    return submission


def task_states(task):
    events = task['events']
    require(isinstance(events, list) and 0 < len(events) <= 10000, 'invalid-task-events')
    states = []
    previous = None
    for event in events:
        seq = number(event['sequence'])
        status = event['status']
        require(status in ACTIVE + FINAL and (previous is None or seq > previous)
                and (not states or states[-1] not in FINAL), 'invalid-task-events')
        if not states or states[-1] != status:
            states.append(status)
        previous = seq
    require(states[-1] == task['status'], 'invalid-task-events')
    return states


def read(ref, mode=None):
    run = catalog.run_name(ref)
    files, sha = receipts(run)
    result = dict(ref=ref, live=False, releaseValidated=False, reportContentVerified=False)
    if not files:
        return dict(result, state='no-local-receipts')
    require('request.json' in files and 'run-info.json' in files, 'incomplete-run-intent')
    request, intent = files['request.json'], files['run-info.json']
    submission = check_request(run, intent, request, mode)
    result.update(snapshot=sha, mode=intent['mode'], sourceCommit=intent['source']['sourceCommit'])
    if 'accepted-run-info.json' not in files:
        require('terminal.json' not in files, 'unbound-terminal')
        return dict(result, state='acceptance-unconfirmed')
    require('acceptance.json' in files, 'missing-acceptance')
    meta, reply = files['accepted-run-info.json'], files['acceptance.json']
    task_id = identifier(meta['taskId'])
    require(task_id and same(meta, dict(intent, taskId=task_id)), 'run-metadata-mismatch')
    require(type(reply['requestContractVersion']) is int and reply['requestContractVersion'] == 2
            and reply['outcome'] == 'responded' and reply['response']['kind'] == 'task'
            and same(reply['context'], request['context']), 'task-context-mismatch')
    accepted = reply['response']['task']
    require(accepted['taskId'] == task_id and same(submission, accepted['submission']), 'task-identity-mismatch')
    states = task_states(accepted)
    result.update(taskId=task_id, acceptedStatus=accepted['status'])
    if 'terminal.json' not in files:
        return dict(result, state='no-terminal-receipt', states=states[:8], omitted=max(0, len(states)-8))
    terminal = files['terminal.json']
    require(terminal['taskId'] == task_id and same(submission, terminal['submission'])
            and terminal['status'] in FINAL
            and same(terminal['events'][:len(accepted['events'])], accepted['events']), 'task-identity-mismatch')
    states = task_states(terminal)
    code = terminal['exitCode']
    require(code is None or type(code) is int, 'invalid-task-exit')
    return dict(result, state='terminal-receipt', terminalStatus=terminal['status'], exitCode=code,
                states=states[:8], omitted=max(0, len(states)-8))
