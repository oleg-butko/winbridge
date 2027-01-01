"""Bounded windows of committed Rust source. Never search the working tree."""
from dataclasses import dataclass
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


def validate_path(path):
    require(re.fullmatch(r'(apps|crates|modules)(/[a-zA-Z0-9_][a-zA-Z0-9_.-]*)*', path)
            and len(path) <= 300, 'invalid-source-path')


def scope(rev, path):
    if path is None:
        return [f':(top,glob){root}/**/*.rs' for root in ('apps', 'crates', 'modules')]
    validate_path(path)
    kind = git('cat-file', '-t', rev + ':' + path).strip()
    if kind == b'tree':
        return [f':(top,glob){path}/**/*.rs']
    require(kind == b'blob' and path.endswith('.rs'), 'invalid-source-path')
    return [':(top,literal)' + path]


def cursor(query, after):
    key = sha256(encode(query).encode()).hexdigest()[:20]
    if after is None:
        return key, 0
    require(re.fullmatch(key + r'-[1-9][0-9]{0,8}', after), 'source-cursor-mismatch')
    return key, int(after.split('-')[1])


def line_page(rev, specs, after):
    require(1 <= len(specs) <= 8, 'invalid-source-range')
    key, offset = cursor([rev, 'lines', specs], after)
    files = {}
    selected = {}
    for spec in specs:
        match = re.fullmatch(r'([^:]+):([1-9][0-9]{0,8})(?:-([1-9][0-9]{0,8}))?', spec)
        require(match, 'invalid-source-range')
        path, first, last = match.groups()
        start, end = int(first), int(last or first)
        require(start <= end, 'invalid-source-range')
        if path not in files:
            validate_path(path)
            require(path.endswith('.rs'), 'invalid-source-path')
            data = git('cat-file', 'blob', rev + ':' + path)
            require(b'\0' not in data, 'invalid-source-text')
            # Git grep counts LF only. Keep CR and do not invent a line after a final LF.
            files[path] = data.decode().removesuffix('\n').split('\n') if data else []
        lines = files[path]
        require(end <= len(lines), 'source-range-outside-file')
        for number in range(start, end + 1):
            selected[path, number] = lines[number - 1]
    rows = [(path, number, text) for (path, number), text in selected.items()]
    return page(rev, key, offset, rows, False)


def read(args):
    require(re.fullmatch(r'HEAD|[0-9a-f]{8,40}', args.rev), 'invalid-source-revision')
    rev = git('rev-parse', '--verify', args.rev + '^{commit}').decode().strip()
    if args.lines:
        require(not args.names and args.path is None and args.around is None, 'incompatible-source-range')
        return line_page(rev, args.lines, args.after)
    require(1 <= len(args.names) <= 8 and all(
        re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]{0,159}', name) for name in args.names),
        'invalid-source-name')
    require(args.around is None or 0 <= args.around <= 20, 'invalid-source-context')
    paths = scope(rev, args.path)
    around = 0 if args.map else (2 if args.around is None else args.around)
    # Keep cursors from the original Git order and file map compatible.
    order = 'focus' if args.focus else args.map
    names = args.names
    if args.terms:
        order = 'terms'
        names = list(dict.fromkeys(parts(' '.join(names))))
        require(1 <= len(names) <= 24, 'invalid-source-terms')
    key, offset = cursor([rev, paths, args.names, order, around], args.after)
    patterns = [arg for name in names for arg in ('-e', name)]
    data = git('grep', '--no-color', '--no-textconv', '--no-heading', '--no-column', '-I', '-n', '-z',
               '-i' if args.terms else '-w', '-F',
               '-C', str(around), *patterns, rev, '--', *paths, allow_empty=True)
    rows = []
    for raw in data.split(b'\n'):
        if raw and raw != b'--':
            path, number, text = raw.decode().split('\0', 2)
            require(path.startswith(rev + ':'), 'source-format')
            rows.append((path[len(rev) + 1:], int(number), text))
    if args.map:
        return page(rev, key, offset, file_map(rows, args.names), True)
    if args.terms:
        rows = term_windows(rows, names, around)
        return page(rev, key, offset, rows, False, terms=names)
    if args.focus:
        rows = focused(rows, args.names)
    return page(rev, key, offset, rows, False)


# Split HTTPServer, server_id and Server2ID on the same ASCII boundaries.
PART = re.compile(r'[A-Z]+(?=[A-Z][a-z]|[^a-zA-Z]|$)|[A-Z]?[a-z]+')


def parts(text):
    return (part.lower() for part in PART.findall(text) if len(part) >= 3)


@dataclass
class TermWindow:
    first: int
    last: int
    hits: set[str]


def term_windows(rows, names, around):
    # Git finds substrings, including false positives like "restore" for "store".
    # Rebuild windows around whole components only. All requested neighbours
    # of a real hit are already present, so index slices cannot cross a gap.
    wanted = set(names)
    windows = []
    for i, (path, number, text) in enumerate(rows):
        hits = wanted.intersection(parts(text))
        if not hits:
            continue
        if windows:
            previous = windows[-1]
            last_path, last_number, _ = rows[previous.last]
            if path == last_path and number - last_number <= 2 * around + 1:
                previous.last = i
                previous.hits.update(hits)
                continue
        windows.append(TermWindow(i, i, hits))
    windows.sort(key=lambda window: len(window.hits), reverse=True)
    ranked = []
    for window in windows:
        path = rows[window.first][0]
        context = rows[max(0, window.first - around):window.last + around + 1]
        ranked.extend(row for row in context if row[0] == path)
    return ranked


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


def page(rev, key, offset, rows, overview, *, terms=None):
    require(offset == 0 or offset < len(rows), 'source-cursor-mismatch')
    entries = []
    result = dict(commit=rev, live=False, offset=offset, next=None)
    if terms is not None:
        result['terms'] = terms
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
