#!/usr/bin/env python3
"""Run the single reviewed d8c9011 → 647f459 Save/Exit test in runtime-test."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import uuid

from importlib.util import module_from_spec, spec_from_file_location


REPOSITORY = Path('/home/user1/winbridge')
SHARED = Path('/mnt/hgfs/shared/WinBridge/sources/activation-headroom-203-20261119')
HELPERS = SHARED / 'save-exit-gate-647f459'
TEMPLATE = HELPERS / 'dispatch-template.ps1'
PINS = {
    SHARED / 'winbridge-20261119T233257Z-647f459-776ebd96.zip':
        'dd452b2d6651d83404eaaed193eae5417332ca480621fe94c2a673e875a0d1b3',
    TEMPLATE: '64241ea4c38b264ae1f2994e5c1548878f7aa4b770735aa8b761274060204ea8',
    HELPERS / 'test-windows-installed-update-desktop.ps1':
        'f12bd836f286a67bfa4e4670c7689d82f3378d9d0e1129d23a1319e7ab432cce',
    HELPERS / 'session-runtime.ps1':
        '2f1fc0e9e8365dd9404230421650cf433150da2ad9ef474a82dfc91cd3769993',
    HELPERS / 'lib/native-desktop-windows.ps1':
        '0bb1813938702caffea577cf9c399026e971520cb55e5d57cd8f2fba88c9e7ef',
    HELPERS / 'test-windows-completed-cold-start.ps1':
        '2da9d73ef25ae6524dbb32b328fff9e8ee3ee13e7a4f5ca76d8698da50b592f9',
}
WORKER_COMMIT = 'd8c9011af86b5f04f899184dec79b0599946bfbc'
WORKER_MANIFEST = '70d3c031c8f215c76408b838663c28992b725a54be40277ec13e19b6d0462b79'
TEST_INSTANCE = 'installed-update-test-203'
RECEIPT_DIRECTORY = REPOSITORY / '.winbridge/review-2026-11-19/integrated-gate-save-exit203'
MINIMUM_WINDOWS_BYTES = 6 * 1024**3


def load(filename):
    spec = spec_from_file_location(filename, REPOSITORY / 'scripts' / filename)
    module = module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def need(condition, message):
    if not condition:
        raise ValueError(message)


def check_package():
    for path, expected in PINS.items():
        with path.open('rb') as stream:
            need(hashlib.file_digest(stream, 'sha256').hexdigest() == expected,
                 f'Published package or helper changed: {path}')
    template = TEMPLATE.read_bytes()
    need(hashlib.sha256(template).hexdigest() == PINS[TEMPLATE], 'The template changed during reading')
    return template.decode('utf-8')


def check_shared_capacity():
    available = shutil.disk_usage(SHARED).free
    need(available >= MINIMUM_WINDOWS_BYTES,
         f'Windows shared drive has {available / 1024**3:.2f} GiB free. '
         'Save/Exit requires at least 6 GiB before dispatch.')


def check_worker(info, instance, port):
    context = info['fencedRequests']['context']
    connection = info['controllerConnection'] or {}
    need(info['instanceId'] == context['instanceId'] == instance and
         connection.get('state') == 'connected' and
         connection.get('url') == f'ws://192.168.44.203:{port}' and
         info['activeTaskCount'] == 0 and not info.get('maintenanceError') and
         not info.get('journalRecoveryRequired'), f'Expected idle worker {instance} connected to {port}')
    if instance == TEST_INSTANCE:
        identity = info['build']
        need(identity['sourceCommit'] == WORKER_COMMIT and identity['sourceDirty'] is False and
             identity['sourceManifestSha256'] == WORKER_MANIFEST,
             'Live test worker differs from the prepared source')
    return info['generation'], context


def render(template, generation, incarnation):
    for field, value in (('__BASELINE_GENERATION__', generation), ('__BASELINE_INCARNATION__', incarnation)):
        need(str(uuid.UUID(value)) == value and template.count(field) == 1,
             f'Expected a canonical UUID for {field} and one template placeholder')
        template = template.replace(field, value)
    return template


def baseline_fixture(native, observer, endpoint, task_id):
    task = native.call(endpoint, {'method': 'get_task', 'taskId': task_id})['task']
    submission = task['submission']
    need(task['taskId'] == task_id and task['status'] == 'succeeded' and
         type(task['exitCode']) is int and task['exitCode'] == 0 and submission['projectId'] == 'fixture' and
         submission['command'] == {'kind': 'recipe', 'recipeId': 'fixture-success', 'arguments': []} and
         0 < task['outputBytes'] <= 4096 and not task['outputTruncated'] and
         not task['outputRemovedAtMs'], 'Expected a successful baseline fixture with its original output')
    chunks = native.call(endpoint, {'method': 'read_output', 'taskId': task_id, 'afterSequence': 0})['chunks']
    observer.check_chunks(chunks, 0)
    need({chunk['stream'] for chunk in chunks} == {'stdout', 'stderr'} and
         sum(len(chunk['bytes']) for chunk in chunks) == task['outputBytes'],
         'Baseline fixture output is incomplete')
    return {'task': task, 'chunks': chunks}


def dispatch(native, runner, observer, working, test, template, task_id, record):
    need(not record.exists(), f'Saved attempt already exists. Observe {record}, without a new submission.')
    test_info = native.call(test, {'method': 'info'})['info']
    test_generation, test_context = check_worker(test_info, TEST_INSTANCE, 1144)
    fixture = baseline_fixture(native, observer, test, task_id)
    script = render(template, test_generation, test_context['journalIncarnation'])
    need(check_worker(native.call(test, {'method': 'info'})['info'], TEST_INSTANCE, 1144)
         == (test_generation, test_context), 'The test worker changed during preflight')
    info = native.call(working, {'method': 'info'})['info']
    _, context = check_worker(info, 'local-development', 1143)
    submission = {
        'protocolVersion': 1, 'requestId': str(uuid.uuid4()), 'projectId': 'snapshot-fixture',
        'idempotencyKey': 'native-203-save-exit-d8c9011-to-647f459',
        'timeoutMs': 2000000, 'command': {
            'kind': 'direct', 'executable': 'pwsh.exe',
            'arguments': ['-NoProfile', '-NonInteractive', '-Command', script],
            'workingDirectory': '.',
        },
    }
    request = {'requestContractVersion': 2, 'context': context,
               'request': {'method': 'submit', 'request': submission}}
    record.mkdir(exist_ok=False)
    runner.write_new(record / 'baseline-fixture.json', fixture)
    runner.write_new(record / 'test-info-before.json', test_info)
    runner.write_new(record / 'info-before.json', info)
    runner.write_new(record / 'request.json', request)
    print(f'Original request: {record / "request.json"}', flush=True)
    reply = runner.submit_fenced(native, working, request)
    runner.write_new(record / 'acceptance.json', reply)
    meta, _, _, _ = observer.load_acceptance(record / 'acceptance.json')
    print(json.dumps({'taskId': meta['taskId'], 'acceptance': str(record / 'acceptance.json')}))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--submit', action='store_true',
                        help='Open the marked test Desktop and submit the real update to runtime-test')
    parser.add_argument('--fixture-task-id', help='Completed fixture-success task on the live d8c9011 test worker')
    args = parser.parse_args()
    template = check_package()
    check_shared_capacity()
    native = load('validate-workflow-native.py')
    test_owner = json.loads(
        (REPOSITORY / '.winbridge/review-2026-11-18/controller-test-owner.json').read_bytes()
    )
    test = Path(test_owner['endpoint'])
    if not args.submit:
        print('Archive, template and helper hashes match.', flush=True)
        test_info = native.call(test, {'method': 'info'})['info']
        generation, context = check_worker(test_info, TEST_INSTANCE, 1144)
        render(template, generation, context['journalIncarnation'])
        print(json.dumps({'ready': True, 'testGeneration': generation, 'testContext': context}))
        return
    if not args.fixture_task_id or str(uuid.UUID(args.fixture_task_id)) != args.fixture_task_id:
        parser.error('--submit requires a canonical --fixture-task-id from the test worker')
    working = REPOSITORY / '.winbridge/controller-session/controller-local-development.sock'
    dispatch(native, load('run-update-service-main-native.py'), load('observe-updater-run-native.py'),
             working, test, template, args.fixture_task_id, RECEIPT_DIRECTORY)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, OSError, ValueError) as error:
        raise SystemExit(str(error)) from None
