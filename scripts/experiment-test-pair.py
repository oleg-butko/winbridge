#!/usr/bin/env python3
"""Opt-in serial/paired prebuilt-libtest experiment. Never builds or installs."""
import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import time


def digest(path):
    with path.open('rb') as f:
        return hashlib.file_digest(f, 'sha256').hexdigest()


def results(text, names, code):
    rows = re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)(?:,.*)?$', text, re.M)
    counts = re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; '
                        r'(\d+) measured; (\d+) filtered out;', text)
    starts = re.findall(r'^running (\d+) tests?$', text, re.M)
    if (code or len(counts) != 1 or len(starts) != 1 or int(starts[0]) != len(names)
            or len(rows) != len(names) or {n for n, _ in rows} != set(names)
            or len({n for n, _ in rows}) != len(rows)):
        raise ValueError('Incomplete/nonzero/duplicate libtest results')
    passed, failed, ignored, measured, _ = map(int, counts[0])
    outcomes = Counter(status for _, status in rows)
    if (passed <= 0 or failed or measured or outcomes.get('FAILED')
            or outcomes['ok'] != passed or outcomes['ignored'] != ignored):
        raise ValueError('Libtest counts differ from individual results')
    return dict(sorted(rows))


def save(path, value):
    with path.open('x', encoding='utf-8') as f:
        json.dump(value, f, indent=2)
        f.flush(); os.fsync(f.fileno())


def experiment(plan, output):
    output.mkdir(exist_ok=False)
    report = dict(schemaVersion=1, kind='prebuilt_test_pair_experiment', passed=False,
                  runtimeApplied=False, buildStarted=False, stages=[], error=None)
    env = {k: v for k, v in os.environ.items() if not k.upper().startswith('WINBRIDGE_')}
    groups = plan['groups']
    order = plan.get('order', ['serial', 'paired'])
    if len(order) != 2 or set(order) != {'serial', 'paired'}:
        raise ValueError('Expected one serial and one paired stage')
    report['executionOrder'] = order
    if len(groups) != 2 or {g['name'] for g in groups} != {'updater-unit-tests', 'worker-update-control'}:
        raise ValueError('Expected exactly the two audited groups')
    try:
        available = shutil.disk_usage(plan['cwd']).free
        report['availableBytesBefore'] = available
        if available < 6 * 1024**3:
            raise ValueError('Less than 6 GiB free; no tests started')
        selected = {}
        for group in groups:
            image = Path(group['executable'])
            if digest(image) != group['sha256']:
                raise ValueError('Prebuilt binary changed')
            args = group['arguments']
            expected = [] if group['name'] == 'updater-unit-tests' else ['update_control::tests']
            if args != expected:
                raise ValueError('Test selection differs from audited groups')
            listing = subprocess.run([str(image), *args, '--list', '--format', 'terse'],
                                     cwd=plan['cwd'], env=env, capture_output=True, check=True)
            (output/(group['name']+'.list.log')).write_bytes(listing.stdout)
            names = re.findall(r'^(\S+): test$', listing.stdout.decode('utf-8').replace('\r\n', '\n'), re.M)
            if not names or len(set(names)) != len(names):
                raise ValueError('Incomplete/duplicate test list')
            if set(names) != set(group['referenceResults']):
                raise ValueError('Selected tests differ from the verified native reference')
            selected[group['name']] = names
        report['plan'] = plan
        report['selected'] = selected
        save(output/'accepted.json', report)

        def run(group, mode):
            name = group['name'];start = time.monotonic()
            command = [group['executable'], *group['arguments'], '--test-threads=1', '--format', 'pretty', '--color', 'never']
            print(mode+' '+name+' starting', flush=True)
            with (output/(mode+'-'+name+'.stdout.log')).open('wb') as out, (output/(mode+'-'+name+'.stderr.log')).open('wb') as err:
                child = subprocess.Popen(command, cwd=plan['cwd'], env=env, stdout=out, stderr=err)
                try:
                    save(output/(mode+'-'+name+'.process.json'), dict(pid=child.pid, command=command))
                finally:
                    code = child.wait()  # Owning worker task/Job supplies the overall bound.
            elapsed = round((time.monotonic()-start)*1000)
            raw = (output/(mode+'-'+name+'.stdout.log')).read_text(encoding='utf-8').replace('\r\n', '\n')
            row = dict(name=name, elapsedMs=elapsed, exitCode=code,
                       results=results(raw, selected[name], code))
            save(output/(mode+'-'+name+'.result.json'), row)
            if row['results'] != group['referenceResults']:
                raise ValueError('Statuses differ from the verified native reference')
            print(mode+' '+name+' finished '+str(elapsed)+'ms', flush=True)
            return row

        for mode in order:
            if shutil.disk_usage(plan['cwd']).free < 6 * 1024**3:
                raise ValueError('Less than 6 GiB free before '+mode)
            start = time.monotonic()
            if mode == 'serial':
                rows = [run(group, mode) for group in groups]
            else:
                # Wait for BOTH processes even when one result fails. No early slot reuse.
                with ThreadPoolExecutor(max_workers=2) as pool:
                    futures = [pool.submit(run, group, mode) for group in groups]
                    rows = [future.result() for future in futures]
            report['stages'].append(dict(mode=mode, elapsedMs=round((time.monotonic()-start)*1000), groups=rows))
            save(output/(mode+'.json'), report['stages'][-1])
        by_mode = {stage['mode']: stage for stage in report['stages']}
        serial, paired = by_mode['serial'], by_mode['paired']
        if {g['name']: g['results'] for g in serial['groups']} != {g['name']: g['results'] for g in paired['groups']}:
            raise ValueError('Serial/paired names or statuses differ')
        for group in groups:
            if digest(Path(group['executable'])) != group['sha256']:
                raise ValueError('Prebuilt binary changed during experiment')
        report['savedMs'] = serial['elapsedMs']-paired['elapsedMs']
        report['savedPercent'] = round(report['savedMs']*100/serial['elapsedMs'], 2)
        report['passed'] = True
    except Exception as error:
        report['error'] = str(error)
        raise
    finally:
        report['availableBytesAfter'] = shutil.disk_usage(plan['cwd']).free
        save(output/'report.json', report)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--plan', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    experiment(json.loads(args.plan.read_text(encoding='utf-8-sig')), args.output)
