"""Verify the opt-in Cargo compilation to prebuilt libtest execution link."""
from collections import Counter
import json
from pathlib import PureWindowsPath
import re

PAIRED = {'updater-unit-tests': ('winbridge_update', []),
          'worker-update-control': ('winbridge_worker', ['update_control::tests'])}


def verify(command, compile_command, spec, files):
    name = spec['name']; target, filters = PAIRED[name]
    if (command.get('kind') != 'prebuilt-libtest'
            or command.get('compileCommand') != name+'-compile'
            or command.get('arguments') != filters+['--test-threads=1']
            or type(command.get('exitCode')) is not int or command['exitCode'] != 0
            or not isinstance(command.get('executable'), str)
            or not PureWindowsPath(command['executable']).is_absolute()
            or not re.fullmatch('[a-f0-9]{64}', command.get('imageSha256', ''))
            or compile_command.get('executable') != 'cargo.exe'
            or compile_command.get('arguments') != spec['arguments']+['--no-run','--message-format=json']
            or type(compile_command.get('exitCode')) is not int or compile_command['exitCode'] != 0):
        raise ValueError('Prebuilt invocation or compilation selection differs: '+name)
    required = dict(stdout=name+'.jsonl', stderr=name+'.log', testList=name+'.list.log')
    if any(command.get(k) != value for k, value in required.items()):
        raise ValueError('Prebuilt output file scope differs')
    if (compile_command.get('stdout') != name+'-compile.jsonl' or not isinstance(files, dict)
            or any(f not in files for f in (*required.values(), name+'-compile.jsonl'))):
        raise ValueError('Verified prebuilt logs missing')
    rows = [json.loads(line) for line in files[name+'-compile.jsonl'].decode('utf-8-sig').splitlines() if line.startswith('{')]
    artifacts = [row for row in rows if row.get('reason') == 'compiler-artifact'
                 and row.get('target', {}).get('name') == target
                 and 'lib' in row.get('target', {}).get('kind', [])
                 and row.get('profile', {}).get('test') is True and row.get('executable')]
    finishes = [row for row in rows if row.get('reason') == 'build-finished']
    if (len(artifacts) != 1 or artifacts[0]['executable'] != command['executable']
            or len(finishes) != 1 or finishes[0].get('success') is not True):
        raise ValueError('Compiled libtest artifact is missing/ambiguous/different')
    listed = re.findall(r'^(\S+): test$', files[required['testList']].decode('utf-8-sig').replace('\r\n','\n'), re.M)
    selected = command.get('selectedTests')
    if not listed or len(set(listed)) != len(listed) or selected != listed:
        raise ValueError('Prebuilt enumeration changed/empty/duplicate')
    output = files[required['stdout']].decode('utf-8-sig').replace('\r\n','\n')
    outcomes = re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)(?:,.*)?$', output, re.M)
    summaries = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored; 0 measured; \d+ filtered out;', output)
    samples = command.get('testArrival', {}).get('results', [])
    previous = command.get('testArrival', {}).get('startedMs')
    elapsed = command.get('elapsedMs')
    if (len(summaries) != 1 or re.findall(r'^running (\d+) tests?$', output,re.M) != [str(len(listed))]
            or len(outcomes) != len(listed) or len({n for n,_ in outcomes}) != len(outcomes)
            or {n for n,_ in outcomes} != set(listed)
            or [(s.get('name'),s.get('outcome')) for s in samples] != outcomes
            or type(elapsed) is not int or type(previous) is not int or not 0 <= previous <= elapsed):
        raise ValueError('Prebuilt result coverage/arrival differs')
    counts = Counter(status for _,status in outcomes)
    if counts['FAILED'] or counts['ok'] <= 0 or (counts['ok'],counts['ignored']) != tuple(map(int,summaries[0])):
        raise ValueError('Prebuilt summary/statuses differ')
    for sample in samples:
        at = sample.get('atMs')
        if type(at) is not int or not previous <= at <= elapsed:
            raise ValueError('Prebuilt arrival clock differs')
        previous = at
