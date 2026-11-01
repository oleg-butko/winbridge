#!/usr/bin/env python3
"""Read-only audit of complete source A/B timing, never a startup/owner grant."""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import statistics
import zipfile


def need(value, message):
    if not value:
        raise ValueError(message)


def validate(report, files, info, pin):
    need(report['schemaVersion'] == 1 and report['kind'] == 'source_verification_timing'
         and report['passed'] is True and report['error'] is None, 'Incomplete report')
    for field in ('runtimeApplied', 'installedRuntimeApplied', 'networkStarted', 'windowsOpened'):
        need(report[field] is False, 'Unexpected effects')
    for key in ('sourceCommit', 'sourceManifestSha256', 'sourceArchiveSha256'):
        need(report[key] == pin[key], 'Producer differs: ' + key)
    for key in ('referenceUpdater', 'referenceUpdaterSha256', 'referenceSource', 'referenceManifestSha256'):
        need(report[key] == info[key], 'Reference differs: ' + key)
    build = report['candidateBuild']
    need(build['sourceCommit'] == pin['sourceCommit'] and build['sourceDirty'] is False
         and build['sourceManifestSha256'] == pin['sourceManifestSha256']
         and re.fullmatch('[0-9a-f]{64}', report['candidateSha256']), 'Candidate identity differs')
    need(len(report['commands']) == 2, 'Missing/repeated Cargo group')
    required = (
        ('source-guards', ['test', '-p', 'winbridge-workspace-sync', '--lib', 'source_tree::hashing::tests::', '--locked', '--offline', '--', '--test-threads=1', '--nocapture']),
        ('updater-build', ['build', '-p', 'winbridge-update', '--features', 'bundled-sqlite', '--bin', 'winbridge-update', '--locked', '--offline']),
    )
    for command, (name, args) in zip(report['commands'], required):
        need(command['name'] == name and command['executable'] == 'cargo'
             and command['arguments'] == args and command['exitCode'] == 0, 'Wrong Cargo selection')
        need(command['log'] == name + '.log' and command['elapsedMs'] >= 0, 'Wrong log/timing')
    log = re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]', '', files['source-guards.log'].decode('utf-8-sig'))
    prefix = 'source_tree::hashing::tests::'
    names = re.findall(r'^test (' + re.escape(prefix) + r'\w+) \.\.\.', log, re.M)
    expected = {prefix + name for name in (
        'readers_are_bounded_joined_and_never_skip_errors_or_spawn_fallback',
        'panic_fails_closed_after_other_chunks_finish_and_empty_input_spawns_nothing',
        'complete_streamed_inventory_matches_reference_and_rejects_changed_missing_unknown_and_types')}
    need(len(names) == 3 and set(names) == expected
         and len(re.findall(r'^running 3 tests\s*$', log, re.M)) == 1
         and len(re.findall(r'^test result:', log, re.M)) == 1
         and 'test result: ok. 3 passed; 0 failed; 0 ignored;' in log, 'Native guards incomplete')
    samples = report['samples']
    need(len(samples) == 8 and [s['arm'] for s in samples] == list('ABABBAAB'), 'A/B order differs')
    result = samples[0]['result']
    need(result == info['expectedResult'], 'Reference result differs')
    for index, sample in enumerate(samples):
        need(sample['result'] == result and sample['warmup'] is (index < 2), 'Sample contents differ')
        need(type(sample['elapsedMs']) is int and sample['elapsedMs'] > 0, 'Invalid sample time')
        need(sample['arguments'] == ['verify-source', info['referenceSource'], info['referenceManifestSha256']], 'Wrong verification command')
        if sample['arm'] == 'A':
            need(sample['executable'] == info['referenceUpdater'], 'Wrong baseline image')
        else:
            need(sample['executable'].lower().endswith('\\test-build-cache\\debug\\winbridge-update.exe'), 'Wrong candidate image')
    times = {arm: [s['elapsedMs'] for s in samples if s['arm'] == arm and not s['warmup']] for arm in 'AB'}
    medians = {arm: statistics.median(values) for arm, values in times.items()}
    return dict(medianMs=medians, gainPercent=100 * (medians['A'] - medians['B']) / medians['A'],
                samplesPerArm=3, startupProved=False, authorityEvidence=False)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--run-info', type=Path, required=True)
    parser.add_argument('--source-archive', type=Path, required=True)
    args = parser.parse_args()
    info = json.loads(args.run_info.read_text())
    raw = args.source_archive.read_bytes()
    need(hashlib.sha256(raw).hexdigest() == info['sourceArchiveSha256'], 'Archive changed')
    with zipfile.ZipFile(args.source_archive) as archive:
        manifest_raw = archive.read('winbridge/winbridge-source-manifest.json')
    manifest = json.loads(manifest_raw)
    need(manifest['dirty'] is False, 'Dirty producer')
    pin = dict(sourceCommit=manifest['sourceCommit'], sourceManifestSha256=hashlib.sha256(manifest_raw).hexdigest(),
               sourceArchiveSha256=hashlib.sha256(raw).hexdigest())
    spec = importlib.util.spec_from_file_location('timings', Path(__file__).with_name('summarize-update-timings.py'))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    files = module.verified_files(Path(info['reportDirectory']))
    need(set(files) == {'report.json', 'source-guards.log', 'updater-build.log'}, 'Unexpected report files')
    result = validate(json.loads(files['report.json'].decode('utf-8-sig')), files, info, pin)
    print(json.dumps(dict(passed=True, filesVerifiedTwice=len(files), reportSha256=hashlib.sha256(files['report.json']).hexdigest(), **result), indent=2))


if __name__ == '__main__':
    main()
