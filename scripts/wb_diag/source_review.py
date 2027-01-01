"""Replay first-page source retrieval against fixed historical changes on Debian."""
import argparse
from collections import Counter
from hashlib import sha256
import json
import re
import statistics
import subprocess
import sys
import time

from wb_diag import ROOT, source
from wb_diag.common import DiagnosticError, encode, require


BASE = '406e4fee7c76cf1d45974fb56b74278db1305c2f'
CORPUS = '4eb409dc03cadc0da26a0d2c7181db976c2b89bf1ea78f79cbd7fde8647f1c7d'
PREVIOUS = ('de537b10', 'f51b1b02', '008b9265', '5767af1b', '01e0281b', 'd00801f9', '71352809')
SKIP = set('''assert debug_assert expect unwrap unwrap_err unwrap_or_else is_err is_ok async match
clone default build format String Result Error write spawn block_on empty sleep as_ref to_string
to_owned into_iter collect std time Duration from_secs from_millis tokio tempfile tempdir super
crate Self'''.split())
TEST = re.compile(r'#\[(?:tokio::)?test[^\]]*\]\s*(?:async )?fn (\w+)\s*\([^)]*\)[^{]*\{')
TOKEN = re.compile(r'\b([a-zA-Z][a-zA-Z0-9_]{4,90})\s*(?=\(|::|\s*\{)')


def hints(body, match):
    marker = match[0].split('fn')[0].strip()
    excerpt = body[match.end():].split('\n' + marker)[0]
    names = []
    for line in excerpt.splitlines()[:36]:
        if line.strip() == '}':
            break
        for name in TOKEN.findall(line.split('//')[0]):
            if name not in names and name not in SKIP:
                names.append(name)
    return names[:8]


def extract(diff):
    """Lexical proxy, not a Rust parser. Insertions use the preceding old line."""
    names, targets, test = [], [], None
    for group in diff.split('diff --git ')[1:]:
        path = group.split(' b/', 1)[0][2:]
        if not path.startswith(('apps/', 'crates/', 'modules/')):
            continue
        for part in re.split(r'^@@ ', group, flags=re.M)[1:]:
            header, _, body = part.partition('\n')
            added = '\n'.join(line[1:] for line in body.splitlines() if line.startswith('+'))
            match = TEST.search(added)
            if match and not test:
                test = match[1]
                names = hints(added, match)
            if match or 'tests/' in path or 'test' in path.split('/')[-1] or '/src/' not in path:
                continue
            start, count = re.match(r'-(\d+)(?:,(\d+))?', header).groups()
            if int(start):
                targets.append([path, int(start), int(start) + max(1, int(count or 1)) - 1])
    return names, targets, test


def corpus():
    cases = []
    for fix in source.git('log', '--no-merges', BASE, '--grep=^fix', '--format=%H', '--', '*.rs').decode().split():
        if fix.startswith(PREVIOUS):
            continue
        diff = source.git('show', '--no-renames', '--no-ext-diff', '--no-textconv', '--no-color',
                          '--format=', '-U0', fix, '--', '*.rs')
        names, targets, test = extract(diff.decode())
        if len(names) >= 2 and targets:
            parent = source.git('rev-parse', fix + '^').decode().strip()
            cases.append([parent, names, fix, targets, test])
    digest = sha256(''.join(json.dumps(case) + '\n' for case in cases).encode()).hexdigest()
    require(digest == CORPUS, 'source-review-corpus-changed')
    return cases


def overlap(page, targets):
    for block in page['blocks']:
        for path, first, last in targets:
            start = block['start']
            if block['path'] == path and start <= last and start + len(block['lines']) > first:
                return True
    return False


def request(parent, args, offset=0, before=None):
    cmd = [sys.executable, 'scripts/wb.py', 'source', '--rev', parent, *args]
    baseline = None
    if before is not None:
        cmd.append('--from-page')
        baseline = (encode(before) + '\n').encode()
    start = time.monotonic()
    result = subprocess.run(cmd, cwd=ROOT, input=baseline, capture_output=True, timeout=30)
    elapsed = round((time.monotonic() - start) * 1000)
    require(result.returncode == 0 and not result.stderr and len(result.stdout) <= 8192,
            'source-review-command-failed')
    page = json.loads(result.stdout)
    require(page['commit'] == parent and page['offset'] == offset, 'source-review-page-mismatch')
    return page, len(result.stdout), elapsed


