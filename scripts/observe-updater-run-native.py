#!/usr/bin/env python3
"""Read an accepted native updater task. Never submit, cancel, restart or adopt."""
import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import time
import uuid


def need(condition, message):
    if not condition:
        raise ValueError(message)


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(',', ':'), allow_nan=False)


def load_submission(directory, expected_sha=None):
    raw = (directory/'request.json').read_bytes()
    request_sha = hashlib.sha256(raw).hexdigest()
    if expected_sha is not None:
        need(request_sha == expected_sha, 'Saved request changed; no observation accepted')
    request = json.loads(raw)
    need(type(request['requestContractVersion']) is int and request['requestContractVersion'] == 2
         and request['request']['method'] == 'submit', 'Expected an original fenced task submission')
    return request, request_sha


def load_context(path):
    raw = path.read_bytes()
    meta = json.loads(raw)
    need(isinstance(meta['requestSha256'], str), 'Saved request SHA-256 is missing')
    request, _ = load_submission(path.parent, expected_sha=meta['requestSha256'])
    before = json.loads((path.parent/'info-before.json').read_bytes())
    need(canonical(request['context']) == canonical(before['fencedRequests']['context']),
         'Original fenced submission context differs')
    need(isinstance(before['generation'], str) and bool(before['generation']),
         'Original worker generation missing')
    need(str(uuid.UUID(meta['taskId'])) == meta['taskId'], 'Canonical original task ID required')
    return meta, request['request']['request'], before, hashlib.sha256(raw).hexdigest()


def load_acceptance(path):
    raw = path.read_bytes()
    reply = json.loads(raw)
    request, request_sha = load_submission(path.parent)
    need(type(reply['requestContractVersion']) is int and reply['requestContractVersion'] == 2
         and reply['outcome'] == 'responded' and reply['response']['kind'] == 'task'
         and isinstance(reply['context'], dict)
         and canonical(reply['context']) == canonical(request['context']),
         'Expected a task acceptance for the original fenced context')
    task = reply['response']['task']
    task_id = task['taskId']
    need(str(uuid.UUID(task_id)) == task_id, 'Canonical original task ID required')
    meta = dict(taskId=task_id, requestSha256=request_sha)
    submission = request['request']['request']
    check_task(task, meta, submission)
    before = dict(generation=None, fencedRequests=dict(context=request['context']))
    return meta, submission, before, hashlib.sha256(raw).hexdigest()


def check_task(task, meta, submission):
    need(task['taskId'] == meta['taskId']
         and canonical(task['submission']) == canonical(submission),
         'Observed task differs from the original accepted task/submission')
    need(task['status'] in ('queued', 'running', 'succeeded', 'failed', 'cancelled',
                            'interrupted', 'indeterminate'),
         'Unknown task status; retain the original attempt')
    need(task['exitCode'] is None or type(task['exitCode']) is int,
         'Task exit code must be an integer or unknown')
    return task['status'] not in ('queued', 'running')


def check_chunks(chunks, sequence):
    for chunk in chunks:
        need(type(chunk['sequence']) is int and chunk['sequence'] > sequence,
             'Output cursor did not advance; saved partial output retained')
        need(isinstance(chunk['bytes'], list)
             and all(type(byte) is int and 0 <= byte <= 255 for byte in chunk['bytes']),
             'Invalid output bytes; saved partial output retained')
        sequence = chunk['sequence']
    return sequence


def write_new(path, value):
    with path.open('x') as stream:
        json.dump(value, stream, ensure_ascii=False, indent=2)
        stream.flush()
        os.fsync(stream.fileno())


