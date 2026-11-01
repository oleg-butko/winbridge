#!/usr/bin/env python3
"""Readonly paired frozen-profile audit. Never build, submit, or adopt custody."""
import argparse
import importlib.util
import json
import math
from pathlib import Path, PureWindowsPath
import re
import statistics

ROOT = Path(__file__).resolve().parents[1]

def load(name, file):
    s = importlib.util.spec_from_file_location(name, ROOT/'scripts'/file)
    m = importlib.util.module_from_spec(s); s.loader.exec_module(m); return m

r = load('profile_hash_component', 'verify-runtime-revalidation-native.py')
p = load('profile_hash_pilot', 'verify-update-profile.py')
ready = load('profile_hash_ready', 'summarize-update-timings.py')
need, sha, decode = r.need, r.sha, r.decode
ORDER = [('warmup', 0, 'A'), ('warmup', 1, 'B')] + [('sample', i, v) for i, v in enumerate('ABBABAAB')]
ARGS = [r.TEST, '--exact', '--ignored', '--test-threads=1', '--nocapture', '--color=never']

def decode_pilot(raw):
    """The independently verified pilot has finite fractional libtestMs. Keep
    strict integer decoding for native hash proofs/counters and our own report.
    """
    def pairs(items):
        value = {}
        for key, item in items:
            need(key not in value, 'Duplicate pilot JSON field'); value[key] = item
        return value
    def fraction(token):
        value = float(token); need(math.isfinite(value), 'Non-finite pilot timing'); return value
    def invalid(_): raise ValueError('Non-finite pilot evidence')
    return json.loads(raw.decode('utf-8-sig'), object_pairs_hook=pairs, parse_float=fraction, parse_constant=invalid)

def validate(files, source, reference, target, pilot_raw, pilot_directory):
    report = decode(files['report.json']); pilot = decode_pilot(pilot_raw)
    need(report['schemaVersion'] == 1 and type(report['schemaVersion']) is int and report['kind'] == 'update_profile_runtime_hashes' and report['platform'] == 'windows' and report['passed'] is True and report['error'] is None, 'Hash comparison failed')
    need(files['pilot-report.json'] == pilot_raw and report['pilotReportSha256'] == sha(pilot_raw), 'Pilot bytes changed')
    need(report['sourceCommit'] == source['sourceCommit'] == pilot['sourceCommit'] and report['sourceManifestSha256'] == source['manifestSha256'] == pilot['sourceManifestSha256'], 'Different producer source')
    need(decode(files['reference.json']) == reference and report['referenceSha256'] == sha(files['reference.json']), 'Different archive reference')
    for field in ('runtimeApplied', 'installedRuntimeApplied', 'windowsOpened', 'networkStarted'):
        need(report[field] is False, 'Hash comparison cannot claim effects')
    need(len(report['binaryPins']) == 2, 'Two frozen binary pins required')
    binaries = {b['variant']: b for b in pilot['binaries']}
    for pin, variant in zip(report['binaryPins'], 'AB'):
        binary = binaries[variant]
        expected = str(PureWindowsPath(pilot_directory)/binary['file'])
        need(pin['variant'] == variant and r.normalized(pin['path']) == r.normalized(expected) and type(pin['bytes']) is int and pin['bytes'] == binary['bytes'] and pin['beforeSha256'] == pin['afterSha256'] == binary['sha256'], 'Frozen executable changed')
    need(len(report['commands']) == len(ORDER), 'Incomplete paired invocation set')
    expected_files = {'report.json', 'pilot-report.json', 'reference.json', 'archive-plan.json', 'runtime-manifest.json'}
    values = {'A': [], 'B': []}; samples = []
    for command, (stage, index, variant) in zip(report['commands'], ORDER):
        name = f'{stage}-{index}-{variant}'
        log_name, proof_name = name+'.log', name+'.json'; expected_files.update((log_name, proof_name))
        need(command['name'] == name and command['variant'] == variant and command['arguments'] == ARGS and type(command['exitCode']) is int and command['exitCode'] == 0 and command['log'] == log_name and command['proof'] == proof_name and type(command['elapsedMs']) is int and command['elapsedMs'] > 0, 'Wrong frozen invocation')
        need(r.normalized(command['executable']) == r.normalized(str(PureWindowsPath(pilot_directory)/binaries[variant]['file'])), 'Invocation used another image')
        log = re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]', '', files[log_name].decode('utf-8-sig'))
        need(len(re.findall(r'^test '+re.escape(r.TEST)+r' \.\.\.', log, re.M)) == 1 and len(re.findall(r'^running 1 test\s*$', log, re.M)) == 1 and len(re.findall(r'^test result:', log, re.M)) == 1 and 'test result: ok. 1 passed; 0 failed; 0 ignored;' in log, 'Frozen test skipped or repeated')
        component = dict(files, **{'runtime-revalidation-proof.json': files[proof_name]})
        r.validate_proof(component, source, reference, target)
        proof = decode(files[proof_name])
        identity = next(b['sourceIdentity'] for b in pilot['builds'] if b['variant'] == variant and b['phase'] == 'setup')
        need(proof['benchmarkBuild']['buildId'] == identity['WINBRIDGE_BUILD_ID'], 'Frozen build ID changed')
        parallel_ns = statistics.median(s['elapsedNs'] for s in proof['samples'] if s['mode'] == 'parallel')
        if stage == 'sample':
            values[variant].append(parallel_ns); samples.append((variant, parallel_ns))
    need(set(files) == expected_files, 'Missing or unexpected comparison files')
    medians = {v: statistics.median(times) for v, times in values.items()}
    spread = {v: (max(times)-min(times))/medians[v] for v, times in values.items()}
    pairs = [dict(samples[i:i+2]) for i in range(0, len(samples), 2)]
    gain = 1-medians['B']/medians['A']; faster = sum(pair['B'] < pair['A'] for pair in pairs)
    promising = gain >= .20 and faster >= 3 and max(spread.values()) <= .20
    decision = 'inconclusive_noise' if max(spread.values()) > .20 else 'promising_component_only' if promising else 'no_stable_gain'
    return dict(passed=True, decision=decision, parallelMedianMs={v: n/1e6 for v, n in medians.items()}, medianGain=gain, relativeSpread=spread, fasterPairs=faster, invocations=10, hashesPerNativeSample=6, liveAdmissionProved=False, bootstrapCreationProved=False)

