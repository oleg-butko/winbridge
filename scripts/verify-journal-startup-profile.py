#!/usr/bin/env python3
"""Audit historical readonly timings; never grant ownership from a copied store."""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import statistics
import zipfile

OPERATIONS = ('installation_info', 'finalization_blocking', 'info', 'confirmed_finalization',
              'supervisor_row', 'supervisor_snapshot', 'read_snapshot')
TEST = 'journal::native_startup_profile::historical_journal_reads_keep_validation_without_owner_or_effects'


def need(value, message):
    if not value:
        raise ValueError(message)


def validate_reference(report, files, meta, pin):
    """Bind copied cold bytes to the retained archive and compiled source pins."""
    for field in ('archiveDirectory', 'archivePlanSha256', 'updateId', 'launchId'):
        need(report[field] == meta[field], 'Reference changed: ' + field)
    for field in ('sourceCommit', 'sourceManifestSha256', 'sourceArchiveSha256'):
        need(report[field] == pin[field], 'Producer changed')
    plan = json.loads(files['archive-plan.json'].decode('utf-8-sig'))
    need(hashlib.sha256(files['archive-plan.json']).hexdigest() == meta['archivePlanSha256']
         and plan['archiveDirectory'] == meta['archiveDirectory']
         and plan['kind'] == 'winbridge_test_runtime_archive', 'Archive binding differs')
    entries = {e['name']: e['snapshot'] for e in plan['entries']}
    roots = {e['path'] for e in entries['update'] if e['directory'] and re.fullmatch('[0-9a-f-]{36}', e['path'])}
    need(roots == {meta['updateId'], report['previousUpdateId']} and len(roots) == 2, 'Historical roots differ')
    copied = report['copiedFiles']
    selected = {e['path']: e for e in entries['update-state']
                if e['path'] in ('updates.sqlite', 'updates.sqlite-wal', 'updates.sqlite-shm')}
    need(len(copied) == len(selected) and {e['path'] for e in copied} == set(selected), 'Cold file set differs')
    for entry in copied:
        expected = selected[entry['path']]
        need(entry['bytes'] == expected['bytes'] and entry['sha256'] == expected['sha256']
             and entry['originalIdentity'] == expected['identity'], 'Cold input changed')
    return selected


def validate(report, proof, files, meta, pin):
    need(report['schemaVersion'] == 1 and report['kind'] == 'journal_startup_profile'
         and report['passed'] is True and report['error'] is None, 'Profile incomplete')
    for field in ('writerOpened', 'ownerCreated', 'runtimeApplied', 'installedRuntimeApplied', 'networkStarted', 'windowsOpened'):
        need(report[field] is False, 'Unexpected effect')
    selected = validate_reference(report, files, meta, pin)
    need(proof['schemaVersion'] == 1 and proof['kind'] == 'historical_journal_read_profile'
         and proof['passed'] is True, 'Native proof incomplete')
    for field in ('writerOpened', 'ownerCreated', 'physicalGrantCreated', 'runtimeApplied', 'networkStarted'):
        need(proof[field] is False, 'Native profile created an effect/owner')
    for field in ('updateId', 'launchId', 'previousUpdateId'):
        need(proof[field] == report[field], 'Profile scope differs')
    need(proof['databaseSha256'] == selected['updates.sqlite']['sha256'], 'Wrong database')
    build = proof['build']
    need(build['sourceCommit'] == pin['sourceCommit'] and build['sourceDirty'] is False
         and build['sourceManifestSha256'] == pin['sourceManifestSha256'], 'Wrong compiled source')
    samples = proof['samples']
    need(len(samples) == 21 and [(s['round'], s['operation']) for s in samples]
         == [(i, op) for i in range(3) for op in OPERATIONS], 'Samples missing/repeated/reordered')
    for sample in samples:
        need(type(sample['round']) is int and type(sample['elapsedNs']) is int and sample['elapsedNs'] > 0
             and re.fullmatch('[0-9a-f]{64}', sample['resultSha256']), 'Invalid timing/result hash')
        if proof.get('graphPrefixCounters') is True:
            expected = 0 if sample['operation'] in ('installation_info', 'supervisor_row') else 1
            need(type(sample.get('prefixLoads')) is int and sample['prefixLoads'] == expected,
                 'A complete read did not validate exactly one current prefix')
    for op in OPERATIONS:
        need(len({s['resultSha256'] for s in samples if s['operation'] == op}) == 1, 'Readonly result changed')
    info, supervisor, update = proof['snapshot']
    need(info['schemaVersion'] == 25 and info['activeUpdateId'] == meta['updateId']
         and supervisor['spec']['launchId'] == meta['launchId']
         and supervisor['spec']['updateId'] == meta['updateId'] and supervisor['phase'] == 'spawned'
         and update['updateId'] == meta['updateId'] and update['phase'] == 'requested', 'Historical snapshot differs')
    command, = report['commands']
    need(command['executable'] == 'cargo' and command['exitCode'] == 0
         and command['log'] == 'journal-startup.log'
         and command['arguments'] == ['test', '-p', 'winbridge-update', '--features', 'bundled-sqlite', '--lib', '--locked', '--offline', '--', '--exact', TEST, '--ignored', '--test-threads=1', '--nocapture'], 'Wrong native selection')
    log = re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]', '', files['journal-startup.log'].decode('utf-8-sig'))
    need(len(re.findall(r'^test ' + re.escape(TEST) + r' \.\.\.', log, re.M)) == 1
         and len(re.findall(r'^running 1 test\s*$', log, re.M)) == 1
         and len(re.findall(r'^test result:', log, re.M)) == 1
         and 'test result: ok. 1 passed; 0 failed; 0 ignored;' in log, 'Native test missing/failed/repeated')
    return dict(medianMs={op: statistics.median(s['elapsedNs'] / 1e6 for s in samples if s['operation'] == op)
                          for op in OPERATIONS}, historicalOnly=True, startupProved=False, ownerCreated=False)


