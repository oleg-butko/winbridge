"""Bounded first-parent Rust review hints. Never input to automatic selection."""
from bisect import bisect_right
from contextlib import ExitStack
import os
from pathlib import PurePosixPath
import re
import subprocess

from . import check_plan as planner
from .common import DiagnosticError, require
from .source import validate_path


# Retain byte-independent character positions and line breaks while hiding delimiters.
SPECIAL = re.compile(r'''//[^\n]*|/\*|\b(?:br|cr|r)([#]{0,255})"|"|'(?:[^'\\\n]|\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.))' ''', re.X)
COMMENT = re.compile(r'/\*|\*/')
STRING = re.compile(r'\\.|"', re.S)
FUNCTION = re.compile(r'(?m)^[ \t]*(?:pub(?:\([^()\n]+\))?\s+)?(?:(?:async|const|unsafe)\s+)*fn\s+'
                      r'(?:r#)?([A-Za-z_][A-Za-z_0-9]{0,95})\b')
HUNK = re.compile(rb'^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@', re.M)


def masked(text):
    pieces = []
    end = 0
    while match := SPECIAL.search(text, end):
        pieces.append(text[end:match.start()])
        end = match.end()
        if match[0] == '/*':
            depth = 1
            while depth:
                marker = COMMENT.search(text, end)
                require(marker, 'rust-unclosed-comment')
                depth += 1 if marker[0] == '/*' else -1
                end = marker.end()
        elif match[1] is not None:
            close = '"' + match[1]
            pos = text.find(close, end)
            require(pos >= 0, 'rust-unclosed-string')
            end = pos + len(close)
        elif match[0] == '"':
            for token in STRING.finditer(text, end):
                if token[0] == '"':
                    end = token.end()
                    break
            else:
                raise DiagnosticError('rust-unclosed-string')
        pieces.append(re.sub(r'[^\n]', ' ', text[match.start():end]))
    return ''.join(pieces) + text[end:]


def functions(clean):
    lines = [m.start() for m in re.finditer('\n', clean)]
    stack, pairs = [], {}
    for token in re.finditer('[{}]', clean):
        if token[0] == '{':
            stack.append(token.start())
        else:
            require(stack, 'rust-unbalanced')
            pairs[stack.pop()] = token.start()
    require(not stack, 'rust-unbalanced')
    for match in FUNCTION.finditer(clean):
        # Skip declarations and unclear signatures instead of borrowing the next body.
        body = re.match(r'[^{};]{0,4096}\{', clean[match.end():match.end()+4097])
        if body:
            start = bisect_right(lines, match.start()) + 1
            end = bisect_right(lines, pairs[match.end() + body.end() - 1]) + 1
            yield start, end, match[1]


TEST_ATTR = re.compile(r'#\s*\[\s*(?:tokio::)?test\b')
IGNORE_ATTR = re.compile(r'#\s*\[\s*ignore\b')
CALL = re.compile(r'\b([A-Za-z_][A-Za-z_0-9]{0,95})\s*(?:::\s*<[^;{}()]{1,128}>)?\s*\(')


CHILD = re.compile(r'(?m)^(?:pub(?:\(crate\))?[ \t]+)?mod[ \t]+((?:[a-z][a-z0-9_]{0,62}_)?tests)[ \t]*;')
IMPORT = re.compile(r'(?m)^use\s+super\s*::\s*(\*|\w+|\{[^{};]*\})\s*;')


def child_calls(body, names, imported):
    """Keep explicit super calls and unqualified imports. Reject other receivers."""
    calls = set()
    shadowed = set(re.findall(r'\blet\s+(?:mut\s+)?(\w+)\b', body))
    for match in CALL.finditer(body):
        name = match[1]
        if name not in names:
            continue
        prefix = body[max(0, match.start()-128):match.start()].rstrip()
        if prefix.endswith('::'):
            if re.search(r'\bsuper\s*::$', prefix) and not re.search(r'::\s*super\s*::$', prefix):
                calls.add(name)
        elif name in imported and name not in shadowed and not prefix.endswith('.') and not re.search(r'\bfn$', prefix):
            calls.add(name)
    return sorted(calls)


def test_attributes(rows, start):
    pos = start - 1
    while pos and (not rows[pos-1].strip() or rows[pos-1].lstrip().startswith('#[')):
        pos -= 1
    return pos, '\n'.join(rows[pos:start-1])