def replay(parent, names, targets, focus, limit):
    args = [*names, '--focus'] if focus else names
    cursor, size, elapsed, offset = [], 0, 0, 0
    for number in range(1, limit + 1):
        page, length, ms = request(parent, args + cursor, offset)
        elapsed += ms
        size += length
        offset += sum(len(block['lines']) for block in page['blocks'])
        hit = overlap(page, targets)
        if hit or not page['next'] or number == limit:
            return dict(hit=hit, calls=number, size=size, ms=elapsed)
        cursor = ['--after', page['next']]


def locations(page):
    return {(b['path'], b['start'] + i) for b in page['blocks'] for i in range(len(b['lines']))}


def reachable(parent, targets, names, tokens):
    # Score the complete query independently of ranking and pagination. A match
    # at distance <= 2 from an old range would put that range in a window.
    files = {}
    neighbours = []
    for path, start, end in targets:
        if path not in files:
            files[path] = source.git('show', parent + ':' + path).decode().split('\n')
        neighbours.extend(files[path][max(0, start - 3):end + 2])
    text = '\n'.join(neighbours)
    identifiers = set(re.findall(r'[a-zA-Z0-9_]+', text))
    terms = set(source.parts(text))
    return {
        'nextPage': not identifiers.isdisjoint(names),
        'sameTerms': not terms.isdisjoint(source.parts(' '.join(names))),
        'testExact': not identifiers.isdisjoint(tokens),
        'testTerms': not terms.isdisjoint(tokens),
    }


def queries(cases):
    # Share the initial measurement, then charge it to each independent route.
    modes = ['nextPage', 'sameTerms', 'testExact', 'testTerms']
    arms = {mode: [] for mode in modes}
    combinations = Counter()
    coverage, recovered, repeated, returned = (Counter() for _ in range(4))
    first_hits = 0
    for i, (parent, names, _, targets, test) in enumerate(cases):
        first, size, ms = request(parent, [*names, '--focus'])
        first_hit = overlap(first, targets)
        first_hits += first_hit
        offset = sum(len(block['lines']) for block in first['blocks'])
        tokens = list(dict.fromkeys(source.parts(test)))[:8]
        possible = reachable(parent, targets, names, tokens)
        coverage.update(possible)
        prior = locations(first)
        choices = {
            'nextPage': [*names, '--focus', '--after', first['next']] if first['next'] else [],
            'sameTerms': [*names, '--terms'],
            'testExact': [*tokens, '--focus'],
            'testTerms': [*tokens, '--terms'],
        }
        # Rotate second calls to avoid always warming Git for the same mode.
        shift = i % len(modes)
        for mode in modes[shift:] + modes[:shift]:
            row = dict(hit=first_hit, calls=1, size=size, ms=ms)
            if not first_hit and choices[mode]:
                page, length, elapsed = request(parent, choices[mode], offset if mode == 'nextPage' else 0)
                row = dict(hit=overlap(page, targets), calls=2, size=size + length, ms=ms + elapsed)
                second = locations(page)
                repeated[mode] += len(prior & second)
                returned[mode] += len(second)
                if not possible['nextPage'] and row['hit']:
                    recovered[mode] += 1
            arms[mode].append(row)
        if not first_hit:
            combinations['+'.join(m for m in modes if arms[m][-1]['hit']) or 'none'] += 1
    report = summarize(arms)
    for mode in modes:
        report[mode].update(reachable=coverage[mode], recovered=recovered[mode],
                            secondLines=returned[mode], repeatedLines=repeated[mode])
    return dict(cases=len(cases), firstHits=first_hits, secondHits=combinations, **report)


