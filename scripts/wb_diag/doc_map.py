"""Read-only link analysis of one Git commit. Never follow a link on disk."""
from collections import defaultdict
from html.parser import HTMLParser
import posixpath
import re
import subprocess
from urllib.parse import unquote

from . import ROOT
from .common import MIB, encode, require


ROOTS = {'README.md', 'AGENTS.md', 'docs/README.md'}
LINK = re.compile(r'(?<!!)\[[^\]\n]+\]\(([^\s)]+)(?:\s+"[^"]*")?\)')


def git(*args, data=None):
    try:
        return subprocess.run(['git', '--no-optional-locks', *args], cwd=ROOT, input=data,
                              capture_output=True, timeout=30, check=True).stdout
    except subprocess.SubprocessError:
        require(False, 'git-unavailable-or-incomplete')


def committed():
    head = git('rev-parse', '--verify', 'HEAD^{commit}').strip().decode()
    files = {}
    total = 0
    for entry in git('ls-tree', '-rlz', head).split(b'\0'):
        if not entry:
            continue
        info, raw = entry.split(b'\t', 1)
        if not (raw.endswith(b'.md') or raw.startswith(b'docs/') and raw.endswith(b'.html')):
            continue
        mode, kind, oid, size = info.split()
        require(mode in (b'100644', b'100755') and kind == b'blob', 'unsupported-document')
        total += int(size)
        require(total <= 64 * MIB, 'document-budget')
        files[raw.decode()] = (oid, int(size))
    require(ROOTS <= files.keys(), 'missing-document-roots')
    data = git('cat-file', '--batch', data=b''.join(oid + b'\n' for oid, _ in files.values()))
    documents = {}
    offset = 0
    for path, (oid, size) in files.items():
        end = data.index(b'\n', offset)
        require(data[offset:end].split() == [oid, b'blob', str(size).encode()], 'missing-document')
        offset = end + 1
        documents[path] = data[offset:offset + size].decode('utf-8-sig')
        offset += size + 1
    require(offset == len(data), 'missing-document')
    return head, documents


class Anchors(HTMLParser):
    def __init__(self):
        super().__init__()
        self.links = []

    def handle_starttag(self, tag, attrs):
        if tag == 'a' and dict(attrs).get('href'):
            self.links.append((self.getpos()[0], dict(attrs)['href']))


def links(path, content):
    if path.endswith('.html'):
        parser = Anchors()
        parser.feed(content)
        parser.close()
        yield from parser.links
        return
    fence = None
    for number, line in enumerate(content.splitlines(), 1):
        if fence:
            if re.fullmatch(re.escape(fence[0]) + '{' + str(len(fence)) + ',}', line.strip()):
                fence = None
            continue
        marker = re.match(r'^ {0,3}(`{3,}|~{3,})', line)
        if marker:
            fence = marker[1]
            continue
        for match in LINK.finditer(re.sub(r'`[^`]*`', 'CODE', line)):
            yield number, match[1]


def reachable(graph, omitted):
    seen = set()
    todo = list(ROOTS - omitted)
    while todo:
        path = todo.pop()
        if path not in seen and path not in omitted:
            seen.add(path)
            todo.extend(graph[path] - seen)
    return seen


def review(documents, omit, limit):
    require(omit <= documents.keys() and not omit & ROOTS, 'invalid-omission')
    graph = {p: set() for p in documents}
    incoming = defaultdict(set)
    affected, missing = [], []
    for path, content in documents.items():
        for line, href in links(path, content):
            name = unquote(re.split('[?#]', href, maxsplit=1)[0])
            if not name or name.startswith('/') or re.match(r'^[a-zA-Z][\w+.-]*:', name):
                continue
            target = posixpath.normpath(posixpath.join(posixpath.dirname(path), name))
            if target not in documents:
                if name.endswith('.md') or target.startswith('docs/') and name.endswith('.html'):
                    missing.append(dict(source=path, line=line))
                continue
            if target == path:
                continue
            graph[path].add(target)
            incoming[target].add(path)
            if target in omit and path not in omit:
                affected.append(dict(source=path, line=line, target=target, fragment='#' in href))
    current = reachable(graph, set())
    lost = current - omit - reachable(graph, omit)
    result = dict(documents=len(documents), edges=sum(map(len, graph.values())),
                  reachable=len(current), omitted=len(omit), live=False, safeToArchiveVerified=False)
    for key, items in [('unreachable', sorted(documents.keys() - current)),
                       ('noIncoming', sorted(documents.keys() - incoming.keys() - ROOTS)),
                       ('missingLinks', missing), ('affectedLinks', affected), ('lostReachability', sorted(lost))]:
        result[key] = dict(total=len(items), items=items[:limit])
    return result


def audit(omit, limit):
    require(1 <= limit <= 64 and len(omit) <= 32 and len(set(omit)) == len(omit), 'invalid-budget')
    head, documents = committed()
    result = dict(commit=head, **review(documents, set(omit), limit))
    groups = [v['items'] for v in result.values() if isinstance(v, dict)]
    while len(encode(result)) + 1 > 8192:
        longest = max(groups, key=len)
        require(longest, 'document-budget')
        longest.pop()
    return result
