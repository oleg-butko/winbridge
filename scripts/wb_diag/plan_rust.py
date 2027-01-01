"""Bounded first-parent Rust review hints. Never input to automatic selection."""
from bisect import bisect_right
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


def test_hints(clean, hits, spans, limit):
    """Match test declarations and direct call spellings only, without resolving symbols."""
    rows = clean.split('\n')
    changed = {hit['start'] for hit in hits}
    names = {hit['name'] for hit in hits}
    matches = []
    for start, end, name in functions(clean):
        pos = start - 1
        while pos and (not rows[pos-1].strip() or rows[pos-1].lstrip().startswith('#[')):
            pos -= 1
        attrs = '\n'.join(rows[pos:start-1])
        if not TEST_ATTR.search(attrs):
            continue
        body = '\n'.join(rows[start-1:end]).partition('{')[2]
        calls = sorted(names.intersection(CALL.findall(body)))
        attr_changed = any(rows[i].lstrip().startswith('#[') and
                           any(line <= i + 1 < line + size for line, size in spans)
                           for i in range(pos, start-1))
        if start in changed or attr_changed or calls:
            matches.append(dict(name=name, line=start, changed=start in changed or attr_changed,
                                ignored=bool(IGNORE_ATTR.search(attrs)), calls=calls[:limit],
                                omittedCalls=max(0, len(calls)-limit)))
    return dict(testHints=matches[:limit], omittedTests=max(0, len(matches)-limit))


def side(blob, spans, limit, tests):
    result = dict(changed=sum(size for _, size in spans), outside=0, functions=[], omitted=0,
                  outsideRanges=[], omittedRanges=0)
    if tests:
        result.update(testHints=[], omittedTests=0)
    if not spans:
        return result
    require(blob, 'rust-missing-blob')
    text = planner.git('cat-file', 'blob', blob).decode('utf-8')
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


def report(ref, path, limit, *, tests=False):
    validate_path(path)
    require(path.endswith('.rs') and 1 <= limit <= 20, 'invalid-rust-review')
    try:
        head = planner.revision(ref)
        require(head, 'missing-history-ref')
        base = planner.revision(head + '^1')
        require(base, 'missing-first-parent')
        old, new = blob_at(base, path), blob_at(head, path)
        require(old or new, 'rust-file-required')
        patch = planner.git('diff', '--no-ext-diff', '--no-textconv', '--no-color', '--no-renames',
                            '--unified=0', '--inter-hunk-context=0', base, head, '--', path)
        before, after = [], []
        for hunk in HUNK.finditer(patch):
            for spans, index in ((before, 1), (after, 3)):
                size = int(hunk[index + 1] or 1)
                if size:
                    spans.append((int(hunk[index]), size))
        require(before or after, 'no-text-changes')
        require(len(before) + len(after) <= 2048, 'rust-too-many-hunks')
        return dict(head=head, base=base, path=path, before=side(old, before, limit, tests),
                    after=side(new, after, limit, tests), hintsOnly=True, automatic=False, executed=False,
                    releaseValidated=False)
    except subprocess.SubprocessError:
        raise DiagnosticError('history-unavailable') from None
