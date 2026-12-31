"""Only fixed, typed fields may enter a response. Never print an input exception."""
from dataclasses import dataclass
from datetime import datetime, timezone
from functools import lru_cache
from hashlib import sha256
import importlib.util
import json
import os
from pathlib import Path
import re
import stat

from . import ROOT

MIB = 1024 * 1024
TEST_NAME = re.compile(r'[a-zA-Z0-9_:]{1,320}')


class DiagnosticError(Exception):
    """Public error code only. Do not include values taken from logs."""


def require(ok, code='invalid-record'):
    if not ok:
        raise DiagnosticError(code)


def number(value):
    require(type(value) is int and 0 <= value < 2**64)
    return value


def label(value):
    require(isinstance(value, str) and re.fullmatch(r'[A-Za-z0-9_-]{1,96}', value))
    return value


def identifier(value):
    if value is not None:
        require(isinstance(value, str) and
                re.fullmatch(r'[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}', value))
    return value


def digest(raw):
    return sha256(raw).hexdigest()


def encode(value):
    return json.dumps(value, ensure_ascii=True, allow_nan=False, separators=(',', ':'))


def unique(fields):
    result = {}
    for key, value in fields:
        require(key not in result, 'duplicate-field')
        result[key] = value
    return result


def fill_page(result, field, candidates, *, start, total, key, budget, error):
    """Fill an empty array, reserving the exact JSON cursor and trailing newline."""
    items = result[field]
    size = len(encode(result)) + 1 - len('null')
    for pos, row in enumerate(candidates, start + 1):
        cursor = f'{key}.{pos}' if pos < total else None
        size += len(encode(row)) + int(bool(items))
        if size + len(encode(cursor)) > budget:
            require(items, error)
            break
        items.append(row)
        result['nextCursor'] = cursor
    require(len(encode(result)) + 1 <= budget, error)


def parse(raw):
    return json.loads(raw.decode('utf-8-sig'), object_pairs_hook=unique,
                      parse_constant=lambda _: require(False, 'invalid-number'))


def utc_ms(stamp):
    if stamp is None:
        return None
    at = datetime.fromisoformat(stamp.replace('Z', '+00:00'))
    require(at.utcoffset() is not None, 'timezone-required')
    delta = at - datetime(1970, 1, 1, tzinfo=timezone.utc)
    return (delta.days * 86400 + delta.seconds) * 1000 + delta.microseconds // 1000


def local_path(path):
    """An explicitly selected, unaliased path in the local Debian filesystem."""
    path = Path(path)
    require('..' not in path.parts and path.absolute() == path.resolve(strict=True), 'unsafe-path')
    return path


def read_file(path, limit):
    require(stat.S_ISREG(path.lstat().st_mode), 'unsafe-file')
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    with os.fdopen(fd, 'rb') as stream:
        before = os.fstat(fd)
        require(stat.S_ISREG(before.st_mode), 'unsafe-file')
        require(before.st_size <= limit, 'file-too-large')
        raw = stream.read(limit + 1)
        after = path.lstat()
        require(len(raw) == before.st_size == after.st_size and os.path.samestat(before, after)
                and before.st_mtime_ns == after.st_mtime_ns, 'source-changed')
        return raw


@lru_cache
def script(name):
    # Caller uses constants. Never import code from an evidence directory.
    spec = importlib.util.spec_from_file_location('wb_' + name, ROOT / 'scripts' / (name + '.py'))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


@dataclass
class Snapshot:
    kind: str
    sha: str
    scope: dict
    summary: dict
    events: list
    prefixes: list | None = None
    arrival_phases: set | None = None

    def header(self):
        return dict(source=self.kind, snapshot=self.sha, live=False, **self.scope)