def test_hints(clean, hits, spans, limit, *, parent_names=None):
    """Match test declarations and direct call spellings only, without resolving symbols."""
    rows = clean.split('\n')
    changed = {hit['start'] for hit in hits}
    names = {hit['name'] for hit in hits}
    matches = []
    imported = set()
    if parent_names is not None:
        for group in IMPORT.findall(clean):
            for item in group.strip('{}').split(','):
                imported.update(parent_names if item.strip() == '*' else [item.strip()])
        imported.difference_update(match[1] for match in FUNCTION.finditer(clean))
        for other in re.finditer(r'(?m)^[ \t]*use\s+[^;]+;', clean):
            if not IMPORT.fullmatch(other[0]):
                imported.difference_update(re.findall(r'\w+', other[0]))
    for start, end, name in functions(clean):
        pos, attrs = test_attributes(rows, start)
        if not TEST_ATTR.search(attrs):
            continue
        body = '\n'.join(rows[start-1:end]).partition('{')[2]
        calls = (sorted(names.intersection(CALL.findall(body))) if parent_names is None
                 else child_calls(body, parent_names, imported))
        attr_changed = any(rows[i].lstrip().startswith('#[') and
                           any(line <= i + 1 < line + size for line, size in spans)
                           for i in range(pos, start-1))
        if start in changed or attr_changed or calls:
            matches.append(dict(name=name, line=start, changed=start in changed or attr_changed,
                                ignored=bool(IGNORE_ATTR.search(attrs)), calls=calls[:limit],
                                omittedCalls=max(0, len(calls)-limit)))
    return dict(testHints=matches[:limit], omittedTests=max(0, len(matches)-limit))


def module_paths(source, directory, text, clean, declaration):
    # Look only between the preceding item boundary and this declaration.
    end = declaration.start()
    start = max(clean.rfind(';', 0, end), clean.rfind('}', 0, end)) + 1
    attrs = clean[start:end]
    if re.search(r'\bpath\s*=', attrs):
        # Accept a single literal child path, never evaluate cfg_attr or traverse upward.
        overrides = list(re.finditer(r'#\s*\[\s*path\s*=\s*\]', attrs))
        if len(overrides) != 1 or len(re.findall(r'\bpath\s*=', attrs)) != 1:
            return []
        attr = text[start + overrides[0].start():start + overrides[0].end()]
        match = re.fullmatch(r'#\s*\[\s*path\s*=\s*"((?:[a-zA-Z0-9_]+/)*[a-zA-Z0-9_]+\.rs)"\s*\]', attr)
        if not match or len(match[1]) > 200:
            return []
        return [str(source.parent / match[1])]
    stem = directory / declaration[1]
    return [str(stem.with_suffix('.rs')), str(stem / 'mod.rs')]


def related_tests(ref, path, text, clean, hits, limit):
    source = PurePosixPath(path)
    directory = source.parent if source.name in ('lib.rs', 'main.rs', 'mod.rs') else source.with_suffix('')
    names = {hit['name'] for hit in hits}
    modules = list(CHILD.finditer(clean)) if names else []
    found = []
    omitted = scanned = 0
    for declaration in modules[:8]:
        paths = module_paths(source, directory, text, clean, declaration)
        try:
            blobs = [(candidate, blob_at(ref, candidate)) for candidate in paths]
            present = [(candidate, oid) for candidate, oid in blobs if oid]
            if len(present) != 1:
                continue
            candidate, oid = present[0]
            child = planner.git('cat-file', 'blob', oid).decode('utf-8')
            hints = test_hints(masked(child), [], [], limit, parent_names=names)
        except (DiagnosticError, UnicodeDecodeError):
            continue
        scanned += 1
        omitted += hints['omittedTests']
        for hint in hints['testHints']:
            # No diff of the child itself was requested.
            del hint['changed']
            found.append(dict(path=candidate, **hint))
    return dict(scanned=scanned, skipped=len(modules)-scanned, tests=found[:limit],
                omittedTests=omitted + max(0, len(found)-limit))


