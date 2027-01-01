#!/usr/bin/env python3
"""Daily updater checks. Default updater-dev; full component builds are explicit.

Windows checks use the installed worker only as a runner; they never install a
runtime. Full Main33 remains a separate, explicit integration scenario.
"""
import argparse
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path, PureWindowsPath
import re
import shutil
import subprocess
import sys
import time
import uuid
import zipfile

ROOT = Path(__file__).resolve().parents[1]
PROFILES = ROOT / 'scripts/updater-check-profiles.json'
FOCUS_GROUPS = ('runtime-replacement', 'supervisor-abort', 'journal-wal')
FOCUS_CATALOG = ROOT / 'scripts/updater-focus-catalog.json'
WINDOWS_TASK_TIMEOUT_MS = {'focus': 60 * 60_000, 'full': 90 * 60_000, 'updater-dev': 60 * 60_000}


def load(name, filename):
    spec = importlib.util.spec_from_file_location(name, ROOT / 'scripts' / filename)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def test_specs(profile, platform):
    return [spec for spec in profile['tests']
            if platform in spec.get('platforms', ('local', 'windows'))]


def plan(mode, platform):
    profile = json.loads(PROFILES.read_text())['modes'][mode]
    commands = [dict(name='build', executable='cargo', arguments=profile['build'])]
    if platform == 'local' and mode == 'full':
        commands += [dict(name='workspace-tests', executable='cargo', arguments=[
            'test', '--workspace', '--locked', '--offline', '--features',
            profile['build'][profile['build'].index('--features')+1]])]
        commands += [dict(name=n, executable='npm', arguments=['run', n]) for n in
                     ('check:contracts', 'test:desktop-preparation', 'typecheck', 'build:ui')]
    else:
        commands += [dict(name=t['name'], executable='cargo', arguments=t['arguments'])
                     for t in test_specs(profile, platform)]
    if platform == 'local':
        # Both suites exercise the Debian operator without a Windows connection.
        commands[1:1] = [dict(name=name, executable=sys.executable, arguments=['scripts/test-' + name + '.py'])
                         for name in ('installed-update-operator', 'installed-cycle')]
    return dict(mode=mode, platform=platform, components=[c for c in profile['components'] if c != 'desktop' or platform == 'windows'],
                desktop=profile['desktop'] and platform == 'windows', desktopRequiredOnWindows=profile['desktop'],
                endToEndUpdateValidated=False, commands=commands)


def focus_plan(group, platform="local"):
    """Explicit diagnostic. Never consume a planner recommendation as a command."""
    if FOCUS_CATALOG.is_symlink() or not FOCUS_CATALOG.is_file():
        raise ValueError('Focus catalog must be a regular file')
    raw = FOCUS_CATALOG.read_bytes()
    return focus_selection(group, platform, raw, PROFILES.read_bytes())


def focus_selection(group, platform, raw, profiles):
    catalog = json.loads(raw)
    if (type(catalog['schemaVersion']) is not int or catalog['schemaVersion'] != 1 or group not in FOCUS_GROUPS
            or (group == 'runtime-replacement' and catalog['areas'].get(group) != [group])
            or (group != 'runtime-replacement' and group in catalog['areas'])):
        raise ValueError('Unsupported focus catalog or group')
    entry = catalog['groups'][group]
    if entry['requires'] != [] or entry['suite'] != 'updater-unit-tests':
        raise ValueError('Unsupported focus dependencies or suite')
    for key in ('common', 'windows'):
        names = entry[key]
        required = key == 'common' or group == 'runtime-replacement'
        if not isinstance(names, list) or (required and not names) or any(
                not isinstance(name, str) or not re.fullmatch(r'\w+(?:::\w+)+', name) for name in names):
            raise ValueError('Invalid focus test names')
    all_names = entry['common'] + entry['windows']
    if len(set(all_names)) != len(all_names):
        raise ValueError('Duplicate focus test')
    profile = json.loads(profiles)['modes']['updater-dev']
    suite, = [spec for spec in test_specs(profile, platform) if spec['name'] == entry['suite']]
    windows = platform == 'windows'
    names = all_names if windows else entry['common']
    args = list(suite['arguments'])
    if windows:
        args.append('--message-format=json')
    args += ['--', '--exact', '--format=pretty', '--test-threads=1', *names]
    command = dict(name=group, executable='cargo.exe' if windows else 'cargo', arguments=args)
    return dict(mode='focus', platform=platform, group=group, catalogSha256=hashlib.sha256(raw).hexdigest(),
                components=['updater'], desktop=False, expectedTests=names,
                windowsOnlyTests=entry['windows'], commands=[command],
                releaseValidated=False, endToEndUpdateValidated=False, selection='manual')