def expand(before, result):
    """Independent decoder for the experiment. Compare its output to the ordinary CLI."""
    if 'windows' not in result:
        return result
    require(result['baseSha256'] == sha256(encode(before).encode()).hexdigest(), 'source-review-base')
    prior = {(b['path'], b['start'] + i): text
             for b in before['blocks'] for i, text in enumerate(b['lines'])}
    restored = {k: v for k, v in result.items() if k not in ('windows', 'baseSha256', 'reusedLines')}
    restored['blocks'] = []
    reused = 0
    for window in result['windows']:
        path, start = window['path'], window['start']
        lines = []
        for part in window['parts']:
            if isinstance(part, str):
                lines.append(part)
            else:
                count = part['seen']
                require(type(count) is int and 0 < count <= len(prior), 'source-review-reference')
                for _ in range(count):
                    lines.append(prior[path, start + len(lines)])
                reused += count
        restored['blocks'].append(dict(path=path, start=start, lines=lines))
    require(result['reusedLines'] == reused, 'source-review-reference')
    return restored


def reuse(cases):
    modes = ['sameTerms', 'testTerms', 'wider']
    results = {mode: Counter() for mode in modes}
    hits = 0
    for i, (parent, names, _, targets, test) in enumerate(cases):
        first, size, _ = request(parent, [*names, '--focus'])
        if overlap(first, targets):
            hits += 1
            continue
        tokens = list(dict.fromkeys(source.parts(test)))[:8]
        for mode, args in zip(modes, ([*names, '--terms'], [*tokens, '--terms'],
                                     [*names, '--focus', '--around', '8'])):
            pair = {}
            for delta in (i % 2, 1 - i % 2):
                pair[delta] = request(parent, args, before=first if delta else None)
            page, full, _ = pair[0]
            compact, small, _ = pair[1]
            require(small <= full and encode(expand(first, compact)) == encode(page),
                    'source-review-delta-mismatch')
            repeated = len(locations(first) & locations(page))
            used = compact.get('reusedLines', 0)
            require(used in (0, repeated), 'source-review-reuse-count')
            results[mode].update(pairs=1, smaller=int(small < full), firstBytes=size, fullBytes=full,
                                 compactBytes=small, repeatedLines=repeated, reusedLines=used,
                                 secondHits=int(overlap(page, targets)))
    return dict(cases=len(cases), firstHits=hits, restored=True, **results)


def compare(cases, limit):
    arms = {'gitOrder': [], 'focus': []}
    counts = Counter()
    for i, (parent, names, _, targets, _) in enumerate(cases):
        for mode in (list(arms) if i % 2 == 0 else list(reversed(arms))):
            arms[mode].append(replay(parent, names, targets, mode == 'focus', limit))
        pair = tuple(arm[-1]['hit'] for arm in arms.values())
        counts[{(True, True): 'both', (False, False): 'neither',
                (False, True): 'focusOnly', (True, False): 'gitOrderOnly'}[pair]] += 1
    return dict(cases=len(cases), paired=counts, **summarize(arms))


def summarize(arms):
    summary = {}
    for mode, rows in arms.items():
        summary[mode] = dict(hits=sum(r['hit'] for r in rows), calls=sum(r['calls'] for r in rows),
                             stdoutBytes=sum(r['size'] for r in rows),
                             medianMs=statistics.median(r['ms'] for r in rows))
    return summary


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument('--reuse', action='store_true', help='verify and measure source pages with --from-page')
    mode.add_argument('--queries', action='store_true', help='compare four second requests after a focus miss')
    mode.add_argument('--pages', type=int, choices=(1, 2, 3), default=1,
                      help='stop each arm at first overlap or this page limit')
    args = parser.parse_args()
    try:
        cases = corpus()
        if args.queries or args.reuse:
            run = reuse if args.reuse else queries
            print(encode(dict(live=False, base=BASE, development=run(cases[:30]),
                              evaluation=run(cases[30:]))))
            return
        print(encode(dict(live=False, pages=args.pages, base=BASE, development=compare(cases[:30], args.pages),
                          evaluation=compare(cases[30:], args.pages))))
    except (DiagnosticError, OSError, ValueError, subprocess.SubprocessError, AttributeError, KeyError) as exc:
        reason = str(exc) if isinstance(exc, DiagnosticError) else 'source-review-failed'
        print(encode(dict(live=False, error=reason)), file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main())