def observe(call, endpoint, meta, submission, before, destination, *, follow=False,
            max_wait_seconds=60, pause=time.sleep, monotonic=time.monotonic):
    started = monotonic()
    sequence = 0
    last_summary = None
    original_generation = before['generation']
    with (destination/'observations.jsonl').open('x') as observations, \
            (destination/'output.jsonl').open('x') as output:
        while True:
            info = call(endpoint, {'method': 'info'})['info']
            task = call(endpoint, {'method': 'get_task', 'taskId': meta['taskId']})['task']
            terminal = check_task(task, meta, submission)
            drained = False
            while True:
                chunks = call(endpoint, {'method': 'read_output', 'taskId': meta['taskId'],
                                         'afterSequence': sequence})['chunks']
                if not chunks:
                    drained = True
                    break
                next_sequence = check_chunks(chunks, sequence)
                for chunk in chunks:
                    output.write(json.dumps(chunk) + '\n')
                output.flush()
                sequence = next_sequence
                if monotonic()-started >= max_wait_seconds:
                    break
            summary = dict(taskId=meta['taskId'], status=task['status'], exitCode=task['exitCode'],
                           processId=task.get('processId'), reason=task.get('reason'),
                           outputSequence=sequence, outputBytes=task.get('outputBytes'),
                           outputDrainedAtObservation=drained,
                           outputTruncated=task.get('outputTruncated'),
                           outputRemovedAtMs=task.get('outputRemovedAtMs'),
                           removedOutputBytes=task.get('removedOutputBytes'),
                           terminal=terminal, workerGeneration=info['generation'],
                           originalWorkerGeneration=original_generation,
                           originalContextMatches=canonical(info['fencedRequests']['context'])
                           == canonical(before['fencedRequests']['context']),
                           originalWorkerGenerationMatches=(None if original_generation is None
                                                            else info['generation'] == original_generation),
                           validationPassed=None, liveAuthorityGranted=False,
                           processOwnershipConfirmed=False)
            observations.write(json.dumps(dict(atMs=int(time.time()*1000), **summary)) + '\n')
            observations.flush()
            if summary != last_summary:
                print(json.dumps(summary, ensure_ascii=False), flush=True)
                last_summary = summary
            if terminal or not follow or monotonic()-started >= max_wait_seconds:
                write_new(destination/'last-task.json', task)
                write_new(destination/'summary.json', summary)
                return summary
            pause(2)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    origin = parser.add_mutually_exclusive_group(required=True)
    origin.add_argument('--run-info', type=Path)
    origin.add_argument('--acceptance', type=Path,
                        help='Accepted fenced task response beside the original request.json')
    parser.add_argument('--controller-config', required=True, type=Path)
    parser.add_argument('--report-directory', required=True, type=Path,
                        help='New local directory only; original run files are never changed')
    parser.add_argument('--follow', action='store_true')
    parser.add_argument('--max-wait-seconds', type=int, default=60,
                        help='Observation budget only; expiry never cancels the task')
    args = parser.parse_args()
    need(1 <= args.max_wait_seconds <= 86400, 'Observation budget must be 1..86400 seconds')
    if args.acceptance:
        meta, submission, before, digest = load_acceptance(args.acceptance)
        source_context = dict(acceptance=str(args.acceptance.resolve()), acceptanceSha256=digest)
    else:
        meta, submission, before, digest = load_context(args.run_info)
        source_context = dict(runInfo=str(args.run_info.resolve()), runInfoSha256=digest)
    config = json.loads(args.controller_config.read_bytes())
    endpoint = Path(config['stateDirectory'])/('controller-'+config['instanceId']+'.sock')
    spec = importlib.util.spec_from_file_location('native_observe_rpc',
                                                 Path(__file__).with_name('validate-workflow-native.py'))
    native = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(native)
    # Preflight binding before creating a report. This is historical observation,
    # so a new generation/incarnation is displayed rather than treated as custody.
    check_task(native.call(endpoint, {'method': 'get_task', 'taskId': meta['taskId']})['task'],
               meta, submission)
    args.report_directory.mkdir(parents=True, exist_ok=False)
    write_new(args.report_directory/'observation-context.json',
              dict(**source_context, requestSha256=meta['requestSha256'], taskId=meta['taskId'],
                   readOnly=True, originalRunUnchanged=True))
    observe(native.call, endpoint, meta, submission, before, args.report_directory,
            follow=args.follow, max_wait_seconds=args.max_wait_seconds)


if __name__ == '__main__':
    main()