def current_focus(saved, base, platform):
    from wb_diag import check_plan
    current = check_plan.plan(base, [])
    # Compare JSON types too (True == 1 in Python). No commands from the saved plan.
    if json.dumps(saved, sort_keys=True) != json.dumps(current, sort_keys=True):
        raise ValueError('Stale or modified focus plan; regenerate full check-plan output')
    it = current['iteration']
    if (it['schemaVersion'] != 1 or not it['automatic'] or it['blockers']
            or it['groups'] != ['runtime-replacement'] or not it['localInputsSha256']):
        raise ValueError('Focus selection blocked: ' + str(it['blockers']))
    if platform == 'windows' and any(current['layers'][k] for k in ('staged','unstaged','untracked')):
        raise ValueError('Windows focus requires committed changes only')
    selected = focus_plan(it['groups'][0], platform)
    if it['catalogSha256'] != selected['catalogSha256']:
        raise ValueError('Focus catalog changed')
    return dict(selected, selection='check-plan', checkPlan=current, baseRef=base)


def recheck_focus(selected):
    if selected.get('selection') == 'check-plan':
        fresh = current_focus(selected['checkPlan'], selected['baseRef'], selected['platform'])
        if fresh != selected:
            raise ValueError('Focus selection changed before execution')


def focus_archive(path, pin, selected):
    export = load('focus_export', 'export-source.py')
    commit, dirty, sources = export.capture_sources()
    manifest = json.loads(frozen_focus_bytes(path, pin)[0])
    expected = [dict(path=name, bytes=len(data), sha256=hashlib.sha256(data).hexdigest())
                for name, data in sources]
    if (dirty or commit != pin['sourceCommit'] or manifest['files'] != expected
            or manifest['includesBuiltUi'] or manifest['dirty'] is not False):
        raise ValueError('Focus requires a clean source-only archive matching this checkout')
    if selected['catalogSha256'] != hashlib.sha256(dict(sources)['scripts/updater-focus-catalog.json']).hexdigest():
        raise ValueError('Focus catalog differs from archive')
    return dict(sourceCommit=commit, archiveSha256=pin['archiveSha256'],
                manifestSha256=pin['manifestSha256'], catalogSha256=selected['catalogSha256'])


def frozen_focus_bytes(path, pin):
    with Path(path).open('rb') as source:
        raw = source.read(128 * 1024**2 + 1)
    if len(raw) > 128 * 1024**2 or hashlib.sha256(raw).hexdigest() != pin['archiveSha256']:
        raise ValueError('Focus source archive changed')
    with zipfile.ZipFile(io.BytesIO(raw)) as z:
        manifest = z.read('winbridge/winbridge-source-manifest.json')
        if hashlib.sha256(manifest).hexdigest() != pin['manifestSha256']:
            raise ValueError('Focus manifest changed')
        return (manifest, z.read('winbridge/scripts/updater-focus-catalog.json'),
                z.read('winbridge/scripts/updater-check-profiles.json'))


def verify_windows_focus(report, meta, source_archive, files):
    pin = meta['source']
    _, raw, profiles = frozen_focus_bytes(source_archive or meta['sourceArchivePath'], pin)
    group = meta['selection']['group']
    selection = focus_selection(group, 'windows', raw, profiles)
    digest = selection['catalogSha256']
    identity = {k: pin[k] for k in ('sourceCommit', 'archiveSha256', 'manifestSha256')}
    if (meta['verifiedArchive'] != dict(identity, catalogSha256=digest)
            or report['catalogSha256'] != digest or report['manifestSha256'] != pin['manifestSha256']
            or report['validationMode'] != 'focus' or report['platform'] != 'windows'
            or report['passed'] is not True or report['releaseValidated'] is not False
            or any(report[k] is not False for k in ('runtimeApplied', 'windowsOpened',
                                                     'networkStarted', 'endToEndUpdateValidated'))):
        raise ValueError('Unexpected Windows focus receipt')
    command, = report['commands']
    if (any(command[k] != v for k, v in selection['commands'][0].items())
            or type(command['exitCode']) is not int or command['exitCode'] != 0
            or command['stdout'] != group + '.jsonl'):
        raise ValueError('Focus command differs from frozen selection')
    text = files[command['stdout']].decode('utf-8-sig').replace('\r\n', '\n')
    verify_focus_output(text, selection['expectedTests'])


def verify_focus_output(text, expected):
    rows = re.findall(r'^test (\S+) \.\.\. (.+)$', text, re.MULTILINE)
    totals = re.findall(r'^test result: ok\. (\d+) passed; 0 failed; 0 ignored;', text, re.MULTILINE)
    if (not expected or totals != [str(len(expected))]
            or sorted(rows) != sorted((name, 'ok') for name in expected)):
        raise RuntimeError('Focus requires exactly one pass for each selected test')