def verify(meta_path):
    meta = decode(meta_path.read_bytes()); pilot_meta = decode(Path(meta['pilotRunInfo']).read_bytes())
    spec = ROOT/'scripts/experiments/update-profile-v3.json'
    p.verify(Path(pilot_meta['reportDirectory']), spec)
    pilot_files = ready.verified_files(Path(pilot_meta['reportDirectory']))
    source = load('profile_hash_source', 'validate-update-health-actor-native.py').archive_pin(Path(pilot_meta['archive']))
    need(source == meta['source'] == pilot_meta['source'], 'Source pin changed')
    need(re.fullmatch(r'\d{8}-\d{6}-[0-9a-f]{8}', meta['run']) and Path(meta['reportDirectory']) == Path('/mnt/hgfs/shared/WinBridge/run-speed')/meta['run'], 'Wrong report namespace')
    reference = meta['reference']; old_raw = (Path('/mnt/hgfs/shared/WinBridge/workflow-validation')/reference['archivedRun']/'report.json').read_bytes()
    old = decode(old_raw); need(sha(old_raw) == reference['sourceReportSha256'] and old['runtimeArchive']['directory'] == reference['archiveDirectory'] and old['runtimeArchive']['planSha256'] == reference['archivePlanSha256'], 'Original runtime archive changed')
    local = Path(meta['taskDirectory']); accepted = decode((local/'accepted.json').read_bytes()); terminal = decode((local/'terminal.json').read_bytes()); request = decode((local/'request.json').read_bytes())
    before = meta['infoBefore']; after = decode((local/'info-after.json').read_bytes())
    need(terminal['taskId'] == accepted['taskId'] == meta['taskId'] and terminal['submission'] == accepted['submission'] == request['request']['request'] and terminal['status'] == 'succeeded' and type(terminal['exitCode']) is int and terminal['exitCode'] == 0, 'Wrong terminal task')
    command = terminal['submission']['command']
    need(request['requestContractVersion'] == 2 and request['context'] == before['fencedRequests']['context'] == after['fencedRequests']['context'] and request['request']['method'] == 'submit' and terminal['submission']['projectId'] == 'snapshot-fixture' and terminal['submission']['idempotencyKey'] == local.name and command['executable'] == 'pwsh.exe' and command['arguments'][:3] == ['-NoProfile','-NonInteractive','-Command'] and len(command['arguments']) == 4 and sha(command['arguments'][3].encode()) == meta['scriptSha256'], 'Different fenced command')
    need(before['build'] == after['build'] and before['generation'] == after['generation'] and before['activeTaskCount'] == after['activeTaskCount'] == 0 and all(not i.get(k) for i in (before, after) for k in ('maintenanceError','journalRecoveryRequired')), 'Installed worker changed/unhealthy')
    files = ready.verified_files(Path(meta['reportDirectory']))
    result = validate(files, source, reference, old['target'], pilot_files['report.json'], pilot_meta['windowsWorkDirectory'])
    need(ready.verified_files(Path(meta['reportDirectory'])) == files and ready.verified_files(Path(pilot_meta['reportDirectory'])) == pilot_files, 'Comparison/pilot changed on reread')
    return dict(result, run=meta['run'], taskId=meta['taskId'], filesVerifiedTwice=len(files), reportSha256=sha(files['report.json']), installedUnchanged=True)

if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__); parser.add_argument('--run-info', required=True, type=Path)
    print(json.dumps(verify(parser.parse_args().run_info), indent=2))
