"""Aggregate committed path sets only. No worktree reads, test execution or release decisions."""
from collections import Counter
import os
import re
import subprocess

from . import check_plan as planner
from .common import DiagnosticError, require


def changes(head, count):
    raw = planner.git('log', '--first-parent', '--diff-merges=first-parent', '--root',
                      '--no-renames', '--no-ext-diff', '--no-textconv', '--ignore-submodules=none',
                      '--no-notes', '--no-show-signature', '--no-color', '--name-only', '-z',
                      '--format=%x00%H', f'-{count}', head, '--')
    # NUL separates paths. A second NUL starts a commit, including empty commits.
    require(raw.startswith(b'\0') and raw.endswith(b'\0'), 'history-incomplete')
    for item in raw[1:-1].split(b'\0\0'):
        oid, _, names = item.partition(b'\0')
        require(re.fullmatch(rb'[0-9a-f]{40,64}', oid) and (not names or names.startswith(b'\n')),
                'history-incomplete')
        yield oid.decode('ascii'), {os.fsdecode(name) for name in names[1:].split(b'\0') if name}


def ranked(counts, limit):
    return sorted(counts, key=lambda key: (-counts[key], key))[:limit]


def summarize(records, limit):
    areas, gaps, modules, alone, with_docs = (Counter() for _ in range(5))
    commits = updater = unknown = empty = physical_only = 0
    for oid, paths in records:
        commits += 1
        if not paths:
            empty += 1
            continue
        classified = {path: planner.classify(path) for path in paths}
        touched = set().union(*classified.values())
        areas.update(touched)
        if 'unknown' in touched:
            unknown += 1
            gaps.update(p for p, groups in classified.items() if 'unknown' in groups)
        if 'updater' not in touched:
            continue
        updater += 1
        physical_only += paths == {planner.PHYSICAL}
        by_module = {}
        for path, groups in classified.items():
            if 'updater' in groups:
                module = path.split('/')[3].split('.')[0]
                if re.fullmatch('[a-z][a-z0-9_]{0,63}', module):
                    by_module.setdefault(module, set()).add(path)
        modules.update(by_module.keys())
        for module, files in by_module.items():
            other = paths - files
            if not other:
                alone[module] += 1
            elif all(classified[p] == {'docs'} for p in other):
                with_docs[module] += 1
    require(commits > 0, 'history-incomplete')
    scripts = [p for p in ranked(gaps, len(gaps))
               if re.fullmatch(r'scripts/[a-z0-9_-]{1,88}[.](?:py|ps1|mjs)', p)]
    return dict(commits=commits, oldest=oid, empty=empty, unknownCommits=unknown,
                unknownPaths=len(gaps), updaterCommits=updater, physicalOnly=physical_only,
                topAreas={k: areas[k] for k in ranked(areas, limit)},
                unknownScripts={k: gaps[k] for k in scripts[:limit]},
                modules=[dict(module=k, touched=modules[k], alone=alone[k], plusDocs=with_docs[k])
                         for k in ranked(modules, limit)])


def report(ref, count, limit):
    require(1 <= count <= 1000 and 1 <= limit <= 20, 'invalid-history-limit')
    try:
        head = planner.revision(ref)
        require(head, 'missing-history-ref')
        require(planner.git('rev-parse', '--is-shallow-repository').strip() == b'false',
                'shallow-history')
        return dict(head=head, firstParent=True, executed=False, releaseValidated=False,
                    **summarize(changes(head, count), limit))
    except subprocess.SubprocessError:
        raise DiagnosticError('history-unavailable') from None