def save(path, value):
    with path.open('x') as file:
        json.dump(value, file, indent=2, ensure_ascii=False)
        file.flush()
        os.fsync(file.fileno())


def verify_compiled_schema(support, expected):
    if (type(support.get('updaterJournalSchema')) is not int
            or support['updaterJournalSchema'] != expected
            or type(support.get('schemaVersion')) is not int or support['schemaVersion'] != 1
            or support.get('kind') != 'winbridge_updater_bootstrap_support'
            or type(support.get('queryContract')) is not int or support['queryContract'] != 1
            or support.get('descriptor', {}).get('role') != 'updater'):
        raise ValueError('Compiled updater schema differs from source; stop before tests and inspect the runtime cache')


def check_compiled_schema(output, env):
    versions = re.findall(r'^pub const UPDATE_SCHEMA_VERSION: u32 = ([0-9]+);$',
                          (ROOT/'apps/update/src/journal.rs').read_text(), re.M)
    if len(versions) != 1:
        raise ValueError('Cannot determine the source updater schema')
    metadata = subprocess.run(['cargo', 'metadata', '--format-version=1', '--no-deps', '--locked', '--offline'],
                              cwd=ROOT, env=env, capture_output=True, text=True, check=True, timeout=30)
    target = Path(json.loads(metadata.stdout)['target_directory'])
    image = target/'debug'/('winbridge-update.exe' if os.name == 'nt' else 'winbridge-update')
    result = subprocess.run([str(image), '--bootstrap-support'], cwd=ROOT, env=env,
                            capture_output=True, text=True, check=True, timeout=10)
    support = json.loads(result.stdout)
    save(output/'compiled-updater-support.json', support)
    verify_compiled_schema(support, int(versions[0]))
    return support['updaterJournalSchema']


def local_check(selected, output):
    free = shutil.disk_usage(ROOT).free
    if free < 6 * 1024**3:
        raise ValueError('Less than 6 GiB free; no builds started')
    output.mkdir(parents=True, exist_ok=False)
    report = dict(schemaVersion=1, kind='updater_development_checks', **selected,
                  availableBytesBefore=free, passed=False, results=[])
    env = dict(os.environ, CARGO_INCREMENTAL='0', WINBRIDGE_BUILD_WORKSPACE=str(ROOT))
    try:
        for command in selected['commands']:
            available = shutil.disk_usage(ROOT).free
            if available < 6 * 1024**3:
                report['blockedBefore'] = command['name']
                report['availableBytesAtBlock'] = available
                raise RuntimeError('Less than 6 GiB free before '+command['name']
                                   +'; no next stage started; see '+str(output))
            print(command['name']+': '+str([command['executable'], *command['arguments']]), flush=True)
            recheck_focus(selected)
            start = time.monotonic()
            with (output/(command['name']+'.log')).open('w') as log:
                result = subprocess.run([command['executable'], *command['arguments']], cwd=ROOT,
                                        env=env, stdout=log, stderr=subprocess.STDOUT)
            report['results'].append(dict(name=command['name'], exitCode=result.returncode,
                                          availableBytesBefore=available,
                                          availableBytesAfter=shutil.disk_usage(ROOT).free,
                                          elapsedMs=round((time.monotonic()-start)*1000)))
            if result.returncode == 0 and command['executable'] == 'cargo' and command['arguments'][0] == 'test' and '--no-run' not in command['arguments']:
                text = (output/(command['name']+'.log')).read_text()
                if selected['mode'] == 'focus':
                    verify_focus_output(text, selected['expectedTests'])
                counts = re.findall(r'test result: ok\. ([0-9]+) passed; 0 failed;', text)
                if not counts or sum(map(int, counts)) == 0:
                    raise RuntimeError('No tests passed: '+command['name'])
            if result.returncode:
                raise RuntimeError('Failed '+command['name']+'; see '+str(output))
            if command['name'] == 'build':
                report['compiledUpdaterJournalSchema'] = check_compiled_schema(output, env)
        report['passed'] = True
    finally:
        report['availableBytesAfter'] = shutil.disk_usage(ROOT).free
        save(output/'report.json', report)
    if selected['mode'] == 'focus':
        print('Local focus only. Windows, updater-dev and full remain unverified. Report: '+str(output/'report.json'))
    else:
        print('Selected checks passed. Full Main33 was not executed. Report: '+str(output/'report.json'))


