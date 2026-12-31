"""Bounded windows of committed Rust source. Never search the working tree."""
from hashlib import sha256
import os
import re
import subprocess

from . import ROOT
from .common import DiagnosticError, encode, require


def git(*args, allow_empty=False):
    env = {k: v for k, v in os.environ.items() if not k.startswith('GIT_')}
    env['LC_ALL'] = 'C'
    try:
        result = subprocess.run(['git', '--no-replace-objects', *args], cwd=ROOT,
                                env=env, capture_output=True, timeout=20)
    except subprocess.TimeoutExpired:
        raise DiagnosticError('source-timeout') from None
    if allow_empty and result.returncode == 1 and not result.stdout and not result.stderr:
        return b''
    require(result.returncode == 0, 'source-git-failed')
    return result.stdout


def scope(rev, path):
    if path is None:
        return [f':(top,glob){root}/**/*.rs' for root in ('apps', 'crates', 'modules')]
    require(re.fullmatch(r'(apps|crates|modules)(/[a-zA-Z0-9_][a-zA-Z0-9_.-]*)*', path)
            and len(path) <= 300, 'invalid-source-path')
    kind = git('cat-file', '-t', rev + ':' + path).strip()
    if kind == b'tree':
        return [f':(top,glob){path}/**/*.rs']
    require(kind == b'blob' and path.endswith('.rs'), 'invalid-source-path')
    return [':(top,literal)' + path]


def read(args):
    require(re.fullmatch(r'HEAD|[0-9a-f]{8,40}', args.rev), 'invalid-source-revision')
    require(1 <= len(args.names) <= 8 and all(
        re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]{0,159}', name) for name in args.names),
        'invalid-source-name')
    require(0 <= args.around <= 20, 'invalid-source-context')
    rev = git('rev-parse', '--verify', args.rev + '^{commit}').decode().strip()
    paths = scope(rev, args.path)
    around = 0 if args.map else args.around
    # Keep cursors from the original Git order and file map compatible.
    order = 'focus' if args.focus else args.map
    key = sha256(encode([rev, paths, args.names, order, around]).encode()).hexdigest()[:20]
    offset = 0
    if args.after is not None:
        require(re.fullmatch(key + r'-[1-9][0-9]{0,8}', args.after), 'source-cursor-mismatch')
        offset = int(args.after.split('-')[1])
    patterns = [arg for name in args.names for arg in ('-e', name)]
    data = git('grep', '--no-color', '--no-textconv', '--no-heading', '--no-column', '-I', '-n', '-z', '-w', '-F',
               '-C', str(around), *patterns, rev, '--', *paths, allow_empty=True)
    rows = []
    for raw in data.split(b'\n'):
        if raw and raw != b'--':
            path, number, text = raw.decode().split('\0', 2)
            require(path.startswith(rev + ':'), 'source-format')
            rows.append((path[len(rev) + 1:], int(number), text))
    if args.map:
        return page(rev, key, offset, file_map(rows, args.names), True)
    if args.focus:
        rows = focused(rows, args.names)
    return page(rev, key, offset, rows, False)


def words(names):
    return re.compile(r'\b(?:' + '|'.join(names) + r')\b', re.ASCII)


def focused(rows, names):
    # Rank whole merged windows, preserving Git order on ties and within a block.
    word = words(names)
    blocks = []
    for row in rows:
        path, number, _ = row
        if not blocks or blocks[-1][-1][:2] != (path, number - 1):
            blocks.append([])
        blocks[-1].append(row)

    def distinct(block):
        return len({name for _, _, text in block for name in word.findall(text)})

    blocks.sort(key=distinct, reverse=True)
    return [row for block in blocks for row in block]


def file_map(rows, names):
    word = words(names)
    files = {}
    for path, number, text in rows:
        hits = files.setdefault(path, {})
        for name in word.findall(text):
            hits.setdefault(name, number)
    return sorted(files.items(), key=lambda item: (-len(item[1]), item[0]))


def page(rev, key, offset, rows, overview):
    require(offset == 0 or offset < len(rows), 'source-cursor-mismatch')
    entries = []
    result = dict(commit=rev, live=False, offset=offset, next=None)
    if overview:
        result.update(selectedFiles=len(rows), files=entries)
    else:
        result.update(selectedLines=len(rows), blocks=entries)
    # Account for commas, JSON escaping, the cursor replacing null and final LF.
    size = len(encode(result)) + 1
    for i in range(offset, len(rows)):
        if overview:
            path, first = rows[i]
            entry = dict(path=path, first=first)
        else:
            path, number, text = rows[i]
            entry = dict(path=path, start=number, lines=[text])
            if entries:
                last = entries[-1]
                if last['path'] == path and last['start'] + len(last['lines']) == number:
                    entry = None
        extra = len(encode(entry if entry else text)) + bool(entries)
        cursor = f'{key}-{i + 1}' if i + 1 < len(rows) else None
        if size + extra + len(encode(cursor)) - len('null') > 8192:
            require(entries, 'source-line-too-large')
            break
        if entry:
            entries.append(entry)
        else:
            entries[-1]['lines'].append(text)
        size += extra
        result['next'] = cursor
    return result
