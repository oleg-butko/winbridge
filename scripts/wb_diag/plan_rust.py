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


def side(blob, spans, limit):
    result = dict(changed=sum(size for _, size in spans), outside=0, functions=[], omitted=0,
                  outsideRanges=[], omittedRanges=0)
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


def report(ref, path, limit):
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
        return dict(head=head, base=base, path=path, before=side(old, before, limit),
                    after=side(new, after, limit), hintsOnly=True, automatic=False, executed=False,
                    releaseValidated=False)
    except subprocess.SubprocessError:
        raise DiagnosticError('history-unavailable') from None
