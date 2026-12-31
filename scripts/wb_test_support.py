"""Shared CLI and saved-source fixtures for test-wb.py."""
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import uuid

import wb
from wb_diag.common import digest, encode


PRIVATE = 'do-not-echo-fixture-payload'


def write(path, data):
    path.write_text(encode(data), encoding='utf-8')


def native_fixture(directory, *, passed=True, count=3):
    directory.mkdir(exist_ok=True)
    commands = []
    for i in range(count):
        name = f'command-{i}'
        commands.append(dict(name=name, startedAt='2026-12-29T00:00:00Z', elapsedMs=i * 1000,
                             arguments=[PRIVATE], exitCode=0 if passed or i else 1,
                             stdout=name + '.jsonl', stderr=name + '.log'))
        write(directory / (name + '.jsonl'), dict(reason='compiler-message',
              message=dict(level='warning', message=PRIVATE)))
        (directory / (name + '.log')).write_text('stderr: ' + PRIVATE)
    write(directory / 'report.json', dict(schemaVersion=1, kind='compiler_cache_native_measurement',
          platform='windows', validationMode='full', passed=passed, runtimeApplied=False,
          endToEndUpdateValidated=False, commands=commands))
    seal(directory)


def seal(directory):
    files = []
    for path in sorted(directory.iterdir()):
        if path.name == 'report.ready.json':
            continue
        data = path.read_bytes()
        files.append(dict(path=path.name, bytes=len(data), sha256=digest(data)))
    write(directory / 'report.ready.json', dict(schemaVersion=1, files=files))


def state_fixture():
    return dict(schemaVersion=1, createdAt=1, phase='waiting', tasks=[],
                updateId=str(uuid.uuid4()), runnerContext=dict(instanceId='test', journalIncarnation='test'))


class CliCase(unittest.TestCase):
    def temp_root(self):
        return Path(self.enterContext(tempfile.TemporaryDirectory()))

    def delta(self, path, before, *args, fail=False):
        with patch('sys.stdin') as stream:
            stream.buffer.read.return_value = encode(before).encode()
            return self.cli('watch', path, '--from-summary', '--delta', '--seconds', 0, *args, fail=fail)

    def cli(self, *args, fail=False):
        out, err = StringIO(), StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            code = wb.main(list(map(str, args)))
        self.assertNotIn(PRIVATE, out.getvalue() + err.getvalue())
        self.assertEqual(code, 2 if fail else 0, err.getvalue())
        self.assertFalse(out.getvalue() if fail else err.getvalue())
        payload = json.loads(err.getvalue() if fail else out.getvalue())
        if fail:
            self.assertEqual(payload['outcome'], 'indeterminate')
        return payload

    def follow(self, source, result, fail=False):
        self.assertLessEqual(len(encode(result)) + 1, 4096)
        follow = result['next']
        self.assertIn(follow['command'], ('events', 'build-review'))
        self.assertEqual(follow['options'][-2:], ['--snapshot', result['snapshot']])
        return self.cli(follow['command'], source, *follow['options'], fail=fail)