def verify_test_selections(commands, profile, parallel=False, files=None):
    prebuilt = load('prebuilt_report', 'prebuilt-test-report.py') if parallel else None
    for spec in test_specs(profile, 'windows'):
        rows=[row for row in commands if row['name']==spec['name']]
        if parallel and spec['name'] in prebuilt.PAIRED:
            compiled=[row for row in commands if row['name']==spec['name']+'-compile']
            if len(rows)!=1 or len(compiled)!=1:
                raise ValueError('Missing/duplicate prebuilt compilation or test')
            prebuilt.verify(rows[0],compiled[0],spec,files)
            continue
        expected=spec['arguments']+['--message-format=json']
        if '--no-run' not in expected:
            expected+=['--','--test-threads=1']
        if (len(rows)!=1 or rows[0]['arguments']!=expected
                or type(rows[0]['exitCode']) is not int or rows[0]['exitCode']!=0):
            raise ValueError('Test selection differs from selected mode: '+spec['name'])


def profile_for_report(meta, source_archive=None):
    # An accepted run belongs to its frozen archive, not the current checkout.
    path = source_archive or meta.get('sourceArchivePath')
    if not path:
        return json.loads(PROFILES.read_text())['modes'][meta['mode']]
    with Path(path).open('rb') as file:
        raw = file.read(128 * 1024 * 1024 + 1)
    if len(raw) > 128 * 1024 * 1024 or hashlib.sha256(raw).hexdigest() != meta['source']['archiveSha256']:
        raise ValueError('Accepted source archive changed; no replacement validation profile')
    with zipfile.ZipFile(io.BytesIO(raw)) as archive:
        manifest = archive.read('winbridge/winbridge-source-manifest.json')
        if hashlib.sha256(manifest).hexdigest() != meta['source']['manifestSha256']:
            raise ValueError('Accepted source manifest changed')
        info = archive.getinfo('winbridge/scripts/updater-check-profiles.json')
        if info.file_size > 65536:
            raise ValueError('Unbounded frozen validation profile')
        return json.loads(archive.read(info))['modes'][meta['mode']]


def verify_desktop_support(inspection, artifact, expected):
    # This records the original owned query process, never a live GUI/exit grant.
    canonical = lambda value: json.dumps(value, sort_keys=True, separators=(',', ':'))
    if (artifact['descriptor'].get('role') != 'desktop'
            or not isinstance(inspection, dict)
            or set(inspection) != {'schemaVersion','kind','image','support','probeProcess',
                                   'readOnly','cleanupVerified','journalBound'}
            or type(inspection.get('schemaVersion')) is not int or inspection['schemaVersion'] != 1
            or inspection.get('kind') != 'desktop_lifecycle_support_inspection'
            or inspection.get('readOnly') is not True or inspection.get('cleanupVerified') is not True
            or inspection.get('journalBound') is not False
            or canonical(inspection.get('image')) != canonical(artifact['query']['image'])):
        raise ValueError('Desktop support inspection image/scope/cleanup differs')
    support, process = inspection['support'], inspection['probeProcess']
    if (not isinstance(support, dict)
            or set(support) != {'schemaVersion','kind','queryContract','descriptor','process',
                                'launchLeaseContract','prepareExitContract'}
            or type(support.get('schemaVersion')) is not int or support['schemaVersion'] != 1
            or support.get('kind') != 'winbridge_desktop_lifecycle_support'
            or canonical(support.get('descriptor')) != canonical(artifact['descriptor'])
            or canonical(support.get('process')) != canonical(process)
            or any(canonical(support.get(key)) != canonical(value) for key,value in expected.items())):
        raise ValueError('Desktop support descriptor/process/contracts differ')
    if (not isinstance(process, dict) or set(process) != {'processId','birth','hostId','sessionId'}
            or type(process.get('processId')) is not int or not 0 < process['processId'] <= 2**32-1
            or type(process.get('sessionId')) is not int or not 0 <= process['sessionId'] <= 2**32-1
            or not isinstance(process.get('birth'), str) or not process['birth']
            or not isinstance(process.get('hostId'), str) or not process['hostId']):
        raise ValueError('Desktop support original probe process malformed')


