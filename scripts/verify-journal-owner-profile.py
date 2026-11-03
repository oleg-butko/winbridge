#!/usr/bin/env python3
"""Audit paired ownership timings on disposable backups; no live startup claim."""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import statistics
import zipfile

spec = importlib.util.spec_from_file_location('journal_reference', Path(__file__).with_name('verify-journal-startup-profile.py'))
reference = importlib.util.module_from_spec(spec); spec.loader.exec_module(reference)
need = reference.need
TEST = 'journal::native_owner_profile::existing_owner_comparison_preserves_history_on_disposable_backups'
OPERATIONS = ('open_then_acquire', 'existing_owned')
GUARDS = (
    'existing_owner_claim_keeps_physical_lock_epoch_and_fencing',
    'existing_owner_refuses_missing_blank_old_and_foreign_without_initialization',
    'existing_owner_refuses_wrong_scope_without_claiming',
    'existing_owner_rechecks_scope_and_schema_inside_claim_transaction',
    'existing_owner_checks_finalization_history_before_changing_epoch',
    'existing_owner_ignored_epoch_write_rolls_back_and_releases_lock',
    'existing_owner_refuses_non_wal_without_converting_it',
    'existing_owner_rechecks_wal_inside_claim_transaction')


def validate(report, proof, files, meta, pin):
    for data in (report, proof):
        need(type(data['schemaVersion']) is int and data['schemaVersion'] == 1
             and data['kind'] == 'disposable_journal_owner_profile' and data['passed'] is True,
             'Incomplete owner comparison')
        for key in ('originalWriterOpened', 'originalOwnerCreated', 'runtimeApplied', 'networkStarted'):
            need(data[key] is False, 'Original store/runtime effect')
        need(data['disposableCopiesOnly'] is True, 'Disposable-copy scope missing')
    need(report['error'] is None and report['installedRuntimeApplied'] is False
         and report['windowsOpened'] is False and report['writerOpened'] is True
         and report['ownerCreated'] is True and proof['supervisorAdvanced'] is False,
         'Wrong experiment scope')
    selected = reference.validate_reference(report, files, meta, pin)
    for key in ('updateId', 'launchId', 'previousUpdateId'):
        need(proof[key] == report[key], 'Profile scope changed')
    need(proof['databaseSha256'] == selected['updates.sqlite']['sha256'], 'Wrong cold database')
    build = proof['build']
    need(build['sourceDirty'] is False and build['sourceCommit'] == pin['sourceCommit']
         and build['sourceManifestSha256'] == pin['sourceManifestSha256'], 'Wrong compiled source')
    installation = proof['installation']
    epoch = installation['ownerEpoch']
    need(type(epoch) is int and 0 <= epoch < 2**53 - 1
         and installation['schemaVersion'] == 25
         and re.fullmatch('[0-9a-f]{64}', installation['scopeSha256']), 'Invalid installation')
    expected = [(i, op) for i in range(3) for op in (OPERATIONS if i % 2 == 0 else OPERATIONS[::-1])]
    samples = proof['samples']
    need(len(samples) == 6 and [(s['round'], s['operation']) for s in samples] == expected,
         'Paired samples missing/repeated/reordered')
    for sample in samples:
        need(type(sample['round']) is int and type(sample['elapsedNs']) is int and sample['elapsedNs'] > 0
             and type(sample['prefixLoads']) is int
             and sample['prefixLoads'] == (1 if sample['operation'] == 'existing_owned' else 2)
             and type(sample['ownerEpoch']) is int and sample['ownerEpoch'] == epoch + 1
             and sample['historyUnchanged'] is True and sample['nativeLockReleased'] is True,
             'Invalid timing, validation count, fencing or cleanup')
    guard, command = report['commands']
    selector = 'journal::existing_owner::tests::'
    need(guard['executable'] == 'cargo' and type(guard['exitCode']) is int and guard['exitCode'] == 0
         and guard['log'] == 'journal-owner-guards.log'
         and guard['arguments'] == ['test', '-p', 'winbridge-update', '--features', 'bundled-sqlite', '--lib', selector, '--locked', '--offline', '--', '--test-threads=1', '--nocapture'],
         'Wrong ownership guard selection')
    log = re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]', '', files[guard['log']].decode('utf-8-sig'))
    names = re.findall(r'^test ([A-Za-z0-9_:]+) \.\.\.', log, re.M)
    need(sorted(names) == sorted(selector + name for name in GUARDS)
         and len(re.findall(r'^running 8 tests\s*$', log, re.M)) == 1
         and len(re.findall(r'^test result:', log, re.M)) == 1
         and 'test result: ok. 8 passed; 0 failed; 0 ignored;' in log, 'Native ownership guards missing/failed/repeated')
    need(command['executable'] == 'cargo' and type(command['exitCode']) is int and command['exitCode'] == 0
         and command['log'] == 'journal-startup.log'
         and command['arguments'] == ['test', '-p', 'winbridge-update', '--features', 'bundled-sqlite', '--lib', '--locked', '--offline', '--', '--exact', TEST, '--ignored', '--test-threads=1', '--nocapture'],
         'Wrong native selection')
    log = re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]', '', files['journal-startup.log'].decode('utf-8-sig'))
    need(len(re.findall(r'^test ' + re.escape(TEST) + r' \.\.\.', log, re.M)) == 1
         and len(re.findall(r'^running 1 test\s*$', log, re.M)) == 1
         and len(re.findall(r'^test result:', log, re.M)) == 1
         and 'test result: ok. 1 passed; 0 failed; 0 ignored;' in log, 'Native test failed/skipped/repeated')
    medians = {op: statistics.median(s['elapsedNs'] / 1e6 for s in samples if s['operation'] == op)
               for op in OPERATIONS}
    return dict(medianMs=medians, medianReductionPercent=100 * (1 - medians['existing_owned'] / medians['open_then_acquire']),
                startupProved=False, originalOwnerCreated=False, disposableOwnerClaims=6)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--run-info', required=True, type=Path)
    parser.add_argument('--source-archive', required=True, type=Path)
    args = parser.parse_args()
    meta = json.loads(args.run_info.read_text())
    raw = args.source_archive.read_bytes()
    need(hashlib.sha256(raw).hexdigest() == meta['sourceArchiveSha256'], 'Source ZIP changed')
    with zipfile.ZipFile(args.source_archive) as archive:
        manifest_raw = archive.read('winbridge/winbridge-source-manifest.json')
    manifest = json.loads(manifest_raw)
    need(manifest['dirty'] is False, 'Dirty source')
    pin = dict(sourceCommit=manifest['sourceCommit'], sourceManifestSha256=hashlib.sha256(manifest_raw).hexdigest(),
               sourceArchiveSha256=meta['sourceArchiveSha256'])
    spec = importlib.util.spec_from_file_location('ready', Path(__file__).with_name('summarize-update-timings.py'))
    ready = importlib.util.module_from_spec(spec); spec.loader.exec_module(ready)
    files = ready.verified_files(Path(meta['reportDirectory']))
    need(set(files) == {'report.json', 'archive-plan.json', 'journal-owner-proof.json', 'journal-startup.log', 'journal-owner-guards.log'}, 'Unexpected report files')
    result = validate(json.loads(files['report.json'].decode('utf-8-sig')),
                      json.loads(files['journal-owner-proof.json'].decode('utf-8-sig')), files, meta, pin)
    print(json.dumps(dict(passed=True, filesVerifiedTwice=len(files),
                         reportSha256=hashlib.sha256(files['report.json']).hexdigest(), **result), indent=2))


if __name__ == '__main__':
    main()
