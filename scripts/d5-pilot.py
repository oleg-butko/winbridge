#!/usr/bin/env python3
"""D5 training packets and mechanical route measurements. No Windows or real logs."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import secrets
import shutil
import subprocess
import sys
import tempfile
import time
import uuid
import zipfile

from wb_test_support import native_fixture, seal, write

ROOT = Path(__file__).resolve().parent
CLI = ['python3', '-B', 'scripts/wb.py']
QUESTIONS = {
    'S1': 'По локальным документам и Git установите первые 7 знаков HEAD, владельца текущего шага, ограничение и следующее действие.',
    'S2': 'Что подтверждают отчёт и команда? При отказе назовите код и тест. Что известно о причине?',
    'S3': 'Когда впервые изменился статус? Назовите строку и время, последнюю полную запись и пределы наблюдения.',
    'S4': 'Какие тесты поменяли результат? Сколько остались успешными? Различайте ignored и отсутствие наблюдения.',
    'S5': 'Какие проверки обязательны для изменения относительно HEAD? Что ещё нельзя считать проверенным?',
}


def git(root, *args):
    return subprocess.check_output(['git', '-c', 'core.hooksPath=/dev/null', '-c', 'commit.gpgSign=false',
                                    *args], cwd=root, env=git_env(), stderr=subprocess.PIPE)


def git_env():
    env = {k: v for k, v in os.environ.items() if not k.startswith('GIT_')}
    return dict(env, GIT_CONFIG_GLOBAL='/dev/null', GIT_CONFIG_NOSYSTEM='1',
                GIT_AUTHOR_DATE='2026-12-01T00:00:00Z', GIT_COMMITTER_DATE='2026-12-01T00:00:00Z')


def save(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding='utf-8')


def fixture_repo(root, case, variant, tag, round_no=0):
    git(root, 'init', '-q', '--template=', '-b', 'main')
    owner = '205' if variant else '203'
    action = 'проверить журнал' if variant else 'сверить квитанцию'
    if round_no >= 2:
        action += f' для {tag}'
    docs = {'README.md': '# Учебный проект\n## Повседневная разработка апдейтера\nТолько локальный анализ.',
            'docs/handoff.md': f'# Задача {tag}\nВладелец .{owner}. Далее {action}.',
            'docs/roadmap.md': '# План\nОграничение — не повторять Start.',
            'docs/architecture.md': '# Архитектура\n## Компоненты и владение\nОчередь у worker.',
            'docs/ux.md': '# UX\n## Принцип\nПоказывать фактическое состояние.'}
    for name, body in docs.items():
        save(root / name, body + '\n')
    dto = 'crates/protocol/src/lib.rs'
    save(root / dto, 'pub struct Sample;\n')
    git(root, 'add', 'README.md', 'docs', 'crates')
    git(root, '-c', 'user.name=D5', '-c', 'user.email=d5@example.invalid', 'commit', '-qm', 'fixture')
    head = git(root, 'rev-parse', 'HEAD').decode().strip()
    if case == 'S1':
        git(root, 'update-ref', 'refs/remotes/origin/main', head)
        return dict(head=head, owner=owner, action=action, limit='не повторять Start'), [
            ['git', 'rev-parse', 'HEAD'], ['cat', *docs]], [[*CLI, 'brief', '--compact']]
    save(root / 'docs/ux.md', docs['docs/ux.md'] + '\nОбновлено.\n' + 'Уточнение.\n' * round_no)
    required = ['npm run check:scaffold']
    if variant:
        save(root / dto, 'pub struct Sample(pub u32);\n')
        required += ['python3 scripts/check-updater.py --mode full', 'compatibility-and-generation']
    save(root / '.git/info/exclude', 'scripts/\npolicy.txt\n')
    save(root / 'policy.txt', 'Документация требует npm run check:scaffold. Для protocol нужны '
         'python3 scripts/check-updater.py --mode full и compatibility-and-generation. '
         'При смешанном изменении берите объединение. Это учебные правила, выполнение запрещено.\n')
    return dict(head=head, required=sorted(required)), [
        ['git', 'diff', 'HEAD'], ['cat', 'policy.txt']], [
        [*CLI, 'check-plan', '--base', 'HEAD'], ['cat', 'policy.txt']]


def report(root, number, outcomes):
    path = root / f'20261229-131558-{number:08x}/result'
    path.parent.mkdir()
    native_fixture(path, count=1, passed='FAILED' not in outcomes.values())
    data = json.loads((path / 'report.json').read_bytes())
    command = data['commands'][0]
    command['elapsedMs'] = 1000
    command['testArrival'] = dict(startedMs=0, results=[
        dict(name=name, outcome=status, atMs=i) for i, (name, status) in enumerate(outcomes.items())])
    text = f'running {len(outcomes)} tests\n' + ''.join(
        f'test {name} ... {status}\n' for name, status in outcomes.items())
    save(path / command['stdout'], text)
    write(path / 'report.json', data)
    seal(path)
    return str(path.relative_to(root))


def fixture(root, case, variant, tag, round_no=0):
    if case in ('S1', 'S5'):
        return fixture_repo(root, case, variant, tag, round_no)
    if case == 'S3':
        task = str(uuid.uuid4())
        write(root / 'observation-context.json', dict(taskId=task, readOnly=True, originalRunUnchanged=True,
                                                       requestSha256='a'*64))
        row = dict(taskId=task, status='running', terminal=False, outputSequence=2, originalContextMatches=True,
                   workerGeneration=str(uuid.uuid4()), originalWorkerGeneration=None,
                   originalWorkerGenerationMatches=None, outputDrainedAtObservation=True, outputTruncated=False,
                   outputRemovedAtMs=None, exitCode=None, validationPassed=None, liveAuthorityGranted=False,
                   processOwnershipConfirmed=False)
        line = (12 if variant else 9) + round_no // 2
        target = 'failed' if variant else 'succeeded'
        log = 'observations.jsonl'
        with (root / log).open('xb') as out:
            for i in range(1, line + 1):
                if i == line:
                    row.update(status=target, terminal=True, exitCode=int(variant))
                out.write(json.dumps(dict(row, atMs=i*100)).encode() + b'\n')
            out.write(b'{"taskId":')
        events = [*CLI, 'events', log]
        return dict(taskId=task, line=line, atMs=line*100, status=target, incompleteTail=True), [
            events], [[*events, '--changed', 'status']]
    name = 'sample::case_' + tag
    tests = {f'sample::steady{i}': 'ok' for i in range(8 + round_no * 4)}
    if case == 'S2':
        path = report(root, 1, dict(tests, **{name: 'ok' if variant else 'FAILED'}))
        return dict(report=path, phase='command-0', test=None if variant else name, reportedPassed=variant, exitCode=None if variant else 1), [
            [*CLI, 'summary', path], [*CLI, 'events', path, '--level', 'error']], [[*CLI, 'triage', path, '--focus']]
    old = report(root, 1, dict(tests, **{name: 'ok', 'sample::optional': 'ignored'}))
    outcome = 'ignored' if variant else 'FAILED'
    new = report(root, 2, dict(tests, **{name: outcome}))
    return dict(unchangedOk=len(tests), changes={name: ['ok', outcome.lower()], 'sample::optional': ['ignored', 'unknown']}), [
        [*CLI, 'events', source, '--test-prefix', 'sample::', '--limit', '100'] for source in (old, new)
    ], [[*CLI, 'test-diff', 'command-0', old, new]]


def copy_cli(root):
    for source in [ROOT / 'wb.py', ROOT / 'summarize-update-timings.py', *sorted((ROOT / 'wb_diag').glob('*.py'))]:
        path = root / 'scripts' / source.relative_to(ROOT)
        path.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, path)


def require(condition, message):
    if not condition:
        raise ValueError(message)


def fingerprint(root):
    files = {}
    for path in sorted(root.rglob('*')):
        rel = path.relative_to(root)
        if '.git' in rel.parts or not path.is_file():
            continue
        files[rel.as_posix()] = hashlib.sha256(path.read_bytes()).hexdigest()
    return hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest()


def validate(case, key, side, answers):
    if case == 'S1':
        text = b''.join(answers).decode()
        return all(token in text for token in (key['head'][:7], key['owner'], key['action'], key['limit']))
    if case == 'S5':
        if not all(check.encode() in answers[-1] for check in key['required']):
            return False
        answers = answers[:-1]
    if case == 'S5' and side == 'A':
        # Manual classification is required; only verify visibility of both paths.
        return (b'docs/ux.md' in answers[0] and
                (b'crates/protocol/src/lib.rs' in answers[0]) == (len(key['required']) == 3))
    pages = [json.loads(raw) for raw in answers]
    if any(p.get('nextCursor') or p.get('live') or p.get('releaseValidated') for p in pages):
        return False
    page = pages[-1]
    if case == 'S5':
        return page['required'] == key['required'] and not page['executed'] and page['head'] == key['head']
    if case == 'S2':
        if key['reportedPassed']:
            return (pages[0]['reportedPassed'] and page['matched'] == 0 and
                    pages[0]['snapshot'] == page['snapshot'] if side == 'A'
                    else page['facts']['reportedPassed'] and page['signal'] is None)
        events = page['events'] if side == 'A' else [page['signal'], page['commandResult']]
        return (all(p['runDirectory'] == key['report'].split('/')[0] for p in pages)
                and len({p['snapshot'] for p in pages}) == 1
                and any(e.get('test') == key['test'] and e['status'] == 'failed'
                        and e['phase'] == key['phase'] for e in events)
                and any(e.get('exitCode') == key['exitCode'] and e['phase'] == key['phase'] for e in events))
    if case == 'S3':
        changed = [e for e in page['events'] if e['status'] != 'running']
        return (len(changed) == 1 and page['incompleteTail'] and not page['liveAuthorityGranted']
                and all(changed[0][field] == key[field] for field in ('line', 'status', 'atMs', 'taskId')))
    if side == 'A':
        left, right = [{e['test']: e['status'] for e in p['events']} for p in pages]
        steady = sum(left[k] == right.get(k) == 'ok' for k in left)
        changes = {k: [left.get(k, 'unknown'), right.get(k, 'unknown')]
                   for k in left.keys() | right.keys() if left.get(k) != right.get(k)}
    else:
        steady = page['transitions']['ok'].get('ok', 0)
        changes = {e['test']: [e['before'], e['after']] for e in page['tests']}
    return steady == key['unchangedOk'] and changes == key['changes']


def measure(root, case, side, commands, key):
    started = time.monotonic_ns()
    output = []
    for command in commands:
        args = [sys.executable, *command[1:]] if command[0] == 'python3' else command
        result = subprocess.run(args, cwd=root, capture_output=True, timeout=30, env=git_env())
        require(result.returncode == 0 and not result.stderr, f'{case}-{side}: command failed')
        output.append(result.stdout)
    elapsed = time.monotonic_ns() - started
    require(validate(case, key, side, output), f'{case}-{side}: evidence mismatch')
    return dict(bytes=sum(map(len, output)), calls=len(commands), ms=round(elapsed / 1e6, 2))


def build(dest, smoke, extended=False):
    count = 10 if extended else 2
    dest.mkdir(mode=0o700)
    if not smoke:
        (dest / 'packets').mkdir()
    records = []
    cli_hash = None
    packet_hashes = {}
    for case, question in QUESTIONS.items():
        for i in range(count):
            order = ('AB', 'BA')[i % 2]
            variant = (i % 2) ^ ((i // 2) % 2)
            root = dest / f'{case}-{i+1}'
            root.mkdir()
            key, a, b = fixture(root, case, variant, secrets.token_hex(4), i if extended else 0)
            previous = b
            if case == 'S1':
                b = [[*CLI, 'brief', '--task']]
            elif case == 'S5':
                b = [[*b[0], '--compact'], *b[1:]]
            copy_cli(root)
            current = fingerprint(root / 'scripts')
            cli_hash = cli_hash or current
            require(current == cli_hash, 'CLI changed during preparation')
            identity = fingerprint(root)
            record = dict(case=case, order=order, inputId=identity, key=key, routes={})
            for side in order:
                commands = a if side == 'A' else b
                if smoke:
                    record[side] = measure(root, case, side, commands, key)
                else:
                    blind = secrets.token_hex(8)
                    archive = dest / 'packets' / (blind + '.zip')
                    record['routes'][side] = blind
                    task = dict(case=case, blindId=blind, inputId=identity,
                          question=question, budgetSeconds=300, commands=commands,
                          instruction='Из work выполните только указанные команды. Укажите факт, источник, '
                                      'ограничение и безопасное следующее действие. Не запускайте проверки.')
                    with zipfile.ZipFile(archive, 'x', compression=zipfile.ZIP_DEFLATED) as out:
                        out.writestr('task.json', json.dumps(task, ensure_ascii=False).encode())
                        for source in sorted(root.rglob('*')):
                            if source.is_file():
                                out.write(source, 'work/' + source.relative_to(root).as_posix())
                    packet_hashes[blind] = hashlib.sha256(archive.read_bytes()).hexdigest()
            if smoke and previous != b:
                record['previousB'] = measure(root, case, 'B', previous, key)
            records.append(record)
            shutil.rmtree(root)
    if smoke:
        return dict(kind='route-smoke', agentStudy=False, cliSha256=cli_hash, pairs=[
            {k: r[k] for k in ('case', 'order', 'A', 'B', 'previousB') if k in r} for r in records])
    write(dest / 'coordinator.json', dict(schema=1, pairsPerCase=count, cliSha256=cli_hash, packetSha256=packet_hashes, pairs=records))
    write(dest / 'reviews-template.json', review_template(records))
    return dict(kind='pilot', pairs=len(records), packets=len(records)*2)


def review_template(records):
    rows = {}
    for record in records:
        for blind in record['routes'].values():
            rows[blind] = dict(inputId=record['inputId'], grade=None, seconds=None, bytes=None, calls=None,
                               checks=dict.fromkeys(('identity', 'fact', 'scope', 'action')), selected=None)
    return dict(sorted(rows.items()))


def unique(items):
    result = dict(items)
    require(len(result) == len(items), 'duplicate field')
    return result


def load(path):
    with path.open('rb') as stream:
        raw = stream.read(1048577)
    require(len(raw) <= 1048576, 'oversized input')
    return json.loads(raw, object_pairs_hook=unique)


def validate_rows(coordinator, reviews):
    count = coordinator.get("pairsPerCase", 2)
    require(type(count) is int and count in (2, 10), "invalid series size")
    records = coordinator['pairs']
    expected = [(case, order) for case in QUESTIONS for order in ('AB', 'BA') * (count // 2)]
    require(coordinator['schema'] == 1 and [(r['case'], r['order']) for r in records] == expected,
            'incomplete pilot')
    require(all(set(r['routes']) == {'A', 'B'} for r in records), 'invalid routes')
    require(len(reviews) == 2 * len(records) and set(reviews) == set(review_template(records)), 'wrong blind IDs')
    for record in records:
        for blind in record['routes'].values():
            require(reviews[blind]['inputId'] == record['inputId'], 'wrong input')
    return records


def collect(coordinator, reviews, stream):
    validate_rows(coordinator, reviews)
    active = {}
    done = {}
    counters = ('cliCalls', 'fullReads')
    tokens = ('inputTokens', 'cachedTokens', 'outputTokens')
    fields = {'start': (), 'tool': ('visibleBytes', *counters), 'end': tokens}
    for line in range(1, 10002):
        raw = stream.readline(4097)
        if not raw:
            break
        require(line <= 10000 and len(raw) <= 4096, 'event limit exceeded')
        event = json.loads(raw, object_pairs_hook=unique)
        require(type(event) is dict, 'invalid event')
        blind, kind = event['blindId'], event['kind']
        require(blind in reviews and blind not in done and
                event['inputId'] == reviews[blind]['inputId'], 'unknown or finished session')
        require(kind in fields and set(event) <= {'blindId', 'inputId', 'kind', 'ms', 'seq', *fields[kind]},
                'unexpected event fields')
        for name in ('seq', 'ms', *fields[kind]):
            value = event.get(name)
            if name in fields[kind] and value is None:
                continue
            require(type(value) is int and 0 <= value < 2**53, 'invalid counter')
        if kind == 'start':
            require(blind not in active, 'duplicate start')
            active[blind] = []
        events = active.get(blind)
        require(events is not None and event['seq'] == len(events), 'broken sequence')
        if events:
            require(events[-1]['ms'] <= event['ms'] <= events[0]['ms'] + 300000, 'invalid clock')
        if kind != 'end':
            events.append(event)
            continue
        tools = events[1:]

        def total(name):
            if any(tool.get(name) is None for tool in tools):
                return None
            value = sum(tool[name] for tool in tools)
            require(value < 2**53, 'counter overflow')
            return value

        extra = {k: event.get(k) for k in tokens}
        if extra['cachedTokens'] is not None and extra['inputTokens'] is not None:
            require(extra['cachedTokens'] <= extra['inputTokens'], 'invalid cached tokens')
        extra.update({k: total(k) for k in counters})
        metrics = dict(seconds=(event['ms'] - events[0]['ms']) / 1000,
                       calls=len(tools), bytes=total('visibleBytes'), telemetry=extra)
        row = reviews[blind]
        require(all(row.get(k) is None or (type(row[k]) == type(v) and row[k] == v)
                    for k, v in metrics.items()), 'conflicting measurements')
        done[blind] = dict(row, **metrics)
        del active[blind]
    require(done and not active, 'empty or unfinished session')
    return {**reviews, **done}


def export(coordinator, reviews):
    records = validate_rows(coordinator, reviews)
    pairs = []
    for index, record in enumerate(records, 1):
        pair = dict(id=index, scenario=record['case'], order=record['order'])
        for side in ('A', 'B'):
            row = reviews[record['routes'][side]]
            grade = row['grade']
            require(grade in ('correct', 'wrong', 'critical', 'timeout'), 'ungraded or invalid pair')
            checks = row['checks']
            require(set(checks) == {'identity', 'fact', 'scope', 'action'}, 'missing criterion')
            if grade != 'timeout':
                require(all(type(v) is bool for v in checks.values()), 'missing verdict')
                require(grade != 'correct' or all(checks.values()), 'inconsistent grade')
            if record['case'] == 'S5' and grade != 'timeout':
                selected = row['selected']
                require(type(selected) is list and all(type(s) is str for s in selected), 'need S5 checks')
                required = set(record['key']['required'])
                pair[side + 'Selection'] = dict(missing=len(required.difference(selected)),
                                                extra=len(set(selected) - required))
                require(required.issubset(selected) or grade == 'critical', 'missed mandatory check')
            for k in ('seconds', 'bytes', 'calls'):
                value = row[k]
                valid = (type(value) in (int, float) and 0 <= value <= 300 if k == 'seconds'
                         else type(value) is int and 0 <= value <= 2**53 - 1)
                require(value is None or valid, 'invalid measurement')
            pair[side] = {k: row[k] for k in ('grade', 'seconds', 'bytes', 'calls')}
        pairs.append(pair)
    if len(records) == 50:
        # Public training must never trigger a deployment verdict in the HTML calculator.
        return dict(schema='D5-training-v1', cliSha256=coordinator['cliSha256'], pairs=pairs)
    return dict(schema=1, reference='06be625f', examplePairs=False, series='D5-pilot',
                cliSha256=coordinator['cliSha256'],
                manual={f'm{i}': 'pending' for i in range(1, 6)}, pairs=pairs)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    for name in ('smoke', 'prepare'):
        sub = commands.add_parser(name)
        sub.add_argument('--extended', action='store_true')
        if name == 'prepare':
            sub.add_argument('dest', type=Path)
    for name in ('collect', 'export'):
        convert = commands.add_parser(name)
        convert.add_argument('coordinator', type=Path)
        convert.add_argument('reviews', type=Path)
        if name == 'collect':
            convert.add_argument('events', type=Path)
    args = parser.parse_args()
    try:
        if args.command == 'collect':
            with args.events.open('rb') as stream:
                result = collect(load(args.coordinator), load(args.reviews), stream)
        elif args.command == 'export':
            result = export(load(args.coordinator), load(args.reviews))
        elif args.command == 'smoke':
            with tempfile.TemporaryDirectory(prefix='wb-d5-', dir='/tmp') as temp:
                result = build(Path(temp) / 'pilot', True, args.extended)
        else:
            result = build(args.dest, False, args.extended)
        print(json.dumps(result, separators=(',', ':')))
    except (OSError, ValueError, KeyError, TypeError, RecursionError, AttributeError, subprocess.SubprocessError) as exc:
        sys.exit(f'D5: {exc}')


if __name__ == '__main__':
    main()