def verify_desktop_query_effects(effects, artifacts):
    canonical = lambda value: json.dumps(value, sort_keys=True, separators=(',', ':'))
    if (not isinstance(effects, dict) or set(effects) != {'schemaVersion','before','after'}
            or type(effects['schemaVersion']) is not int or effects['schemaVersion'] != 1
            or not isinstance(effects['before'], list)
            or canonical(effects['before']) != canonical(effects['after'])):
        raise ValueError('Desktop query directory effects differ or are missing')
    roles = [entry['descriptor']['role'] for entry in artifacts]
    if (len(roles) != 4 or set(roles) != {'worker','updater','fixture','desktop'}
            or any(type(entry['query']['image']['bytes']) is not int
                   or entry['query']['image']['bytes'] <= 0 for entry in artifacts)):
        raise ValueError('Desktop query image coverage/bytes malformed')
    expected = {entry['descriptor']['role']+'.exe':
                (entry['query']['image']['bytes'], entry['sha256']) for entry in artifacts}
    trap = b'{invalid WinBridge readonly-query trap}'
    for name in ('winbridge-desktop.local.json','winbridge-worker.local.json','winbridge-desktop-state.local.json'):
        expected[name] = (len(trap), hashlib.sha256(trap).hexdigest())
    rows = effects['before']
    if (len(rows) != len(expected) or any(not isinstance(row, dict) or set(row) != {'path','kind','bytes','sha256'} or not isinstance(row['path'], str) for row in rows)
            or len({row['path'] for row in rows}) != len(rows)):
        raise ValueError('Unexpected/duplicate desktop query entries')
    for row in rows:
        if (row['path'] not in expected or row['kind'] != 'file'
                or type(row['bytes']) is not int
                or (row['bytes'],row['sha256']) != expected[row['path']]):
            raise ValueError('Desktop query image/config trap evidence differs')


def verify_required_passes(commands, profile, files):
    """Require exact libtest outcomes in the original Windows group, including parallel runs."""
    for spec in test_specs(profile, 'windows'):
        if 'requiredPasses' not in spec:
            continue  # Previous frozen profiles did not require named outcomes.
        required = spec['requiredPasses']
        name = spec['name']
        output = name + '.jsonl'
        row, = [command for command in commands if command['name'] == name]
        if (not isinstance(required, list) or not required
                or not all(isinstance(t, str) and re.fullmatch('[a-zA-Z0-9_:]+', t) for t in required)
                or len(set(required)) != len(required) or row.get('stdout') != output
                or not isinstance(files, dict) or output not in files):
            raise ValueError('Missing required test evidence: ' + name)
        outcomes = {t: [] for t in required}
        for line in files[output].decode('utf-8-sig').splitlines():
            match = re.fullmatch(r'test (\S+) \.\.\. (.*)', line)
            if match and match[1] in outcomes:
                outcomes[match[1]].append(match[2])
        for test, results in outcomes.items():
            if results != ['ok']:
                raise ValueError('Required test did not pass exactly once: ' + test)


def verify_report(report, meta, source_archive=None, files=None):
    profile = profile_for_report(meta, source_archive)
    commands = report['commands']
    parallel = meta.get('parallelTests', False)
    if (type(parallel) is not bool or report.get('parallelTests', False) is not parallel
            or (parallel and meta['mode'] != 'updater-dev')):
        raise ValueError('Prebuilt parallel mode differs from accepted scope')
    verify_test_selections(commands, profile, parallel, files)
    verify_required_passes(commands, profile, files)
    names = {r['name'] for r in commands if r['exitCode'] == 0}
    expected_tests = {t['name'] for t in test_specs(profile, 'windows')}
    if (report.get('validationMode') != meta['mode'] or report.get('passed') is not True
            or report.get('endToEndUpdateValidated') is not False or report.get('runtimeApplied') is not False
            or report.get('components') != meta['components'] or not expected_tests.issubset(names)):
        raise ValueError('Report coverage/scope differs from selected mode')
    build_name = 'component-build' if meta['mode'] == 'updater-dev' else 'initial-workspace-build'
    builds = [r for r in commands if r['name'] == build_name]
    if len(builds) != 1 or builds[0]['arguments'] != profile['build']+['--message-format=json']:
        raise ValueError('Compiler selection differs from selected mode')
    extra_compiles = {name+'-compile' for name in ('updater-unit-tests','worker-update-control')} if parallel else set()
    if meta['mode'] == 'updater-dev' and names != expected_tests | {build_name} | extra_compiles:
        raise ValueError('Unexpected stage in updater-dev')
    if meta.get('keepQueryCopies') is True and report.get('artifactQueryCopies') != {
            'status': 'retained', 'reason': 'requested'}:
        raise ValueError('Requested verified query copies were not retained')
    if [a['descriptor']['role'] for a in report['artifacts']] != profile['roles']:
        raise ValueError('Artifact role coverage differs')
    for artifact in report['artifacts']:
        build, query = artifact['descriptor']['build'], artifact['query']
        if (build['sourceDirty'] is not False or build['sourceCommit'] != meta['source']['sourceCommit']
                or build['sourceManifestSha256'] != meta['source']['manifestSha256']
                or query['cleanupVerified'] is not True or query['readOnly'] is not True
                or query['image']['sha256'] != artifact['sha256']):
            raise ValueError('Executable provenance/cleanup differs')

    if 'desktopLifecycleSupport' in profile:
        desktop, = [entry for entry in report['artifacts'] if entry['descriptor']['role'] == 'desktop']
        verify_desktop_support(report.get('desktopLifecycleSupport'), desktop, profile['desktopLifecycleSupport'])
        verify_desktop_query_effects(report.get('desktopLifecycleSupportEffects'), report['artifacts'])
    if profile.get('desktopBackgroundSupport') and report.get('desktopBackgroundSupport') is not True:
        raise ValueError('Compiled Desktop background support proof missing')