def bundle(run_info, source_archive):
    meta = json.loads(run_info.read_text())
    raw = source_archive.read_bytes()
    need(hashlib.sha256(raw).hexdigest() == meta['sourceArchiveSha256'], 'Source ZIP changed')
    with zipfile.ZipFile(source_archive) as archive:
        manifest_raw = archive.read('winbridge/winbridge-source-manifest.json')
    manifest = json.loads(manifest_raw)
    need(manifest['dirty'] is False, 'Dirty input')
    pin = dict(sourceCommit=manifest['sourceCommit'], sourceManifestSha256=hashlib.sha256(manifest_raw).hexdigest(), sourceArchiveSha256=meta['sourceArchiveSha256'])
    spec = importlib.util.spec_from_file_location('ready', Path(__file__).with_name('summarize-update-timings.py'))
    module = importlib.util.module_from_spec(spec); spec.loader.exec_module(module)
    files = module.verified_files(Path(meta['reportDirectory']))
    need(set(files) == {'report.json', 'archive-plan.json', 'journal-startup-proof.json', 'journal-startup.log'}, 'Unexpected report files')
    proof = json.loads(files['journal-startup-proof.json'].decode('utf-8-sig'))
    result = validate(json.loads(files['report.json'].decode('utf-8-sig')), proof, files, meta, pin)
    return meta, proof, dict(passed=True, filesVerifiedTwice=len(files), reportSha256=hashlib.sha256(files['report.json']).hexdigest(), **result)


def compare(old_meta, old, new_meta, new):
    for field in ('archiveDirectory', 'archivePlanSha256', 'updateId', 'launchId'):
        need(old_meta[field] == new_meta[field], 'A/B reference changed')
    need(old['databaseSha256'] == new['databaseSha256'] and old['snapshot'] == new['snapshot'], 'A/B snapshot differs')
    need([(s['round'], s['operation'], s['resultSha256']) for s in old['samples']]
         == [(s['round'], s['operation'], s['resultSha256']) for s in new['samples']], 'A/B readonly results differ')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--run-info', required=True, type=Path)
    parser.add_argument('--source-archive', required=True, type=Path)
    parser.add_argument('--baseline-run-info', type=Path)
    parser.add_argument('--baseline-source-archive', type=Path)
    args = parser.parse_args()
    need(bool(args.baseline_run_info) == bool(args.baseline_source_archive), 'Supply both baseline pins')
    meta, proof, result = bundle(args.run_info, args.source_archive)
    if args.baseline_run_info:
        old_meta, old, baseline = bundle(args.baseline_run_info, args.baseline_source_archive)
        compare(old_meta, old, meta, proof)
        result.update(baselineReportSha256=baseline['reportSha256'], identicalReadResults=True,
                      baselineMedianMs=baseline['medianMs'])
    print(json.dumps(result, indent=2))


if __name__ == '__main__':
    main()
