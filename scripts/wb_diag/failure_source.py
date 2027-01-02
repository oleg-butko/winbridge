"""Map a conventional updater libtest name to a bounded hint in one immutable Git tree."""
import re
import subprocess

from . import check_plan, plan_rust
from .common import DiagnosticError, encode, require

ROOT = 'apps/update/src/'
IDENT = re.compile(r'[A-Za-z_][A-Za-z_0-9]{0,95}')
SCOPE = re.compile(r'\bmod\s+(?:r#)?([A-Za-z_][A-Za-z_0-9]*)\s*\{|[{}]')
ASSERT = re.compile(r'\b(?:debug_)?assert(?:_eq|_ne)?\s*!')
UNWRAP = re.compile(r'\.\s*(?:unwrap|expect)\s*\(')


def candidates(modules):
    # The tail of the module path may live inline in any ancestor file.
    for count in range(len(modules), 0, -1):
        prefix = ROOT + '/'.join(modules[:count])
        for suffix in ('.rs', '/mod.rs'):
            yield prefix + suffix, modules[count:]
    yield ROOT + 'lib.rs', modules


def match(text, inline, name):
    clean = plan_rust.masked(text)
    lines = clean.split('\n')
    stack = []
    offset = previous = 0
    scopes = iter(SCOPE.finditer(clean))
    token = next(scopes, None)
    for start, end, function in plan_rust.functions(clean):
        if function != name:
            continue
        offset += sum(len(line) + 1 for line in lines[previous:start-1])
        previous = start - 1
        while token and token.start() < offset:
            if token[0] == '}':
                stack.pop()
            else:
                stack.append(token[1])
            token = next(scopes, None)
        if stack != inline:
            continue
        _, attrs = plan_rust.test_attributes(lines, start)
        if not plan_rust.TEST_ATTR.search(attrs):
            continue
        result = dict(first=start, last=end, ignored=bool(plan_rust.IGNORE_ATTR.search(attrs)))
        for key, pattern in (('assertLines', ASSERT), ('unwrapLines', UNWRAP)):
            hits = [i for i in range(start, end + 1) if pattern.search(lines[i-1])]
            result[key] = hits[:12]
            if len(hits) > 12:
                result[key + 'Omitted'] = len(hits) - 12
        yield result


def excerpt(hit, text):
    # Preserve exact LF line numbering for a follow-up with source --lines.
    lines = []
    remaining = 3584
    for line in text.split('\n')[hit['first']-1:hit['last']]:
        remaining -= len(encode(line)) + 1
        if remaining < 0 or len(lines) == 96:
            break
        lines.append(line)
    hit['lines'] = lines
    following = hit['first'] + len(lines)
    if following <= hit['last']:
        hit['remaining'] = f"{hit['path']}:{following}-{hit['last']}"


def locate(rev, test, body):
    *modules, name = test.split('::')
    if len(modules) > 6 or not all(IDENT.fullmatch(item) for item in [*modules, name]):
        return dict(status='unsupported-test-name')
    try:
        commit = check_plan.revision(rev)
        if not commit or (rev != 'HEAD' and not commit.startswith(rev)):
            return dict(status='revision-unavailable')
        hit = None
        for path, inline in candidates(modules):
            oid = plan_rust.blob_at(commit, path)
            if not oid:
                continue
            raw = check_plan.git('cat-file', 'blob', oid)
            if name.encode() not in raw:
                continue
            require(b'\0' not in raw, 'invalid-source-text')
            text = raw.decode()
            for row in match(text, inline, name):
                if hit:
                    return dict(commit=commit, status='ambiguous-test')
                hit = dict(commit=commit, status='hint', path=path, **row)
                if body:
                    excerpt(hit, text)
        return hit or dict(commit=commit, status='no-conventional-match')
    except (DiagnosticError, OSError, ValueError, subprocess.SubprocessError):
        return dict(status='source-unavailable')