def read_verified_report(directory, with_files=False):
    # Parse the bytes that were actually verified. A fresh read after hashing
    # could race a changed shared-folder report and silently use unverified data.
    reader = load('updater_report_reader', 'summarize-update-timings.py')
    files = reader.verified_files(directory)
    if 'report.json' not in files:
        raise ValueError('Missing measurement report')
    report = json.loads(files['report.json'].decode('utf-8-sig'))
    return (report, files) if with_files else report


def observe(meta_path, source_archive=None):
    native = load('updater_rpc', 'validate-workflow-native.py')
    meta = json.loads(meta_path.read_text())
    if not meta.get('taskId'):
        raise ValueError('Acceptance unknown; reconcile the saved request/context. Do not resubmit.')
    cfg = json.loads(Path(meta['controllerConfig']).read_text())
    endpoint = Path(cfg['stateDirectory'])/('controller-'+cfg['instanceId']+'.sock')
    cursor = 0
    delay = 2
    running_seen = False
    last_progress = last_report = time.monotonic()
    while True:
        task = native.call(endpoint, dict(method='get_task', taskId=meta['taskId']))['task']
        previous_cursor = cursor
        while True:
            page = native.call(endpoint, dict(method='read_output', taskId=meta['taskId'], afterSequence=cursor))['chunks']
            if not page:
                break
            for chunk in page:
                if chunk['sequence'] <= cursor:
                    raise ValueError(f'Non-advancing output for {meta["taskId"]}. Observe the same task.')
                cursor = chunk['sequence']
                print(bytes(chunk['bytes']).decode('utf-8', errors='replace'), end='', flush=True)
        if task['status'] not in ('queued', 'running'):
            break
        now = time.monotonic()
        started = not running_seen and task['status'] == 'running'
        running_seen |= started
        if started or cursor != previous_cursor:
            last_progress = last_report = now
        remaining = 600 - (now - last_progress)
        if remaining <= 0:
            raise TimeoutError(f"Windows task {meta['taskId']} indeterminate after 600s without progress. "
                               f"No cancellation or resubmission. Observe with --observe {meta_path}")
        if now - last_report >= 60:
            print(f"Windows task {meta['taskId']} {task['status']}, output sequence {cursor}, "
                  f"{remaining:.0f}s until idle timeout", flush=True)
            last_report = now
        if cursor != previous_cursor:
            delay = 2
        time.sleep(min(delay, remaining))
        if cursor == previous_cursor:
            delay = min(delay * 2, 8)
    terminal = meta_path.with_name('terminal.json')
    if not terminal.exists():
        save(terminal, task)
    report_root = Path(meta['reportDirectory'])
    if task['status'] != 'succeeded' or task['exitCode'] != 0:
        detail = task.get('reason') or 'No worker failure reason'
        try:
            report = read_verified_report(report_root)
            if isinstance(report, dict) and report.get('passed') is False and isinstance(report.get('error'), str):
                detail = report['error']
        except (OSError, ValueError, KeyError, TypeError) as error:
            detail += f' (verified report unavailable: {error})'
        raise RuntimeError(f"Windows task {task['status']} (exit {task['exitCode']}). {detail}. "
                           f"Accepted run {meta_path}. Reports {report_root}")
    report, files = read_verified_report(report_root, with_files=True)
    if meta['mode'] == 'focus':
        verify_windows_focus(report, meta, source_archive, files)
        print('Windows focus only. No installation or release credit. Report: '+str(report_root/'report.json'))
        return
    verify_report(report, meta, source_archive, files)
    print('\nSelected Windows checks passed; full Main33 not executed. Report: '+str(report_root/'report.json'))


def validation_project(info, name):
    if (info['platform'] != 'windows' or info['activeTaskCount'] or info.get('maintenanceAvailable') is not True
            or info.get('maintenanceError') or info.get('journalRecoveryRequired')
            or info['controllerConnection']['state'] != 'connected'):
        raise ValueError('Healthy idle connected worker with execution enabled required')
    project = next((p for p in info['projects'] if p['id'] == name and p['allowDirectCommands']), None)
    if project is None:
        raise ValueError(f'Worker must advertise project {name!r} with direct commands enabled')
    return project


