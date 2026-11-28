#!/usr/bin/env python3
"""Measure serial libtest completion intervals without changing the test set.

These are observed stdout intervals, not CPU time or exact in-test durations.
No compilation, retry, timeout or process termination is performed here.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import time


def selected_names(text):
    names = [line[:-6] for line in text.splitlines() if line.endswith(': test')]
    if not names or len(names) != len(set(names)):
        raise ValueError('Empty or duplicate test selection')
    return set(names)


def completion(text):
    match = re.fullmatch(r'test (\S+) \.\.\. (ok|FAILED|ignored)(?:, .*)?', text.strip())
    return match.groups() if match else None


def validate(expected, rows, exit_code):
    names = [row['name'] for row in rows]
    if len(names) != len(set(names)) or set(names) != expected:
        raise ValueError('Completed test names differ from the selected set')
    if exit_code or any(row['status'] == 'FAILED' for row in rows):
        raise ValueError('Test binary failed; timings do not establish a passing run')
    if not any(row['status'] == 'ok' for row in rows):
        raise ValueError('No tests passed')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary', type=Path)
    parser.add_argument('--output', required=True, type=Path)
    parser.add_argument('--filter', default='')
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    args.output.mkdir(parents=True, exist_ok=False)
    digest = hashlib.sha256(binary.read_bytes()).hexdigest()
    selection = subprocess.run([str(binary), args.filter, '--list', '--format', 'terse'],
                               capture_output=True, check=True)
    (args.output/'selection.log').write_bytes(selection.stdout)
    expected = selected_names(selection.stdout.decode('utf-8', errors='strict'))
    argv = [str(binary), args.filter, '--test-threads=1', '--format', 'pretty', '--color', 'never']
    report = dict(schemaVersion=1, passed=False, executable=str(binary), sha256=digest,
                  arguments=argv[1:], selectedNames=sorted(expected), results=[],
                  measurement='Serial stdout completion intervals; includes reporting/scheduling delay')
    began = previous = time.monotonic()
    process = subprocess.Popen(argv, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    report['processId'] = process.pid
    (args.output/'started.json').write_text(json.dumps(report, indent=2))
    try:
        with (args.output/'output.log').open('xb') as log:
            for raw in process.stdout:
                observed = time.monotonic()
                log.write(raw)
                log.flush()
                line = raw.decode('utf-8', errors='replace').strip()
                if re.fullmatch(r'running \d+ tests?', line):
                    previous = observed
                item = completion(line)
                if item:
                    name, status = item
                    report['results'].append(dict(name=name, status=status,
                        completionIntervalMs=round((observed-previous)*1000, 3)))
                    previous = observed
        report['exitCode'] = process.wait()
        validate(expected, report['results'], report['exitCode'])
        if hashlib.sha256(binary.read_bytes()).hexdigest() != digest:
            raise ValueError('Executable changed during measurement')
        report['passed'] = True
    except BaseException as error:
        report['error'] = str(error)
        raise
    finally:
        process.stdout.close()
        report['elapsedMs'] = round((time.monotonic()-began)*1000, 3)
        (args.output/'report.json').write_text(json.dumps(report, indent=2))
    slowest = sorted(report['results'], key=lambda row: row['completionIntervalMs'], reverse=True)[:15]
    print(json.dumps(dict(passed=True, elapsedMs=report['elapsedMs'], slowest=slowest), indent=2))


if __name__ == '__main__':
    main()