def side(blob, spans, limit, tests, related=None, *, data=None):
    result = dict(changed=sum(size for _, size in spans), outside=0, functions=[], omitted=0,
                  outsideRanges=[], omittedRanges=0)
    if tests:
        result.update(testHints=[], omittedTests=0)
    if related:
        result['related'] = dict(scanned=0, skipped=0, tests=[], omittedTests=0)
    if not spans:
        return result
    if data is None:
        require(blob, 'rust-missing-blob')
        data = planner.git('cat-file', 'blob', blob)
    text = data.decode('utf-8')
    clean = masked(text)
    row_count = text.count('\n') + int(not text.endswith('\n'))
    hits, gaps = [], []
    intervals = iter(functions(clean))
    item = next(intervals, None)
    for line, size in spans:
        stop = line + size
        require(1 <= line < stop <= row_count + 1, 'rust-invalid-hunk')
        while line < stop:
            while item and item[1] < line:
                item = next(intervals, None)
            if not item or line < item[0]:
                boundary = min(stop, item[0]) if item else stop
                gaps.append([line, boundary - 1])
                result['outside'] += boundary - line
            else:
                start, end, name = item
                boundary = min(stop, end + 1)
                if not hits or hits[-1]['start'] != start:
                    hits.append(dict(name=name, start=start, end=end, changed=0))
                hits[-1]['changed'] += boundary - line
            line = boundary
    if tests:
        result.update(test_hints(clean, hits, spans, limit))
    if related:
        result['related'] = related_tests(*related, text, clean, hits, limit)
    result.update(functions=hits[:limit], omitted=max(0, len(hits)-limit),
                  outsideRanges=gaps[:limit], omittedRanges=max(0, len(gaps)-limit))
    return result


def blob_at(ref, path):
    entry = planner.git('ls-tree', '-zl', ref, '--', path)
    if not entry:
        return None
    meta, name = entry.split(b'\t', 1)
    require(name == path.encode() + b'\0', 'rust-file-required')
    mode, kind, oid, size = meta.split()
    require(mode in (b'100644', b'100755') and kind == b'blob', 'rust-file-required')
    require(int(size) <= 1024 * 1024, 'rust-file-too-large')
    return oid.decode('ascii')


def report(ref, path, limit, *, tests=False, related=False, base_ref=None):
    validate_path(path)
    require(path.endswith('.rs') and 1 <= limit <= 20, 'invalid-rust-review')
    try:
        head = planner.revision(ref)
        require(head, 'missing-history-ref')
        base = planner.revision(head + '^1' if base_ref is None else base_ref)
        require(base, 'missing-first-parent' if base_ref is None else 'missing-base')
        old, new = blob_at(base, path), blob_at(head, path)
        require(old or new, 'rust-file-required')
        patch = planner.git('diff', '--no-ext-diff', '--no-textconv', '--no-color', '--no-renames',
                            '--unified=0', '--inter-hunk-context=0', base, head, '--', path)
        before, after = diff_spans(patch)
        require(before or after, 'no-text-changes')
        return dict(head=head, base=base, path=path,
                    before=side(old, before, limit, tests, (base, path) if related else None),
                    after=side(new, after, limit, tests, (head, path) if related else None),
                    hintsOnly=True, automatic=False, executed=False,
                    releaseValidated=False)
    except subprocess.SubprocessError:
        raise DiagnosticError('history-unavailable') from None


def diff_spans(patch):
    before, after = [], []
    for hunk in HUNK.finditer(patch):
        for spans, index in ((before, 1), (after, 3)):
            size = int(hunk[index + 1] or 1)
            if size:
                spans.append((int(hunk[index]), size))
    require(len(before) + len(after) <= 2048, 'rust-too-many-hunks')
    return before, after


def working_report(base, head, path, data):
    """Diff bounded in-memory snapshots, without Git filters or copies on disk."""
    oid = blob_at(base, path)
    original = planner.git('cat-file', 'blob', oid) if oid else b''
    current = data if data is not None else b''
    if current == original:
        return None
    require(b'\0' not in original and b'\0' not in current, 'rust-binary-input')
    with ExitStack() as stack:
        fds = []
        for content in (original, current):
            stream = stack.enter_context(os.fdopen(os.memfd_create('wb-rust'), 'w+b'))
            stream.write(content)
            stream.seek(0)
            fds.append(stream.fileno())
        diff = subprocess.run(['/usr/bin/diff', '-U0', '--', *(f'/proc/self/fd/{fd}' for fd in fds)],
                              pass_fds=fds, capture_output=True, timeout=10, env={'LC_ALL': 'C'})
        require(diff.returncode == 1 and not diff.stderr, 'rust-diff-failed')
    before, after = diff_spans(diff.stdout)
    require(before or after, 'no-text-changes')
    return dict(before=side(None, before, 20, True, (base, path), data=original),
                after=side(None, after, 20, True, (head, path), data=current))
