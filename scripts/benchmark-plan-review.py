#!/usr/bin/env python3
"""Replay the driver and focus edits in a disposable Git tree. No Windows or network."""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

from wb_diag import check_plan
from wb_diag.common import DiagnosticError, encode, require

DRIVER = 'b5cdd057606ea7050a99b4ef0cd9faf5bb00983e'
FOCUS = '3c569597b43d697ae75736cd6f0c46aef36c78be'
RUST = ('apps/update/src/runtime_replacement/driver.rs', 'apps/update/src/runtime_replacement.rs',
        'apps/update/src/journal/runtime_replacement/tests.rs',
        'apps/update/src/journal/runtime_replacement/tests/driver.rs')
CATALOG = (check_plan.CATALOG, 'scripts/test-updater-dev.py', 'docs/agents/focus-v1-examples.json')
PROGRAM = """import sys
from pathlib import Path
import agent_tmp, wb
wb.check_plan.ROOT = agent_tmp.ROOT = Path(sys.argv.pop(1))
sys.exit(wb.main())
"""


def git(root, *args):
    env = {k: v for k, v in os.environ.items() if not k.startswith('GIT_')}
    env.update(GIT_CONFIG_NOSYSTEM='1', GIT_CONFIG_GLOBAL=os.devnull, GIT_ALLOW_PROTOCOL='',
               GIT_AUTHOR_DATE='2027-01-01T00:00:00Z', GIT_COMMITTER_DATE='2027-01-01T00:00:00Z')
    subprocess.run(['git', '-C', root, '-c', 'core.hooksPath=/dev/null', '-c', 'user.name=Fixture',
                    '-c', 'user.email=fixture@example.invalid', *args], env=env, check=True,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=10)


def copy(root, revision, files):
    for name in files:
        target = root / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(check_plan.git('cat-file', 'blob', revision + ':' + name))


def stages(root):
    git(root, 'init', '-q', '--template=', '-b', 'main')
    (root / '.gitignore').write_text('.winbridge/\n')
    copy(root, DRIVER + '^', RUST[:-1] + CATALOG)
    git(root, 'add', '-A')
    git(root, 'commit', '-qm', 'baseline')
    git(root, 'update-ref', 'refs/remotes/origin/main', 'HEAD')
    copy(root, DRIVER, RUST[:1])
    yield 'driver', []
    copy(root, DRIVER, RUST[1:])
    yield 'tests', []
    git(root, 'add', 'apps')
    yield 'stage', []
    git(root, 'commit', '-qm', 'driver')
    yield 'commit', []
    copy(root, FOCUS, CATALOG)
    yield 'catalog', []
    git(root, 'add', 'docs', 'scripts')
    git(root, 'commit', '-qm', 'catalog')
    yield 'committed', []
    yield 'lost', ['--context', 'main33']
    yield 'recover', ['--context', 'main33']
    yield 'repeat', ['--context', 'main33']


def invoke(root, calls, *args):
    start = time.monotonic_ns()
    raw = subprocess.check_output([sys.executable, '-B', '-c', PROGRAM, str(root), *args],
                                  cwd=Path(__file__).resolve().parent, timeout=30)
    calls.update(calls=1, stdoutBytes=len(raw), elapsedMs=round((time.monotonic_ns() - start) / 1e6))
    return json.loads(raw)


def sha(review):
    return hashlib.sha256(json.dumps(review, sort_keys=True, separators=(',', ':')).encode()).hexdigest()


def verify(review, plan):
    focus = plan['iteration']
    require(not plan['problems'] and not plan['unknownPathsCount'] and not focus['automatic']
            and not focus['groups'] and 'no-pilot-match' in focus['blockers']
            and focus['catalogSha256'] and check_plan.FULL in plan['required']
            and ('Main33' in plan['required']) == ('main33' in plan['context']), 'unexpected-plan')
    require(review['reviewOnly'] and not review['executed'] and not review['releaseValidated']
            and all(review.get(k) == plan[k] for k in ('head', 'layers', 'scope', 'required', 'needsReview'))
            and review.get('context', []) == plan['context']
            and review['focus'] == dict(eligible=False, groups=[], blockers=focus['blockers'],
                                        uncoveredAreas=focus['uncoveredAreas']), 'review-mismatch')


def replay(root):
    totals = {key: Counter() for key in ('separate', 'combined', 'follow')}
    rows = []
    cursor, previous = '203:follow', None
    for i, (step, context) in enumerate(stages(root)):
        # Independent full plan for every decision. Only the final handoff counts in each route.
        cost = Counter()
        plan = invoke(root, cost, 'check-plan', *context)
        args = ['plan-review', '--working', '--limit', '4', *context]
        batch = [*args, '--why', 'full', '--why', 'focus']
        before = totals['follow']['stdoutBytes']
        for route in (totals if i % 2 == 0 else reversed(totals)):
            calls = totals[route]
            if route == 'separate':
                separate = invoke(root, calls, *args)
                separate['why'] = {}
                for query in ('full', 'focus'):
                    detail = invoke(root, calls, 'check-plan', '--why', query, *context)
                    keys = ('decision', 'areas') if query == 'focus' else ('decision', 'triggeredBy', 'triggeredContexts')
                    separate['why'][detail['query']] = {k: detail[k] for k in keys}
            elif route == 'combined':
                combined = invoke(root, calls, *batch)
            else:
                answer = invoke(root, calls, *batch, '--session', cursor)
        verify(combined, plan)
        token = answer.pop('session')
        require(answer.pop('resynced', False) == (step == 'recover'), 'missed-response')
        if 'replace' in answer:
            require(previous is not None and cursor.endswith(':' + sha(previous)), 'wrong-baseline')
            current = {k: v for k, v in previous.items() if k not in answer['remove']}
            current.update(answer['replace'])
        else:
            current = answer
        require(current == combined == separate and token.endswith(':' + sha(current)), 'different-decisions')
        if step != 'lost':
            cursor, previous = token, current
        rows.append([step, len(plan['required']), totals['follow']['stdoutBytes'] - before])
    for calls in totals.values():
        calls.update(cost)
    return dict(scenario='driver-v1', stepsRequiredAndBytes=rows, finalPlanIncluded=True,
                totals=totals, checksExecuted=False)


if __name__ == '__main__':
    try:
        require(len(sys.argv) == 1, 'no-arguments-expected')
        require(check_plan.revision(DRIVER + '^') and check_plan.revision(FOCUS), 'missing-git-history')
        with tempfile.TemporaryDirectory(prefix='wb-review-') as directory:
            print(encode(replay(Path(directory).resolve())))
    except DiagnosticError as exc:
        sys.exit(str(exc))
    except (OSError, subprocess.SubprocessError):
        sys.exit('review-replay-unavailable')