def windows_check(args, selected):
    if not args.source_archive:
        raise ValueError('--source-archive required for Windows; export clean sources first')
    health = load('updater_archive', 'validate-update-health-actor-native.py')
    native = load('updater_rpc', 'validate-workflow-native.py')
    common = load('updater_submit', 'run-update-service-main-native.py')
    pin = health.archive_pin(args.source_archive, require_built_ui=selected['desktop'])
    with zipfile.ZipFile(args.source_archive) as z:
        if z.read('winbridge/scripts/updater-check-profiles.json') != PROFILES.read_bytes():
            raise ValueError('Archive has a different check profile; export current sources')
    if args.mode == 'focus':
        identity = focus_archive(args.source_archive, pin, selected)
    free = shutil.disk_usage(ROOT).free
    if free < 6*1024**3:
        raise ValueError('Less than 6 GiB Debian free')
    cfg = json.loads(args.controller_config.read_text())
    endpoint = Path(cfg['stateDirectory'])/('controller-'+cfg['instanceId']+'.sock')
    info = native.call(endpoint, dict(method='info'))['info']
    project = validation_project(info, args.project)
    run = time.strftime('%Y%m%d-%H%M%S', time.gmtime())+'-'+uuid.uuid4().hex[:8]
    local = ROOT/'.winbridge/updater-dev'/run
    local.mkdir(parents=True)
    report = Path('/mnt/hgfs/shared/WinBridge/updater-dev')/run/'result'
    peer = PureWindowsPath('K:/VMs/shared/WinBridge/updater-dev')/run/'result'
    archive = PureWindowsPath('K:/VMs/shared')/args.source_archive.resolve().relative_to('/mnt/hgfs/shared')
    work = PureWindowsPath(project['workspaceRoot'])/'workflow-validation'/('retained-updater-dev-'+run)
    ps = native.ps_string
    keep_query_switch = ' -KeepQueryCopies' if args.keep_query_copies else ''
    focus_switch = ' -FocusGroup ' + ps(selected['group']) if args.mode == 'focus' else ''
    parallel_switch = ' -ParallelTests' if getattr(args, 'parallel_tests', False) else ''
    script = f'''$ErrorActionPreference='Stop';$ProgressPreference='SilentlyContinue'
$work={ps(str(work))};$archive={ps(str(archive))};$peer={ps(str(peer))}
foreach($path in @($work,$archive,$peer)){{
 $ancestor=[IO.Path]::GetFullPath($path)
 while($ancestor){{
  try{{if([IO.File]::GetAttributes($ancestor) -band [IO.FileAttributes]::ReparsePoint){{throw 'Linked diagnostic path'}}}}catch [IO.FileNotFoundException]{{}}catch [IO.DirectoryNotFoundException]{{}}
  $ancestor=[IO.Path]::GetDirectoryName($ancestor)
 }}
}}
if(Test-Path -LiteralPath $work){{throw 'Existing diagnostic preserved; no replay'}}
if([IO.DriveInfo]::new('K:\\').AvailableFreeSpace -lt 6GB){{throw 'Less than 6 GiB Windows free'}}
New-Item -ItemType Directory -Path $work|Out-Null
$copy=Join-Path $work 'source.zip';[IO.File]::Copy($archive,$copy,$false)
if((Get-FileHash -LiteralPath $copy -Algorithm SHA256).Hash.ToLowerInvariant() -cne {ps(pin['archiveSha256'])}){{throw 'Archive copy changed'}}
Expand-Archive -LiteralPath $copy -DestinationPath $work
& pwsh.exe -NoProfile -NonInteractive -File (Join-Path $work 'winbridge/scripts/test-compiler-cache-native.ps1') -SourceDirectory (Join-Path $work 'winbridge') -ReportDirectory (Join-Path $work 'reports') -Mode {ps(args.mode)}{keep_query_switch}{parallel_switch}{focus_switch}
$code=$LASTEXITCODE
if(Test-Path -LiteralPath (Join-Path $work 'reports')){{
 [void][IO.Directory]::CreateDirectory($peer)
 foreach($f in Get-ChildItem -LiteralPath (Join-Path $work 'reports') -File){{[IO.File]::Copy($f.FullName,(Join-Path $peer $f.Name),$false)}}
}}
exit $code
'''
    # Cold full builds include desktop and every native group. This is the
    # outer compiler/test task budget, not an updater startup/RPC deadline.
    task_timeout_ms = WINDOWS_TASK_TIMEOUT_MS[args.mode]
    request = dict(protocolVersion=1, requestId=str(uuid.uuid4()), projectId=project['id'],
                   idempotencyKey='updater-dev-'+run, timeoutMs=task_timeout_ms,
                   command=dict(kind='direct', executable='pwsh.exe',
                                arguments=['-NoProfile','-NonInteractive','-Command',script], workingDirectory='.'))
    envelope = dict(requestContractVersion=2, context=info['fencedRequests']['context'],
                    request=dict(method='submit', request=request))
    recheck_focus(selected)
    save(local/'request.json', envelope)
    meta = dict(schemaVersion=1, mode=args.mode, components=selected['components'], taskId=None, source=pin,
                sourceArchivePath=str(args.source_archive.resolve()),
                controllerConfig=str(args.controller_config.resolve()), reportDirectory=str(report),
                availableBytesBefore=free, taskTimeoutMs=task_timeout_ms, keepQueryCopies=args.keep_query_copies)
    if getattr(args, 'parallel_tests', False):meta['parallelTests'] = True
    if args.mode == 'focus':
        meta.update(verifiedArchive=identity, selection=selected)
    save(local/'run-info.json', meta)
    print('Windows: installed worker only; no desktop/windows/network test listeners; mode='+args.mode
          +'; task timeout='+str(task_timeout_ms)+'ms', flush=True)
    print('Saved request: '+str(local/'run-info.json'), flush=True)
    reply = common.submit_fenced(native, endpoint, envelope)
    save(local/'acceptance.json', reply)
    if (reply.get('outcome') != 'responded' or reply.get('context') != envelope['context']
            or reply.get('response', {}).get('kind') != 'task'):
        raise ValueError('Unknown/rejected acceptance; inspect '+str(local/'run-info.json')+'; never replay blindly')
    meta['taskId'] = reply['response']['task']['taskId']
    # Keep the create-only original intent; task receipt is a separate file.
    save(local/'accepted-run-info.json', meta)
    print('Observe same task: '+str(local/'accepted-run-info.json'), flush=True)
    observe(local/'accepted-run-info.json')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    choice = parser.add_mutually_exclusive_group()
    choice.add_argument('--focus-plan', type=Path, help='Revalidate complete wb.py check-plan JSON')
    parser.add_argument('--focus-base', help='Same base ref as check-plan (default origin/main)')
    choice.add_argument('--focus-group', choices=FOCUS_GROUPS,
                        help='Run exact diagnostic tests only; no profile or release credit')
    choice.add_argument('--mode', choices=('updater-dev','full'), default=json.loads(PROFILES.read_text())['defaultMode'])
    parser.add_argument('--platform', choices=('local','windows'), default='local')
    parser.add_argument('--source-archive', type=Path)
    parser.add_argument('--controller-config', type=Path, default=ROOT/'.winbridge/controller-snapshot.local.json')
    parser.add_argument('--project', default='snapshot-fixture', help='Registered Windows project for the validation task')
    parser.add_argument('--output-directory', type=Path)
    parser.add_argument('--dry-run', action='store_true')
    parser.add_argument('--parallel-tests', action='store_true', help='Opt-in prebuilt test pair; Windows updater-dev only')
    parser.add_argument('--observe', type=Path, help='Observe an accepted run; never submit again')
    parser.add_argument('--keep-query-copies', action='store_true',
                        help='Retain native verified EXE copies for an explicitly planned follow-up')
    args = parser.parse_args()
    if args.focus_base and not args.focus_plan:
        parser.error('--focus-base requires --focus-plan')
    if args.focus_group or args.focus_plan:
        if args.observe or args.keep_query_copies or args.parallel_tests or (args.platform == 'local' and args.source_archive):
            parser.error('Focus is a standalone diagnostic')
        args.mode = 'focus'
    if args.parallel_tests and (args.platform != 'windows' or args.mode != 'updater-dev' or args.observe):
        parser.error('--parallel-tests is only for a new Windows updater-dev run')
    if args.keep_query_copies and (args.platform != 'windows' or args.observe):
        parser.error('--keep-query-copies is only for a new Windows run')
    if args.observe:
        observe(args.observe, args.source_archive)
        return
    if args.focus_plan:
        from wb_diag import check_plan
        saved = json.loads(args.focus_plan.read_text(), object_pairs_hook=check_plan.unique_fields)
        selected = current_focus(saved, args.focus_base or 'origin/main', args.platform)
    elif args.focus_group:
        selected = focus_plan(args.focus_group, args.platform)
    else:
        selected = plan(args.mode, args.platform)
    if args.parallel_tests:selected['parallelTests'] = True
    if args.keep_query_copies:
        selected['keepQueryCopies'] = True
    if args.dry_run:
        print(json.dumps(selected, indent=2))
    elif args.platform == 'windows':
        windows_check(args, selected)
    else:
        output = args.output_directory or ROOT/'.winbridge/updater-dev'/('local-'+time.strftime('%Y%m%d-%H%M%S')+'-'+uuid.uuid4().hex[:8])
        local_check(selected, output)


if __name__ == '__main__':
    main()
