"""Offline checks for the agent CLI, never issue Windows commands."""

import json
from concurrent.futures import ThreadPoolExecutor
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
import uuid
from unittest.mock import patch

import wb
from wb_plan_cases import CheckPlanTests
from wb_diag import attempt_delta, brief, catalog, cost, observations, query, session_review
from wb_diag.common import DiagnosticError, digest, encode, script


class SessionReviewTests(unittest.TestCase):
    def test_session_review_checks_answers_and_entry_in_both_orders(self):
        calls = []

        def route(session, compact):
            calls.append(compact)
            return ('snapshot', dict(status='ok'))

        def command(*args, **kwargs):
            return subprocess.CompletedProcess([], 0, stdout=b'brief', stderr=b'')

        with patch.dict(session_review.CASES, demo=route), patch.object(subprocess, 'run', command):
            report = session_review.benchmark('demo', 'unused')
            self.assertEqual(calls, [False, True, True, False])
            self.assertEqual([row['stdoutBytes'] for row in report['runs']], [5] * 4)
            with patch.dict(session_review.CASES, demo=lambda session, compact: ('snapshot', int(compact))):
                with self.assertRaisesRegex(session_review.ReviewError, 'answers-differ'):
                    session_review.benchmark('demo', 'unused')
            with patch.object(session_review.Session, 'call', side_effect=[b'first', b'other']):
                with self.assertRaisesRegex(session_review.ReviewError, 'brief-changed'):
                    session_review.benchmark('demo', 'unused')

    def test_session_review_rejects_cli_error_without_exposing_paths(self):
        with patch.object(subprocess, 'run', return_value=subprocess.CompletedProcess([], 2, b'', b'private')):
            with self.assertRaisesRegex(session_review.ReviewError, '^cli-failed$'):
                session_review.benchmark('operator', 'unused')


class BriefTests(unittest.TestCase):
    def test_repeated_parses_do_not_share_options_or_defaults(self):
        for argv, name, flag in ((['brief'], 'peer', '--peer'),
                                 (['cost', '@run'], 'baseline', '--baseline')):
            first = wb.arguments(argv)
            getattr(first, name).append('local')
            self.assertEqual(getattr(wb.arguments(argv + [flag, 'new']), name), ['new'])
            self.assertEqual(getattr(wb.arguments(argv), name), [])
        wb.arguments(['events', 'a', '--compact', '--actor', 'worker'])
        clean = wb.arguments(['events', 'b'])
        self.assertIsNone(clean.actor)
        self.assertFalse(clean.compact)

    def test_current_checkout(self):
        # The unexpanded document paths are part of the entry contract.
        with patch.object(brief, 'git_brief', return_value=('offline', {})):
            text = brief.render('203')
        self.assertLessEqual(len(text.encode()), 30 * 1024)
        for path, _, _ in brief.SECTIONS:
            self.assertIn('[' + path + ':', text)
        self.assertIn('[docs/agents/203.md:', text)

    def test_brief_delta_scopes_agent_and_keeps_git_visible(self):
        with patch.object(brief, 'git_brief', return_value=('local refs', {})):
            full = brief.render('203')
            token = full.splitlines()[-1].split()[1]
            delta = brief.render('203', after=token)
            self.assertIn('local refs', delta)
            self.assertNotIn('[docs/handoff.md:', delta)
            self.assertLess(len(delta.encode()), len(full.encode()) // 4)
            for user, tag in [('204', token), (None, token), ('203', token[:-1])]:
                with self.assertRaises(ValueError):
                    brief.render(user, after=tag)

    def test_brief_delta_sees_changes_beyond_budget_and_rechecks_headings(self):
        with tempfile.TemporaryDirectory() as folder, patch.object(brief, 'ROOT', Path(folder)), \
                patch.object(brief, 'git_brief', return_value=('git', {})), \
                patch.object(brief, 'SECTIONS', [('a', '## section', 16), ('b', None, 10)]):
            a = Path(folder) / 'a'
            a.write_text('## section\nabc\nlonger text\n')
            (Path(folder) / 'b').write_text('other')
            token = brief.render().splitlines()[-1].split()[1]
            a.write_text('## section\nabc\nnew content\n')
            changed = brief.render(after=token)
            self.assertIn('[a:', changed)
            self.assertIn('продолжение a:', changed)
            self.assertNotIn('[b:', changed)
            self.assertNotIn(token, changed)
            a.write_text('## another')
            with self.assertRaises(ValueError):
                brief.render(after=token)

    def test_peer_handoff_only_reappears_when_changed(self):
        peer = {'origin/one': '# peer\nincident-1'}
        with patch.object(brief, 'git_brief', return_value=('peer revision', peer)):
            full = brief.render()
            self.assertIn('incident-1', full)
            token = full.splitlines()[-1].split()[1]
            delta = brief.render(after=token)
            self.assertNotIn('incident-1', delta)
            self.assertIn('peer revision', delta)
            peer['origin/one'] = '# peer\nincident-2'
            self.assertIn('incident-2', brief.render(after=token))

    def test_incident_above_first_section_is_not_lost(self):
        lines = ['# header', 'incident', '## latest', 'current', '## old', 'older']
        text, limited = brief.excerpt('docs/handoff.md', lines, None, 512)
        self.assertFalse(limited)
        self.assertIn('incident', text)
        self.assertIn('current', text)
        self.assertNotIn('older', text)

    def test_utf8_budget_whole_lines_and_visible_continuation(self):
        text, limited = brief.excerpt('d', ['раз', 'два'], None, 8)
        self.assertTrue(limited)
        self.assertIn('раз', text)
        self.assertNotIn('два', text)
        self.assertIn('d:2–2', text)

    def test_missing_or_ambiguous_section(self):
        for lines in (['## other'], ['## title', '## title']):
            with self.assertRaises(ValueError):
                brief.excerpt('d', lines, '## title', 100)

    def test_multiple_peers_use_their_own_fork_points(self):
        def fake(*args):
            if args[0] == 'rev-list':
                return '1 0'
            if args[0] == 'rev-parse' and args[1] == '--verify':
                return 'one' if '/one^' in args[-1] else 'two'
            if args[0] == 'merge-base':
                return 'base-' + args[1]
            if args[0] == 'diff':
                if args[-1] == 'HEAD':
                    return 'shared' if args[-2] == 'base-one' else 'ours'
                return 'shared'
            return 'main'
        with patch.object(brief, 'git', side_effect=fake):
            text, _ = brief.git_brief(['origin/one', 'origin/two', 'origin/one'])
        self.assertEqual(text.count('origin/one '), 1)
        self.assertIn('base-one · общих путей в коммитах 1', text)
        self.assertIn('base-two · общих путей в коммитах 0', text)

    def test_invalid_scope(self):
        with self.assertRaises(ValueError):
            brief.render('../203')
        with self.assertRaises(ValueError):
            brief.git_brief(['origin/main:config'])


PRIVATE = 'do-not-echo-fixture-payload'


def write(path, data):
    path.write_text(encode(data), encoding='utf-8')


def native_fixture(directory, *, passed=True, count=3):
    directory.mkdir(exist_ok=True)
    commands = []
    for i in range(count):
        name = f'command-{i}'
        commands.append(dict(name=name, startedAt='2026-12-29T00:00:00Z', elapsedMs=i * 1000,
                             arguments=[PRIVATE], exitCode=0 if passed or i else 1,
                             stdout=name + '.jsonl', stderr=name + '.log'))
        write(directory / (name + '.jsonl'), dict(reason='compiler-message',
              message=dict(level='warning', message=PRIVATE)))
        (directory / (name + '.log')).write_text('stderr: ' + PRIVATE)
    write(directory / 'report.json', dict(schemaVersion=1, kind='compiler_cache_native_measurement',
          platform='windows', validationMode='full', passed=passed, runtimeApplied=False,
          endToEndUpdateValidated=False, commands=commands))
    seal(directory)


def seal(directory):
    files = []
    for path in sorted(directory.iterdir()):
        if path.name == 'report.ready.json':
            continue
        data = path.read_bytes()
        files.append(dict(path=path.name, bytes=len(data), sha256=digest(data)))
    write(directory / 'report.ready.json', dict(schemaVersion=1, files=files))


def state_fixture():
    return dict(schemaVersion=1, createdAt=1, phase='waiting', tasks=[],
                updateId=str(uuid.uuid4()), runnerContext=dict(instanceId='test', journalIncarnation='test'))


class CliCase(unittest.TestCase):
    def delta(self, path, before, *args, fail=False):
        with patch('sys.stdin') as stream:
            stream.buffer.read.return_value = encode(before).encode()
            return self.cli('watch', path, '--from-summary', '--delta', '--seconds', 0, *args, fail=fail)

    def cli(self, *args, fail=False):
        out, err = StringIO(), StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            code = wb.main(list(map(str, args)))
        self.assertNotIn(PRIVATE, out.getvalue() + err.getvalue())
        self.assertEqual(code, 2 if fail else 0, err.getvalue())
        self.assertFalse(out.getvalue() if fail else err.getvalue())
        payload = json.loads(err.getvalue() if fail else out.getvalue())
        if fail:
            self.assertEqual(payload['outcome'], 'indeterminate')
        return payload

    def follow(self, source, result, fail=False):
        self.assertLessEqual(len(encode(result)) + 1, 4096)
        follow = result['next']
        self.assertIn(follow['command'], ('events', 'build-review'))
        self.assertEqual(follow['options'][-2:], ['--snapshot', result['snapshot']])
        return self.cli(follow['command'], source, *follow['options'], fail=fail)


class OfflineTests(CliCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.result = self.root / 'result'
        self.state = self.root / 'state.json'

    def test_observer_filters_reject_unrelated_results(self):
        native_fixture(self.result)
        for opt, item in [('--flag', 'output-loss'), ('--changed', 'status')]:
            result = self.cli('events', self.result, opt, item, fail=True)
            self.assertEqual(result['error'], 'observation-log-required')

    def test_process_exit_codes_and_streams(self):
        native_fixture(self.result)
        cli = [sys.executable, str(Path(__file__).with_name('wb.py')), 'summary']
        for source, expected in [(self.result, 0), (self.state, 2)]:
            run = subprocess.run([*cli, source], capture_output=True, text=True, timeout=10)
            self.assertEqual(run.returncode, expected)
            self.assertNotIn(PRIVATE, run.stdout + run.stderr)
            self.assertFalse(run.stdout if expected else run.stderr)
            self.assertEqual(json.loads(run.stderr if expected else run.stdout),
                             self.cli('summary', source, fail=expected != 0))

    def test_integrity_is_not_release_acceptance(self):
        native_fixture(self.result)
        r = self.cli('summary', self.result)
        self.assertTrue(r['reportedPassed'])
        self.assertFalse(r['releaseValidated'] or r['live'] or r['runtimeApplied'] or r['endToEnd'])
        self.assertEqual(r['levels'], dict(info=3, warning=3))
        self.assertEqual(r['slowestMs'][0], ['command-2', 2000])
        self.assertLessEqual(len(encode(r)) + 1, 2048)

    def test_half_open_utc_interval_and_unknown_time(self):
        native_fixture(self.result, passed=False)
        r = self.cli('events', self.result, '--since', '2026-12-28T19:00:00-05:00',
                     '--until', '2026-12-29T00:00:01Z', '--level', 'warning', '--level', 'error')
        self.assertEqual([e['phase'] for e in r['events']], ['command-0'])
        self.assertEqual(r['excludedUnknownTime'], 4)
        self.cli('events', self.result, '--since', '2026-12-29T00:00:00', fail=True)

    def test_pages_do_not_skip_and_bind_to_filter_and_source(self):
        native_fixture(self.result, count=10)
        args = ['events', self.result, '--actor', 'runner', '--max-bytes', '1024']
        first = r = self.cli(*args)
        seen = []
        while True:
            self.assertLessEqual(len(encode(r)) + 1, 1024)
            seen.extend(e['command'] for e in r['events'])
            if r['nextCursor'] is None:
                break
            r = self.cli(*args, '--cursor', r['nextCursor'])
        self.assertEqual(seen, list(range(10)))
        self.cli(*args, '--level', 'error', '--cursor', first['nextCursor'], fail=True)
        (self.result / 'command-0.log').write_text('changed')
        seal(self.result)
        self.cli(*args, '--cursor', first['nextCursor'], fail=True)
        self.cli(*args, '--snapshot', first['snapshot'], fail=True)

    def test_grouping_uses_filtered_rows_and_its_own_cursor(self):
        native_fixture(self.result)
        path = self.result / 'command-1.jsonl'
        path.write_bytes((path.read_bytes() + b'\n') * 5)
        seal(self.result)
        args = ['events', self.result, '--level', 'warning', '--limit', '1']
        first = self.cli(*args, '--group')
        self.assertEqual((first['matched'], first['groups']), (7, 3))
        self.cli(*args, '--cursor', first['nextCursor'], fail=True)
        second = self.cli(*args, '--group', '--cursor', first['nextCursor'])
        self.assertEqual(second['events'][0]['count'], 5)
        self.assertEqual(second['events'][0]['unknownTime'], 5)
        self.assertIsNone(second['events'][0]['latestMs'])

    def test_counts_keep_missing_status_severity_time_and_filter_scope(self):
        rows = [dict(actor='worker', level='warning', atMs=80),
                dict(actor='worker', level='error', atMs=30),
                dict(actor='worker', level='unknown', atMs=None)]
        group, = query.grouped(rows, 'status')
        self.assertEqual(group, dict(status=None, earliestMs=30, latestMs=80, unknownTime=1,
                                     levels=dict(warning=1, error=1, unknown=1), count=3))
        native_fixture(self.result)
        args = ['events', self.result, '--level', 'warning', '--limit', 1]
        first = self.cli(*args, '--count-by', 'phase')
        self.assertEqual((first['matched'], first['groups'], first['countBy']), (3, 3, 'phase'))
        self.assertEqual(first['events'][0]['unknownTime'], 1)
        cursor = ['--cursor', first['nextCursor']]
        for layout in ([], ['--group'], ['--count-by', 'actor']):
            self.cli(*args, *layout, *cursor, fail=True)
        second = self.cli(*args, '--count-by', 'phase', *cursor)
        self.assertEqual(second['events'][0]['phase'], 'command-1')
        bounded = self.cli(*args, '--since', '2026-01-01T00:00:00Z', '--count-by', 'level')
        self.assertEqual((bounded['groups'], bounded['excludedUnknownTime']), (0, 3))

    def test_grouping_preserves_times_and_failure_identity(self):
        row = dict(actor='worker', phase='Probe', level='error', status='failed')
        groups = query.grouped([row | dict(atMs=t) for t in [200, None, 40, 170]] +
                               [row | dict(atMs=40, reason='another')])
        self.assertEqual(len(groups), 2)
        self.assertEqual(groups[0], row | dict(earliestMs=40, latestMs=200, count=4, unknownTime=1))

    def test_missing_and_changed_artifacts(self):
        self.cli('summary', self.result, fail=True)
        native_fixture(self.result)
        (self.result / 'command-1.log').write_text('x' * len('stderr: ' + PRIVATE))
        self.cli('summary', self.result, fail=True)
        (self.result / 'command-1.log').unlink()
        self.cli('summary', self.result, fail=True)

    def test_temporary_replacement_inside_manifest_reader_is_detected(self):
        native_fixture(self.result)
        substituted = {p.name: p.read_bytes() for p in self.result.iterdir() if p.name != 'report.ready.json'}
        substituted['command-1.log'] = b'other bytes'
        with patch('wb_diag.native.script') as reader:
            reader.return_value.verified_files.return_value = substituted
            with self.assertRaisesRegex(DiagnosticError, 'source-changed'):
                query.load(self.result)

    def test_duplicate_keys_traversal_and_links(self):
        native_fixture(self.result)
        marker = self.result / 'report.ready.json'
        marker.write_text('{"files":[],"files":[],"schemaVersion":1}')
        self.cli('summary', self.result, fail=True)
        write(marker, dict(schemaVersion=1, files=[dict(path='../' + PRIVATE)]))
        self.cli('summary', self.result, fail=True)
        self.state.symlink_to(self.result / 'report.json')
        self.cli('summary', self.state, fail=True)

    def test_inconsistent_verdict_and_types(self):
        native_fixture(self.result, passed=False)
        path = self.result / 'report.json'
        r = json.loads(path.read_bytes())
        r['passed'] = True
        write(path, r)
        seal(self.result)
        self.cli('summary', self.result, fail=True)
        r['commands'][0]['exitCode'] = False
        write(path, r)
        seal(self.result)
        self.cli('summary', self.result, fail=True)

    def test_focus_reads_once_and_does_not_replace_the_initial_diagnosis(self):
        native_fixture(self.result, count=3)
        raw = self.cli('triage', self.result)
        self.assertNotIn('focus', raw)
        with patch.object(query, 'load', wraps=query.load) as load:
            result = self.cli('triage', self.result, '--focus', '--snapshot', raw['snapshot'])
            load.assert_called_once()
        self.assertLessEqual(len(encode(result)) + 1, 3072)
        # All commands have warnings. Do not switch to timings on passed=True alone.
        self.assertEqual(result.pop('focus'), dict(kind='phase-signals', phase='command-0',
                                                   levels={'warning': 1}, actors={'cargo': 1}))
        self.assertEqual(result, raw)
        for path in self.result.glob('command-*.jsonl'):
            path.write_text('')
        seal(self.result)
        self.cli('triage', self.result, '--focus', '--snapshot', raw['snapshot'], fail=True)
        self.assertEqual(self.cli('triage', self.result, '--focus')['focus'],
                         dict(kind='command-time', phase='command-2', elapsedMs=2000,
                              sumElapsedMs=3000, timedCommands=3))

    def test_automatic_triage_prioritizes_signal_and_rejects_stale_followup(self):
        native_fixture(self.result, count=3)
        with patch.object(wb.build_review, 'rank_pairs', side_effect=AssertionError):
            result = self.cli('triage', self.result, '--auto')
        self.assertEqual(result['next']['reason'], 'phase-signals')
        self.assertEqual(self.follow(self.result, result)['matched'], 2)
        for path in self.result.glob('command-*.jsonl'):
            path.write_text('')
        seal(self.result)
        self.assertEqual(self.follow(self.result, result, fail=True)['error'], 'source-changed')
        quiet = self.cli('triage', self.result, '--auto')
        self.assertEqual(quiet['cargo']['commandsWithArtifacts'], 0)
        self.assertEqual(self.follow(self.result, quiet)['events'][0]['phase'], 'command-2')

    def test_automatic_triage_reuses_verified_files_and_checks_hidden_commands(self):
        report = self.cargo_fixture()
        with patch.object(query, 'verified', wraps=query.verified) as verify:
            result = self.cli('triage', self.result, '--auto')
            verify.assert_called_once()
        self.assertEqual(result['next']['reason'], 'repeated-build')
        self.assertEqual(result['cargo']['firstTargets'], ['runtime'])
        self.assertEqual(self.follow(self.result, result)['rebuiltInBoth'], 1)
        report['commands'][-1]['freshArtifacts'] = 5
        write(self.result / 'report.json', report)
        seal(self.result)
        self.assertEqual(self.cli('triage', self.result, '--auto', fail=True)['error'],
                         'artifact-evidence-mismatch')

    def test_lost_start_is_an_intent(self):
        state = state_fixture()
        state['tasks'].append(dict(action='Start', issuedAt=1, taskId=None, request=PRIVATE))
        write(self.state, state)
        before = self.state.read_bytes()
        r = self.cli('summary', self.state)
        self.assertEqual((r['startIntents'], r['missingTaskIds']), (1, 1))
        view = self.cli('triage', self.state, '--update-id', state['updateId'])
        self.assertTrue(view['facts']['unconfirmedStart'])
        auto = self.cli('triage', self.state, '--auto', '--update-id', state['updateId'])
        self.assertTrue(self.follow(self.state, auto)['matched'])
        focused = self.cli('triage', self.state, '--focus', '--update-id', state['updateId'])
        self.assertEqual(focused.pop('focus')['kind'], 'checkpoint')
        self.assertEqual(focused, view)
        self.cli('triage', self.state, '--focus', '--update-id', str(uuid.uuid4()), fail=True)
        self.assertEqual(view['gaps'], {'acceptance-unknown': 1})
        self.cli('triage', self.state, '--update-id', str(uuid.uuid4()), fail=True)
        self.assertEqual(self.cli('events', self.state, '--level', 'warning')['matched'], 1)
        self.assertEqual(before, self.state.read_bytes())
        self.assertEqual(list(self.root.iterdir()), [self.state])
        state['tasks'] *= 2
        write(self.state, state)
        self.cli('summary', self.state, fail=True)

    def test_unproved_commit_and_first_error(self):
        state = state_fixture()
        state.update(phase='succeeded', lastObservationError=PRIVATE,
                     firstInspection=dict(updateId=state['updateId'], reason='Bootstrap Store busy ' + PRIVATE),
                     lastProbe=dict(journalObservation=dict(update=dict(phase='committed', revision=17))))
        write(self.state, state)
        r = self.cli('summary', self.state)
        self.assertEqual((r['phase'], r['rootPhase']), ('needs-inspection', 'committed'))
        self.assertNotEqual(r['cycleCompleted'], True)
        self.assertEqual(r['firstInspectionCode'], 'bootstrap-store-busy')
        self.cli('events', self.state, '--update-id', str(uuid.uuid4()), fail=True)

    def test_task_submission_binding_and_sequence(self):
        state = state_fixture()
        task_id = str(uuid.uuid4())
        ctx = state['runnerContext']
        task = dict(taskId=task_id, submission=dict(data=PRIVATE),
                    events=[dict(sequence=1, occurredAtMs=1000, status='failed', summary=PRIVATE)])
        state['tasks'] = [dict(action='Probe', taskId=task_id, issuedAt=1,
                               request=dict(requestContractVersion=2, context=ctx,
                                            request=dict(method='submit', request=task['submission'])),
                               acceptance=dict(context=ctx, outcome='responded', response=dict(kind='task', task=task)))]
        write(self.state, state)
        r = self.cli('events', self.state, '--actor', 'worker', '--task-id', task_id, '--status', 'failed')
        self.assertEqual(r['events'][0]['sequence'], 1)
        state['runnerContext'] = dict(instanceId='other', journalIncarnation='test')
        write(self.state, state)
        self.cli('summary', self.state, fail=True)
        state['runnerContext'] = ctx
        task['events'] *= 2
        write(self.state, state)
        self.cli('summary', self.state, fail=True)
        task['events'].pop()
        task['submission'] = {}
        write(self.state, state)
        self.cli('summary', self.state, fail=True)

    def test_delta_compacts_quiet_operator_only_and_never_echoes_baseline(self):
        state = state_fixture()
        write(self.state, state)
        before = self.cli('summary', self.state)
        quiet = self.delta(self.state, before)
        self.assertEqual(quiet, dict(observation='unchanged', live=False, source='operator', delta={}))
        self.cli('watch', self.state, '--delta', '--seconds', 0, fail=True)
        self.delta(self.state, quiet, fail=True)
        self.delta(self.state, before | dict(attempt='0'*64), fail=True)
        self.assertNotIn('delta', self.delta(self.state, before | {PRIVATE: PRIVATE}))
        state['lastProbeAt'] = 5
        write(self.state, state)
        result = self.delta(self.state, before)
        self.assertIn('snapshot', result['delta'])
        self.assertEqual(before | result['delta'], self.cli('summary', self.state))
        state['phase'] = 'indeterminate'
        write(self.state, state)
        changed = self.delta(self.state, before)
        self.assertEqual(changed['observation'], 'changed')
        self.assertIn('phase', changed['changedFields'])
        self.assertNotIn('delta', changed)

    def test_watch_ignores_poll_time_and_rejects_rebinding(self):
        state = state_fixture()
        write(self.state, state)
        token = self.cli('summary', self.state)['changeToken']
        state['lastProbeAt'] = 5
        write(self.state, state)
        args = ['watch', self.state, '--seconds', '0', '--after', token]
        self.assertEqual(self.cli(*args)['observation'], 'unchanged')
        state['phase'] = 'indeterminate'
        write(self.state, state)
        self.assertEqual(self.cli(*args)['observation'], 'changed')
        state['updateId'] = str(uuid.uuid4())
        write(self.state, state)
        self.cli(*args, fail=True)
        write(self.state, state_fixture() | {'createdAt': 2})
        self.cli(*args, fail=True)

    def test_watch_from_summary_flags_revision_regression_without_renewal(self):
        state = state_fixture()
        root = dict(phase='committed', revision=17, updateId=state['updateId'])
        state.update(lastProbe=dict(journalObservation=dict(update=root)))
        write(self.state, state)
        before = self.cli('summary', self.state)
        root['revision'] = 16
        write(self.state, state)
        with patch('sys.stdin') as stream:
            stream.buffer.read.return_value = encode(before).encode()
            result = self.cli('watch', self.state, '--seconds', '0', '--from-summary')
            self.assertEqual(result['changedFields'], ['revision'])
            self.assertTrue(result['revisionRegressed'])
            stream.buffer.read.return_value = b'null'
            self.cli('watch', self.state, '--seconds', '0', '--from-summary', fail=True)
        before['updateId'] = str(uuid.uuid4())
        with self.assertRaises(DiagnosticError):
            query.watch(self.state, None, 0, before)

    def test_watch_observes_atomic_replace_and_loss(self):
        state = state_fixture()
        write(self.state, state)
        def advance(_):
            temp = self.state.with_suffix('.tmp')
            write(temp, state | {'phase': 'needs-inspection'})
            temp.replace(self.state)
        with patch('time.sleep', side_effect=advance):
            self.assertEqual(query.watch(self.state, None, 1)['observation'], 'changed')
        with patch('time.sleep', side_effect=lambda _: self.state.unlink()):
            with self.assertRaises(FileNotFoundError):
                query.watch(self.state, None, 1)

    def test_failure_without_id_has_no_fabricated_clock(self):
        path = self.root / 'bootstrap-failure.json'
        trace = dict(phase='publish_spawned', outcome='failed', processWideCounters=True,
                     final=dict(elapsedMs=1647, processHashBytesDelta=347813838, processHashCallsDelta=36))
        failure = dict(authorityEvidence=False, phase='original_attempt', startAttempted=True,
                       diagnostics=dict(authorityEvidence=False, processWideCounters=True,
                                        phases={'publish_spawned': trace}))
        write(path, failure)
        args = ['events', path, '--actor', 'worker', '--phase', 'publish_spawned', '--level', 'error']
        r = self.cli(*args)
        self.assertEqual(r['events'][0]['elapsedMs'], 1647)
        view = self.cli('triage', path)
        self.assertEqual(view['signal']['phase'], 'publish_spawned')
        self.assertIsNone(view['updateId'])
        self.assertFalse(view['authorityEvidence'])
        self.assertIsNone(r['updateId'])
        self.cli(*args, '--update-id', str(uuid.uuid4()), fail=True)
        self.assertEqual(self.cli(*args, '--since', '2026-01-01T00:00:00Z')['excludedUnknownTime'], 1)
        failure['diagnostics'] = trace | dict(phase='admission')
        write(path, failure)
        self.assertEqual(self.cli('summary', path)['phaseCount'], 1)

    def test_handoff_is_never_authority(self):
        path = self.root / 'bootstrap-handoff.json'
        row = dict(schemaVersion=1, updateId=str(uuid.uuid4()), launchId=str(uuid.uuid4()),
                   authorityEvidence=False, diagnostics=dict(authorityEvidence=False,
                   processWideCounters=True, phases=dict(start=dict(phase='start_preflight_and_exchange',
                   outcome='ok', final=dict(elapsedMs=5, processHashBytesDelta=0, processHashCallsDelta=0)))))
        write(path, row)
        self.assertFalse(self.cli('summary', path, '--update-id', row['updateId'])['authorityEvidence'])
        write(path, row | {'authorityEvidence': True})
        with self.assertRaises(DiagnosticError):
            query.load(path)


    def test_store_samples_bind_to_handoff_phases_without_changing_outcome(self):
        path = self.root / 'bootstrap-handoff.json'
        sample = dict(waitMs=0, heldMs=42, released=True, operationEntered=True)
        phases = {name: dict(phase=name, outcome='ok', final=dict(
            elapsedMs=20, processHashBytesDelta=0, processHashCallsDelta=0))
                  for name in ('admission', 'publish_spawned')}
        diagnostics = dict(authorityEvidence=False, processWideCounters=True, phases=phases)
        row = dict(schemaVersion=1, updateId=str(uuid.uuid4()), launchId=str(uuid.uuid4()),
                   authorityEvidence=False, diagnostics=diagnostics)
        write(path, row)
        self.assertNotIn('storeWaitMs', self.cli('events', path)['events'][0])
        diagnostics['storeTimings'] = {'admission': sample, 'publish_spawned': sample | {'waitMs': 7}}
        write(path, row)
        auto = self.cli('triage', path, '--auto')
        self.assertEqual(auto['focus']['storeHeldMs'], 42)
        self.assertEqual(self.follow(path, auto)['events'][0]['phase'], auto['focus']['phase'])
        events = self.cli('events', path)['events']
        self.assertEqual({e['phase']: e['storeWaitMs'] for e in events}, {'admission': 0, 'publish_spawned': 7})
        self.assertTrue(all(e['storeHeldMs'] == 42 and e['storeOperationEntered']
                            and e['status'] == 'ok' for e in events))
        for invalid in ({'start': sample}, {'admission': sample | {'released': False}},
                        {'admission': sample | {'waitMs': True}}, {'admission': sample | {'heldMs': -1}}):
            diagnostics['storeTimings'] = invalid
            write(path, row)
            with self.assertRaises(DiagnosticError):
                query.load(path)

    def test_actual_failure_requires_matching_libtest_result(self):
        native_fixture(self.result, passed=False)
        path = self.result / 'report.json'
        report = json.loads(path.read_bytes())
        c = report['commands'][0]
        c['elapsedMs'] = 1500
        c['testArrival'] = dict(startedMs=0, results=[dict(name='area::case', outcome='FAILED', atMs=1400)])
        write(path, report)
        log = self.result / c['stdout']
        log.write_text('running 1 test\ntest area::case ... FAILED\n')
        seal(self.result)
        args = ['events', self.result, '--actor', 'libtest']
        row = self.cli(*args)['events'][0]
        self.assertEqual((row['test'], row['status']), ('area::case', 'failed'))
        diagnosis = self.cli('triage', self.result)
        self.assertEqual(diagnosis['signal']['test'], 'area::case')
        auto = self.cli('triage', self.result, '--auto')
        self.assertEqual(auto['signal'], diagnosis['signal'])
        self.assertNotIn('cargo', auto)
        self.assertEqual(auto['next']['reason'], 'phase-signals')
        self.assertGreaterEqual(self.follow(self.result, auto)['matched'], 2)
        self.assertEqual(diagnosis['commandResult']['exitCode'], 1)
        self.cli('triage', self.result, '--snapshot', 'bad', fail=True)
        log.write_text('running 1 test\ntest different ... FAILED\n')
        seal(self.result)
        r = self.cli(*args, '--level', 'error')
        self.assertEqual((r['matched'], r['unknownLevelInScope']), (0, 1))
        diagnosis = self.cli('triage', self.result)
        self.assertEqual(diagnosis['signal']['actor'], 'runner')
        self.assertEqual(diagnosis['gaps']['incomplete-arrivals'], 1)

    def test_named_windows_outcomes_require_matching_stdout_and_original_result(self):
        native_fixture(self.result)
        path = self.result / 'report.json'
        report = json.loads(path.read_bytes())
        command = report['commands'][1]
        command['testArrival'] = dict(startedMs=1, results=[
            dict(name='area::one', outcome='ok', atMs=10),
            dict(name='area::two', outcome='ignored', atMs=11)])
        write(path, report)
        log = self.result / command['stdout']
        log.write_text('running 2 tests\ntest area::one ... ok\ntest area::two ... ignored, ' + PRIVATE + '\n')
        seal(self.result)
        args = ['events', self.result, '--actor', 'libtest', '--limit', 1]
        self.assertEqual(self.cli(*args)['matched'], 0)
        first = self.cli(*args, '--test-prefix', 'area::')
        self.assertEqual((first['matched'], first['events'][0]['status']), (2, 'ok'))
        self.cli(*args, '--test-prefix', 'a', '--cursor', first['nextCursor'], fail=True)
        second = self.cli(*args, '--test-prefix', 'area::', '--cursor', first['nextCursor'])
        self.assertEqual(second['events'][0]['status'], 'ignored')
        self.cli('events', '@saved', '--test-prefix', 'area::', fail=True)
        log.write_text('running 2 tests\ntest area::one ... ok\n')
        seal(self.result)
        broken = self.cli(*args, '--test-prefix', 'area::')
        self.assertEqual((broken['matched'], broken['incompleteArrivals']), (0, 1))

    def test_cost_rejects_duplicates_and_changed_selection(self):
        other = self.root / 'other' / 'result'
        other.parent.mkdir()
        native_fixture(self.result)
        self.cli('cost', self.result, self.result, fail=True)
        native_fixture(other, count=4)
        self.cli('cost', self.result, other, fail=True)

    def test_baseline_separates_samples_and_ranks_both_directions(self):
        runs = []
        for i, durations in enumerate([(0, 900, 2400), (0, 1100, 2200), (0, 1200, 1600)]):
            directory = self.root / str(i) / 'result'
            directory.parent.mkdir()
            native_fixture(directory)
            path = directory / 'report.json'
            report = json.loads(path.read_bytes())
            for row, duration in zip(report['commands'], durations):
                row['elapsedMs'] = duration
            (directory / 'command-2.log').write_text(f'Finished test profile in {1 - 0.1 * i}s')
            write(path, report)
            seal(directory)
            runs.append(directory)
        args = ('cost', '--baseline', runs[0], '--baseline', runs[1])
        r = self.cli(*args, runs[2], '--limit', 2)
        self.assertEqual((r['baselineSamples'], r['currentSamples']), (2, 1))
        self.assertEqual(r['commandWindow'], dict(baselineMs=2300, currentMs=1600, deltaMs=-700))
        self.assertEqual([c['deltaMs'] for c in r['costs']], [-700, 200])
        self.assertIsNone(r['costs'][0]['testBody'])
        self.assertEqual(r['costs'][0]['cargoReported'], dict(baselineMs=950, currentMs=800, deltaMs=-150))
        self.assertIsNone(r['costs'][1]['cargoReported'])
        self.assertFalse(r['sameSourceAndCacheVerified'])
        self.cli(*args, runs[0], fail=True)
        self.cli(*args, *([runs[2]] * 31), fail=True)
        native_fixture(self.result, count=4)
        self.cli(*args, self.result, fail=True)

    def test_slowdown_requires_both_thresholds_and_distinguishes_peaks(self):
        thresholds = (100, 20)
        self.assertIsNone(cost.slowdown([100, 199], 1, thresholds))
        self.assertIsNone(cost.slowdown([1000, 1199], 1, thresholds))
        self.assertIsNone(cost.slowdown([2000, 1000], 1, thresholds))
        self.assertEqual(cost.slowdown([0, 100], 1, thresholds)['signal'], 'median')
        self.assertEqual(cost.slowdown([499, 501, 590, 610], 2, thresholds)['signal'], 'median')
        self.assertEqual(cost.slowdown([400, 500, 600, 420, 900, 410], 3, thresholds),
                         dict(signal='peak-only', hits=1, baselineMaxMs=600, currentMaxMs=900, peakSample=2))

    def test_scan_preserves_command_identity_and_counts_before_limiting(self):
        def sample(i, a, b):
            return dict(window=None, rows={name: dict(elapsedMs=elapsed, cargoReportedBuildMs=0,
                        testBodyMs=None) for name, elapsed in [('a', a), ('b', b)]},
                        arrivals={'a': {'same': a, 'missing': 200} if i < 5 else {'same': a},
                                  'b': {'same': b}})
        runs = [sample(i, a, b) for i, (a, b) in enumerate(
            [(1000, 1000)] * 3 + [(1200, 800), (1400, 4000), (1250, 700)])]
        for i, run in enumerate(runs):
            run['rows']['b'].update(cargoReportedBuildMs=i * 10, testBodyMs=100 - i)
        result = cost.differences(runs, 3, None, 1, False, None, (200, 20), 100)
        self.assertIsNone(result['commandWindow'])
        self.assertFalse(result['slowdowns']['smallSample'])
        self.assertEqual(result['slowdowns']['commands'], dict(checked=2, median=1, peakOnly=1))
        self.assertEqual(result['slowdowns']['intervals'], result['slowdowns']['commands'])
        self.assertEqual(result['incompleteTests'], 1)
        self.assertEqual([r['command'] for r in result['arrivalIntervals']], ['a'])
        self.assertEqual([r['command'] for r in result['costs']], ['a'])
        del runs[0]['arrivals']['b']
        partial = cost.differences(runs, 3, None, 10, False, None, (200, 20), 100)
        self.assertEqual((partial['missingArrivalSamples'], partial['incompleteTests']), (1, 2))
        self.assertEqual(partial['slowdowns']['intervals']['checked'], 1)
        self.assertEqual(partial['costs'][1]['peakSample'], 2)
        self.assertEqual(partial['costs'][1]['peakCargoMs'], 40)
        self.assertEqual(partial['costs'][1]['peakTestBodyMs'], 96)
        self.assertIsNone(partial['costs'][0]['peakCargoMs'])

    def test_slowdown_invalid_scope_is_rejected_before_read(self):
        args = ['cost', 'current', '--baseline', 'original']
        with patch.object(cost, 'collect') as read:
            for options in (['--slowdowns', 0, 10], ['--slowdowns', 10, -1],
                            ['--slowdowns', 1, 1, '--scan-tests', 0], ['--scan-tests', 2]):
                self.cli(*args, *options, fail=True)
            self.assertEqual(self.cli('cost', 'current', '--slowdowns', 1, 5, fail=True)['error'],
                             'baseline-required')
            read.assert_not_called()

    def cargo_fixture(self):
        native_fixture(self.result, count=5)
        report = json.loads((self.result / 'report.json').read_bytes())
        for i, cmd in enumerate(report['commands']):
            target = dict(name='runtime', kind=['lib'])
            features = ['bundled-sqlite', 'update-validation'] if i < 4 else []
            artifact = dict(reason='compiler-artifact', package_id=PRIVATE, target=target,
                            features=features, profile=dict(test=False), fresh=i == 1,
                            filenames=[PRIVATE + ('a' if i < 3 else 'b')])
            cmd.update(freshArtifacts=int(artifact['fresh']), rebuiltArtifacts=[] if artifact['fresh']
                       else [dict(package=PRIVATE, target='runtime', kind=['lib'])])
            write(self.result / cmd['stdout'], artifact)
        write(self.result / 'report.json', report)
        seal(self.result)
        return report

    def test_build_review_distinguishes_fresh_outputs_and_feature_variants(self):
        self.cargo_fixture()
        args = ['build-review', self.result]
        summary = self.cli(*args)
        self.assertFalse(summary['releaseValidated'])
        self.assertEqual((summary['rebuiltArtifacts'], summary['freshArtifacts']), (4, 1))
        self.assertEqual(summary['items'], [dict(target='runtime', rebuilt=4, fresh=1, configurations=2,
                                                variants=3, rebuildingCommands=4, repeatRebuilds=1)])
        focus = self.cli(*args, '--target', 'runtime', '--snapshot', summary['snapshot'], '--limit', 2)
        self.assertEqual(focus['total'], 3)
        self.assertEqual([x['configuration'] for x in focus['items']], [1, 1])
        self.assertEqual(focus['items'][0]['firstCommands'], ['command-0', 'command-2'])
        self.assertFalse(self.cli(*args, '--target', 'runtime')['items'][2]['updateValidation'])
        self.assertEqual(self.cli(*args, '--target', 'absent')['items'], [])
        self.cli(*args, '--snapshot', 'stale', fail=True)
        self.cli('build-review', '@old-index', fail=True)

    def test_build_pairs_rank_and_reconcile_with_individual_comparisons(self):
        self.cargo_fixture()
        args = ['build-review', self.result]
        scan = self.cli(*args, '--pairs', '--limit', 1)
        self.assertEqual((scan['pairsChecked'], scan['total'], scan['pairsWithRebuilds']), (10, 8, 1))
        self.assertEqual(scan['items'], [dict(left='command-0', right='command-2', shared=1,
                                              rebuiltInBoth=1, firstTargets=['runtime'],
                                              changedConfigurations=0, outputsOnly=0)])
        full = self.cli(*args, '--pairs', '--snapshot', scan['snapshot'])
        self.assertEqual([r['right'] for r in full['items']], ['command-2'] + ['command-4'] * 4
                         + ['command-3'] * 3)
        for row in full['items']:
            detail = self.cli(*args, '--compare', row['left'], row['right'], '--snapshot', scan['snapshot'])
            for key in ('shared', 'changedConfigurations', 'outputsOnly', 'rebuiltInBoth'):
                self.assertEqual(row[key], detail[key])
        self.cli(*args, '--pairs', '--snapshot', 'stale', fail=True)

    def test_build_pairs_no_repeats_when_only_freshness_changes(self):
        report = self.cargo_fixture()
        report['commands'] = report['commands'][:2]
        write(self.result / 'report.json', report)
        seal(self.result)
        args = ['build-review', self.result, '--pairs']
        result = self.cli(*args)
        self.assertEqual((result['pairsChecked'], result['total'], result['items']), (1, 0, []))
        report['passed'] = False
        write(self.result / 'report.json', report)
        seal(self.result)
        self.assertEqual(self.cli(*args, fail=True)['error'], 'failed-report-not-comparable')

    def test_build_pairs_verify_unlisted_commands_and_skip_non_cargo(self):
        report = self.cargo_fixture()
        args = ['build-review', self.result, '--pairs', '--limit', 1]
        for cmd in reversed(report['commands'][1:]):
            cmd.update(freshArtifacts=0, rebuiltArtifacts=[])
            (self.result / cmd['stdout']).write_bytes(b'')
            write(self.result / 'report.json', report)
            seal(self.result)
            if cmd['name'] == 'command-4':
                self.assertEqual(self.cli(*args)['pairsChecked'], 6)
        self.assertEqual(self.cli(*args, fail=True)['error'], 'two-cargo-commands-required')
        report = self.cargo_fixture()
        report['commands'][-1]['freshArtifacts'] = 42
        write(self.result / 'report.json', report)
        seal(self.result)
        self.assertEqual(self.cli(*args, fail=True)['error'], 'artifact-evidence-mismatch')

    def test_compare_commands_separates_paths_features_and_rebuilds(self):
        self.cargo_fixture()
        args = ['build-review', self.result, '--compare', 'command-0']
        warm = self.cli(*args, 'command-1')
        self.assertEqual(warm['total'], 0)
        self.assertEqual(warm['sharedVariants'], dict(freshBoth=0, rebuiltLeft=1, rebuiltRight=0, rebuiltBoth=0))
        cold = self.cli('build-review', self.result, '--compare', 'command-1', 'command-0')
        self.assertEqual(cold['sharedVariants']['rebuiltRight'], 1)
        same = self.cli(*args, 'command-2')
        self.assertEqual(same['items'], [dict(target='runtime', repeatedVariants=1)])
        self.assertFalse(same['causeVerified'])
        outputs = self.cli(*args, 'command-3', '--snapshot', same['snapshot'])
        self.assertEqual(outputs['items'], [dict(target='runtime', outputsOnly=True)])
        changed = self.cli(*args, 'command-4')
        self.assertEqual(changed['changedConfigurations'], 1)
        self.assertEqual(changed['items'][0]['update-validation'], [True, False])
        reverse = self.cli('build-review', self.result, '--compare', 'command-4', 'command-0')
        self.assertEqual(reverse['items'][0]['bundled-sqlite'], [False, True])

    def test_compare_commands_does_not_merge_packages_or_expose_private_flags(self):
        report = self.cargo_fixture()
        path = self.result / 'command-1.jsonl'
        row = json.loads(path.read_bytes())
        extra = row | dict(features=[PRIVATE, 'io-std'])
        path.write_text(''.join(json.dumps(x) + '\n' for x in
                                (row, extra, extra, row | dict(package_id='different'))))
        report['commands'][1]['freshArtifacts'] = 4
        write(self.result / 'report.json', report)
        seal(self.result)
        result = self.cli('build-review', self.result, '--compare', 'command-0', 'command-1')
        self.assertEqual((result['shared'], result['leftOnly'], result['rightOnly']), (1, 0, 1))
        self.assertEqual(result['items'][0]['io-std'], [False, None])
        self.assertTrue(result['items'][0]['featuresChanged'])

    def test_compare_commands_requires_verified_pair(self):
        report = self.cargo_fixture()
        args = ['build-review', self.result, '--compare', 'command-0']
        for bad in ('command-0', 'missing'):
            self.cli(*args, bad, fail=True)
        self.cli(*args, 'command-2', '--snapshot', 'stale', fail=True)
        report['commands'][2]['rebuiltArtifacts'] = []
        write(self.result / 'report.json', report)
        seal(self.result)
        self.assertEqual(self.cli(*args, 'command-2', fail=True)['error'], 'artifact-evidence-mismatch')
        report['passed'] = False
        write(self.result / 'report.json', report)
        seal(self.result)
        self.assertEqual(self.cli(*args, 'command-2', fail=True)['error'], 'failed-report-not-comparable')

    def test_build_phase_groups_identical_artifacts_only_and_keeps_input_order(self):
        report = self.cargo_fixture()
        paths = []
        for i, ms in enumerate((700, 300, 90)):
            path = self.root / str(i) / 'result'
            path.mkdir(parents=True)
            report['commands'][0]['elapsedMs'] = ms
            for cmd in report['commands']:
                for key in ('stdout', 'stderr'):
                    name = cmd[key]
                    (path / name).write_bytes((self.result / name).read_bytes())
            if i == 2:
                # Equal rebuild counts and names, different Cargo features.
                output = path / 'command-0.jsonl'
                write(output, json.loads(output.read_bytes()) | dict(features=['io-std']))
            write(path / 'report.json', report)
            seal(path)
            paths.append(path)
        args = ['build-review', *paths, '--phase', 'command-0']
        result = self.cli(*args)
        self.assertEqual(result['total'], 2)
        first, second = result['items']
        self.assertEqual((first['runIndexes'], first['medianMs']), ([0, 1], 500))
        self.assertEqual((second['runIndexes'], second['medianMs']), ([2], 90))
        self.assertEqual(len(self.cli(*args, '--limit', 1)['items']), 1)
        self.cli('build-review', *paths, fail=True)
        self.cli('build-review', *reversed(paths), '--phase', 'command-0',
                 '--snapshot', result['snapshot'], fail=True)
        self.cli('build-review', paths[0], paths[0], '--phase', 'command-0', fail=True)
        report['commands'][0]['arguments'].append('changed')
        write(paths[2] / 'report.json', report)
        seal(paths[2])
        self.assertEqual(self.cli(*args, fail=True)['error'], 'different-command-selections')

    def test_build_review_checks_all_streams_before_filtering(self):
        native_fixture(self.result)
        args = ['build-review', self.result, '--target', 'absent']
        self.assertEqual(self.cli(*args, fail=True)['error'], 'cargo-artifacts-required')
        for field, invalid in [('freshArtifacts', 1), ('rebuiltArtifacts', []), ('stdout', 'command-0.jsonl')]:
            with self.subTest(field=field):
                report = self.cargo_fixture()
                report['commands'][2][field] = invalid
                write(self.result / 'report.json', report)
                seal(self.result)
                self.cli(*args, fail=True)
        self.cargo_fixture()
        path = self.result / 'command-2.jsonl'
        write(path, json.loads(path.read_bytes()) | dict(fresh=0))
        seal(self.result)
        self.assertEqual(self.cli(*args, fail=True)['error'], 'invalid-cargo-artifact')

    def test_overlap_counts_three_way_intersections_once_and_keeps_gaps(self):
        spans = dict(a=(10, 30), b=(12, 18), c=(15, 25), d=(30, 35), e=(45, 47), zero=(13, 13))
        self.assertEqual(cost.overlap_stats(spans, 'a'),
                         dict(windowMs=37, coveredMs=27, gapMs=10, peakCommands=3, parallelMs=13,
                              focusSoloMs=7, focusSharedMs=13))
        self.assertEqual(cost.overlap_stats(spans, 'b')['focusSoloMs'], 0)
        self.assertEqual(cost.overlap_stats(spans, 'zero')['focusSharedMs'], 0)
        self.assertNotIn('focusSharedMs', cost.overlap_stats(spans, None))

    def test_overlap_refuses_unavailable_or_inconsistent_clock(self):
        native_fixture(self.result)
        view, sample = cost.collect(self.result)
        sample['window'] += 1
        with self.assertRaisesRegex(DiagnosticError, 'inconsistent-command-clock'):
            cost.command_spans(view, sample)
        path = self.result / 'report.json'
        report = json.loads(path.read_bytes())
        del report['commands'][0]['startedAt']
        write(path, report)
        seal(self.result)
        self.assertIsNone(self.cli('cost', self.result)['medianCommandWindowMs'])
        failed = self.cli('cost', self.result, '--overlap', fail=True)
        self.assertEqual(failed['error'], 'command-clock-required')

    def test_auto_focus_uses_current_totals_once_and_keeps_manual_result(self):
        native_fixture(self.result)
        other = self.root / 'other' / 'result'
        other.parent.mkdir()
        native_fixture(other)
        path = other / 'report.json'
        report = json.loads(path.read_bytes())
        for row, duration in zip(report['commands'], (3, 3, 1)):
            row['elapsedMs'] = duration
        write(path, report)
        seal(other)
        args = ['cost', other, '--baseline', self.result]
        with patch.object(cost, 'collect', wraps=cost.collect) as read:
            result = self.cli(*args, '--top-command')
            self.assertEqual(read.call_count, 2)
        self.assertEqual(result.pop('focusSelection'), dict(command='command-0',
                         by='current-sum-elapsed-ms', tied=2))
        self.assertEqual(result, self.cli(*args, '--focus', 'command-0'))
        overlap = self.cli(*args, '--top-command', '--overlap')['overlap']
        self.assertEqual((overlap['baselineCount'], overlap['focus']), (1, 'command-0'))
        self.assertEqual([s['parallelMs'] for s in overlap['samples']], [1000, 3])
        self.assertEqual([s['focusSharedMs'] for s in overlap['samples']], [0, 3])
        self.cli(*args, '--top-command', '--test-prefix', 'abc', fail=True)
        for row in report['commands']:
            row['elapsedMs'] = 0
        write(path, report)
        seal(other)
        self.assertEqual(self.cli(*args, '--top-command', fail=True)['error'], 'empty-duration')

    def test_cost_separates_window_sum_and_partial_tests(self):
        other = self.root / 'other' / 'result'
        other.parent.mkdir()
        for d, tests in [(self.result, ['stable']), (other, ['new', 'stable'])]:
            native_fixture(d)
            path = d / 'report.json'
            report = json.loads(path.read_bytes())
            command = report['commands'][1]
            command['testArrival'] = dict(startedMs=0, results=[
                dict(atMs=i * 400, name=name, outcome='ok') for i, name in enumerate(tests, 1)])
            (d / command['stdout']).write_text(f'running {len(tests)} tests\n' +
                ''.join(f'test {name} ... ok\n' for name in tests))
            write(path, report)
            seal(d)
        r = self.cli('cost', self.result, other, '--focus', 'command-1')
        self.assertEqual(r['medianCommandWindowMs'], 2000)
        self.assertEqual(r['costs'][0]['commandSumPct'], 33.33)
        self.assertEqual(r['commonTests'], 1)
        self.assertEqual(r['firstIncomplete'], [{'test': 'new', 'samples': 1}])
        self.assertEqual(r['arrivalIntervals'][0]['medianBetweenResultsMs'], 400)
        diff = ('cost', other, '--baseline', self.result, '--focus', 'command-1')
        r = self.cli(*diff)
        self.assertEqual((r['commonTests'], r['incompleteTests']), (1, 1))
        self.assertEqual(r['arrivalIntervals'], [dict(test='stable', baselineMs=400,
                                                      currentMs=400, deltaMs=0)])
        with patch.object(cost, 'collect', wraps=cost.collect) as read:
            scan = self.cli(*diff[:-2], '--slowdowns', 1, 0, '--scan-tests', 1)
            self.assertEqual(read.call_count, 2)
        self.assertEqual((scan['arrivalPhases'], scan['commandsWithoutArrivals']), (1, 2))
        self.assertTrue(scan['slowdowns']['smallSample'])
        self.assertEqual(scan['arrivalIntervals'], [])
        self.assertEqual((scan['commonTests'], scan['incompleteTests']), (1, 1))
        limited = self.cli(*diff, '--test-prefix', 'ne')
        self.assertEqual(limited['costs'], r['costs'])
        self.assertEqual((limited['commonTests'], limited['incompleteTests']), (0, 1))
        self.assertEqual(limited['arrivalIntervals'], [])
        regular = self.cli('cost', self.result, other, '--focus', 'command-1', '--test-prefix', 'sta')
        self.assertEqual(regular['commonTests'], 1)
        self.assertEqual(regular['firstIncomplete'], [])
        self.assertEqual(regular['arrivalIntervals'][0]['medianBetweenResultsMs'], 400)
        self.cli('cost', self.result, '--test-prefix', 'stable', fail=True)
        self.cli(*diff, '--test-prefix', 'st.*', fail=True)
        (other / 'command-1.jsonl').write_text('truncated')
        seal(other)
        r = self.cli('cost', self.result, other, '--focus', 'command-1')
        self.assertEqual(r['arrivalSamples'], 1)
        self.assertEqual(r['arrivalIntervals'], [])
        r = self.cli(*diff)
        self.assertEqual(r['missingArrivalSamples'], 1)
        self.assertEqual(r['arrivalIntervals'], [])


class ObservationTests(CliCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.path = Path(tmp.name) / 'observations.jsonl'
        self.context = self.path.with_name('observation-context.json')
        task = str(uuid.uuid4())
        write(self.context, dict(taskId=task, readOnly=True, originalRunUnchanged=True,
                                requestSha256='c'*64, runInfo=PRIVATE))
        self.row = dict(taskId=task, status='running', terminal=False, atMs=500,
                        outputSequence=2, originalContextMatches=True, workerGeneration=str(uuid.uuid4()),
                        originalWorkerGeneration=None, originalWorkerGenerationMatches=None,
                        outputDrainedAtObservation=True, outputTruncated=False, outputRemovedAtMs=None,
                        exitCode=None, reason=PRIVATE, validationPassed=None, liveAuthorityGranted=False,
                        processOwnershipConfirmed=False)
        self.append()

    def append(self, **changes):
        with self.path.open('ab') as f:
            f.write(encode(self.row | changes).encode() + b'\n')

    def joined_fixture(self):
        root = self.path.parent
        task_id = self.row['taskId']
        state = state_fixture()
        ctx = state['runnerContext']
        submission = dict(command=PRIVATE, protocolVersion=1)
        envelope = dict(requestContractVersion=2, context=ctx, request=dict(method='submit', request=submission))
        accepted = dict(taskId=task_id, submission=submission, status='queued',
                        events=[dict(sequence=1, occurredAtMs=1000, status='queued')])
        reply = dict(requestContractVersion=2, context=ctx, outcome='responded',
                     response=dict(kind='task', task=accepted))
        state['tasks'] = [dict(action='Start', taskId=task_id, request=envelope, acceptance=reply, issuedAt=1)]
        launch = str(uuid.uuid4())
        spec = dict(updateId=state['updateId'], launchId=launch)
        state['lastProbe'] = dict(supervisor=dict(record=dict(spec=spec)))
        phase = dict(phase='admission', outcome='ok',
                     final=dict(elapsedMs=10, processHashBytesDelta=1, processHashCallsDelta=1))
        diagnostics = dict(authorityEvidence=False, processWideCounters=True, phases=dict(admission=phase))
        handoff = dict(**spec, schemaVersion=1, authorityEvidence=False, diagnostics=diagnostics)
        self.operator = root / 'state.json'
        self.handoff = root / 'bootstrap-handoff.json'
        self.acceptance = root / 'acceptance.json'
        self.request = root / 'request.json'
        write(self.operator, state)
        write(self.handoff, handoff)
        write(self.acceptance, reply)
        write(self.request, envelope)
        write(self.context, dict(taskId=task_id, readOnly=True, originalRunUnchanged=True,
                                 acceptanceSha256=digest(self.acceptance.read_bytes()),
                                 requestSha256=digest(self.request.read_bytes()), acceptance=PRIVATE))
        self.link = ['--observations', self.path, '--request', self.request]
        return state, handoff

    def advance_view(self, before, *args, fail=False):
        with patch('sys.stdin') as stream:
            stream.buffer.read.return_value = encode(before).encode()
            delta = self.cli('attempt-view', *args, '--from-view', fail=fail)
        if fail:
            return delta['error']
        after = attempt_delta.apply_delta(before, delta)
        source = args[:args.index('--wait-seconds')] if '--wait-seconds' in args else args
        self.assertEqual(after, self.cli('attempt-view', *source, '--track'))
        return delta, after

    def test_attempt_delta_wait_ignores_heartbeats_without_losing_changes(self):
        self.joined_fixture()
        args = [self.acceptance, *self.link]
        old = self.cli('attempt-view', *args, '--track')
        def append_poll(seconds):
            self.assertLessEqual(wait.call_count, 2)
            self.assertLessEqual(seconds, 0.5)
            if wait.call_count == 1:
                self.append(atMs=600, outputSequence=3)
            else:
                self.append(atMs=700, outputSequence=4, outputTruncated=True)
                self.append(atMs=800, outputSequence=4)
        with patch.object(wb.attempt_view.time, 'sleep', side_effect=append_poll) as wait:
            delta, current = self.advance_view(old, *args, '--wait-seconds', 2)
        self.assertEqual(wait.call_count, 2)
        self.assertEqual(delta['observation'], 'changed')
        self.assertEqual(delta['transitions']['total'], 2)
        self.assertEqual(current['observer']['records'], 4)
        self.append(atMs=900, outputSequence=5)
        with patch.object(wb.attempt_view.time, 'monotonic', side_effect=[0, 2]):
            delta, _ = self.advance_view(current, *args, '--wait-seconds', 2)
        self.assertEqual(delta['observation'], 'timeout')
        self.assertEqual(delta['patch']['observer.outputSequence'], 5)
        self.cli('attempt-view', *args, '--wait-seconds', 2, fail=True)
        self.advance_view(current, *args, '--wait-seconds', 901, fail=True)

    def test_attempt_delta_partial_tail_never_advances_complete_line_position(self):
        self.joined_fixture()
        args = [self.acceptance, *self.link]
        old = self.cli('attempt-view', *args, '--track')
        raw = encode(self.row | dict(atMs=700, outputSequence=3)).encode()
        with self.path.open('ab') as stream:
            stream.write(raw[:12])
        _, partial = self.advance_view(old, *args)
        self.assertEqual(old['position'], partial['position'])
        self.assertTrue(partial['observer']['incompleteTail'])
        with self.path.open('ab') as stream:
            stream.write(raw[12:] + b'\n')
        _, after = self.advance_view(partial, *args)
        self.assertFalse(after['observer']['incompleteTail'])
        self.assertEqual(after['observer']['records'], 2)

    def test_attempt_delta_joins_late_terminal_and_transient_observations(self):
        state, _ = self.joined_fixture()
        start = state['tasks'][0]
        state['tasks'].append(dict(action='Probe', issuedAt=2, taskId=None, request=PRIVATE))
        write(self.operator, state)
        args = [self.operator, '--handoff', self.handoff, *self.link]
        before = self.cli('attempt-view', *args, '--track')
        quiet, _ = self.advance_view(before, *args)
        self.assertEqual(quiet['patch'], {})
        self.assertNotIn('taskEvents', quiet)
        accepted = start['acceptance']['response']['task']
        start['terminal'] = accepted | dict(status='failed', events=accepted['events'] + [
            dict(sequence=2, occurredAtMs=2000, status='running'),
            dict(sequence=3, occurredAtMs=2100, status='failed', summary=PRIVATE)])
        write(self.operator, state)
        self.append(atMs=700, outputTruncated=True)
        self.append(atMs=650, outputSequence=4)
        change, after = self.advance_view(before, *args)
        self.assertEqual(change['taskEvents']['total'], 2)
        self.assertEqual(change['taskEvents']['items'][0]['status'], 'failed')
        self.assertEqual(change['transitions']['total'], 2)
        self.assertIn('clockRegressed', change['transitions']['items'][1]['fields'])
        self.assertEqual(change['patch']['observer.outputSequence'], 4)
        self.assertNotIn('operator.phase', change['patch'])
        with self.assertRaises(DiagnosticError):
            attempt_delta.apply_delta(after, change)
        self.assertEqual(self.advance_view(after, *args)[0]['patch'], {})
        start['terminal']['events'][-1]['status'] = 'succeeded'
        write(self.operator, state)
        self.assertEqual(self.advance_view(after, *args, fail=True), 'task-history-changed')

    def test_attempt_delta_rejects_replacement_and_unrelated_baselines(self):
        state, _ = self.joined_fixture()
        before = self.cli('attempt-view', self.operator, '--track')
        self.assertEqual(self.advance_view(before | dict(extra=PRIVATE), self.operator, fail=True),
                         'invalid-baseline')
        self.assertEqual(self.advance_view(before, self.operator, *self.link, fail=True), 'different-sources')
        for override in (dict(createdAt=3), dict(updateId=str(uuid.uuid4()))):
            write(self.operator, state | override)
            self.assertEqual(self.advance_view(before, self.operator, fail=True), 'different-attempt')
        write(self.operator, state | dict(tasks=[]))
        self.assertEqual(self.advance_view(before, self.operator, fail=True), 'task-history-changed')
        start = state['tasks'][0]
        accepted = start['acceptance']['response']['task']
        start['terminal'] = accepted | dict(events=[dict(sequence=1, status='failed', occurredAtMs=3000)])
        write(self.operator, state)
        self.assertEqual(self.advance_view(before, self.operator, fail=True), 'task-events-rewritten')

    def test_attempt_delta_tracks_separate_intent_acceptance_and_task_id(self):
        state, _ = self.joined_fixture()
        task = state['tasks'][0]
        reply = task.pop('acceptance')
        task_id = task.pop('taskId')
        uid = state.pop('updateId')
        write(self.operator, state)
        old = self.cli('attempt-view', self.operator, '--track')
        task['acceptance'] = reply
        write(self.operator, state)
        delta, old = self.advance_view(old, self.operator)
        self.assertNotIn('taskEvents', delta)
        task['taskId'] = task_id
        state['updateId'] = uid
        write(self.operator, state)
        delta, _ = self.advance_view(old, self.operator)
        self.assertEqual(delta['patch']['updateId'], uid)
        self.assertEqual(delta['taskEvents']['total'], 1)
        self.assertFalse(delta['patch']['operator.unconfirmedStart'])

    def test_attempt_delta_bounds_changes_and_detects_rewritten_observations(self):
        self.joined_fixture()
        args = [self.acceptance, *self.link]
        old = self.cli('attempt-view', *args, '--track')
        for i in range(8):
            self.append(atMs=501+i, outputTruncated=i % 2 == 0)
        self.append(atMs=550, terminal=True, status='failed', exitCode=1)
        delta, after = self.advance_view(old, *args)
        self.assertEqual(delta['transitions']['total'], 9)
        self.assertEqual(len(delta['transitions']['items']), 3)
        self.assertEqual(delta['transitions']['items'][0]['status'], 'failed')
        self.assertEqual(after['observer']['observedStatus'], 'failed')
        self.path.write_bytes(self.path.read_bytes().replace(b'"atMs":500', b'"atMs":499'))
        self.assertEqual(self.advance_view(after, *args, fail=True), 'observation-prefix-changed')

    def test_attempt_view_keeps_stage_task_and_observation_distinct(self):
        self.joined_fixture()
        args = ['attempt-view', self.operator, '--handoff', self.handoff, *self.link]
        r = self.cli(*args)
        self.assertLessEqual(len(encode(r)) + 1, 4096)
        self.assertFalse(r['authorityEvidence'])
        self.assertEqual(r['operator']['phase'], 'waiting')
        self.assertEqual(r['worker']['start']['status'], 'queued')
        self.assertFalse(r['worker']['start']['terminalReceipt'])
        self.assertEqual(r['observer']['observedStatus'], 'running')
        self.assertEqual(r['bootstrap']['phases'][0]['elapsedMs'], 10)
        for name, path in [('operator', self.operator), ('bootstrap', self.handoff), ('observations', self.path)]:
            self.cli('events', path, '--snapshot', r['snapshots'][name])
        self.assertEqual(self.cli(*args, '--snapshot', r['snapshot']), r)
        self.append(atMs=600)
        self.assertEqual(self.cli(*args, '--snapshot', r['snapshot'], fail=True)['error'], 'source-changed')

    def test_attempt_view_requires_both_supervisor_identifiers(self):
        state, handoff = self.joined_fixture()
        args = ['attempt-view', self.operator, '--handoff', self.handoff]
        for key in ('updateId', 'launchId'):
            write(self.handoff, handoff | {key: str(uuid.uuid4())})
            self.cli(*args, fail=True)
        write(self.handoff, handoff)
        del state['lastProbe']
        write(self.operator, state)
        self.cli(*args, fail=True)
        self.cli('attempt-view', self.acceptance, '--handoff', self.handoff, *self.link, fail=True)

    def test_attempt_view_refuses_different_request_task_context_and_receipt(self):
        state, _ = self.joined_fixture()
        args = ['attempt-view', self.acceptance, *self.link]
        self.assertEqual(self.cli(*args)['task']['binding'], 'acceptance-request')
        self.cli('attempt-view', self.operator, '--observations', self.path, fail=True)
        state['tasks'] = []
        write(self.operator, state)
        self.assertEqual(self.cli('attempt-view', self.operator, *self.link, fail=True)['error'], 'unrelated-task')
        self.acceptance.write_bytes(self.acceptance.read_bytes() + b' ')
        self.assertEqual(self.cli(*args, fail=True)['error'], 'observation-binding-mismatch')
        self.joined_fixture()
        envelope = json.loads(self.request.read_bytes())
        envelope['request']['request']['protocolVersion'] = True
        write(self.request, envelope)
        self.assertEqual(self.cli(*args, fail=True)['error'], 'observation-binding-mismatch')
        meta = json.loads(self.context.read_bytes())
        write(self.context, meta | dict(requestSha256=digest(self.request.read_bytes())))
        self.assertEqual(self.cli(*args, fail=True)['error'], 'task-identity-mismatch')
        self.assertEqual(self.cli('attempt-view', self.operator, *self.link, fail=True)['error'],
                         'submission-mismatch')
        self.joined_fixture()
        self.append(originalContextMatches=False)
        self.assertEqual(self.cli(*args, fail=True)['error'], 'observation-context-mismatch')

    def test_automatic_triage_gap_flags_and_regressions_use_real_neighbors(self):
        one = self.cli('triage', self.path, '--auto')
        self.assertIsNone(one['observations']['largestGap'])
        self.append(atMs=450)
        self.append(atMs=510)
        self.append(atMs=570)
        auto = self.cli('triage', self.path, '--auto')
        self.assertEqual(auto['observations']['largestGap'], dict(ms=60, fromLine=2, throughLine=3))
        self.assertEqual(auto['observations']['firstRegressionLine'], 2)
        self.assertEqual(self.follow(self.path, auto)['events'][0]['line'], 2)
        self.append(atMs=500, outputTruncated=True, originalContextMatches=False)
        self.append(atMs=520, outputTruncated=True)
        alert = self.cli('triage', self.path, '--auto')
        self.assertEqual(alert['next']['reason'], 'signal-window')
        self.assertEqual(alert['observations']['flagCounts'], {'output-loss': 2, 'context-mismatch': 1})
        self.assertEqual(alert['observations']['flaggedRecords'], 2)
        self.assertEqual(alert['observations']['clockRegressions'], 2)

    def test_automatic_triage_binds_observation_window(self):
        quiet = self.cli('triage', self.path, '--auto')
        self.assertEqual(self.follow(self.path, quiet)['intervals'], 1)
        self.append(atMs=600, outputTruncated=True)
        self.assertEqual(self.follow(self.path, quiet, fail=True)['error'], 'source-changed')
        alert = self.cli('triage', self.path, '--auto')
        self.assertEqual(alert['next']['reason'], 'signal-window')
        self.assertEqual(self.follow(self.path, alert)['matched'], 2)

    def test_delta_advances_heartbeat_token_but_preserves_transient_and_terminal(self):
        before = self.cli('summary', self.path)
        self.append(atMs=600, outputSequence=3)
        delta = self.delta(self.path, before)['delta']
        self.assertEqual(delta['records'], 2)
        self.assertEqual(delta['outputSequence'], 3)
        updated = before | delta
        self.assertEqual(updated, self.cli('summary', self.path))
        self.append(atMs=700, outputSequence=3, originalContextMatches=False)
        self.append(atMs=800, outputSequence=3)
        changed = self.delta(self.path, updated)
        self.assertEqual(changed['firstChange']['line'], 3)
        self.assertNotIn('delta', changed)
        self.assertEqual(self.delta(self.path, changed)['delta'], {})
        self.append(atMs=900, outputSequence=3, status='failed', terminal=True, exitCode=1)
        terminal = self.delta(self.path, self.cli('summary', self.path))
        self.assertEqual(terminal['observation'], 'terminal')
        self.assertEqual(terminal['exitCode'], 1)

    def test_compact_reconstructs_each_layout_and_binds_continuation(self):
        for i in range(1, 31):
            self.append(atMs=500 + i, outputSequence=i + 2, outputDrainedAtObservation=i % 3 == 0)
        for layout in ([], ['--group'], ['--changed', 'any'], ['--timeline']):
            args = ['events', self.path, *layout]
            raw = self.cli(*args, '--max-bytes', '65536', '--limit', 100)
            self.assertNotIn('common', raw)
            rows = []
            cursor = []
            for _ in range(32):
                page = self.cli(*args, '--compact', '--limit', 8, '--max-bytes', 1536, *cursor)
                self.assertLessEqual(len(encode(page)) + 1, 1536)
                self.assertEqual(page['snapshot'], raw['snapshot'])
                for row in page['events']:
                    self.assertFalse(page['common'].keys() & row.keys())
                    rows.append(page['common'] | row)
                if not page['nextCursor']:
                    break
                self.assertNotIn('afterObservation', page)
                cursor = ['--cursor', page['nextCursor']]
                self.cli(*args, *cursor, fail=True)
            self.assertIsNone(page['nextCursor'])
            self.assertEqual(rows, raw['events'])
            token = page['afterObservation']
            self.cli(*args, '--after-observation', token, fail=True)
            empty = self.cli(*args, '--compact', '--after-observation', token)
            self.assertEqual((empty['common'], empty['events']), ({}, []))

    def test_tail_selects_after_filters_and_cannot_advance_past_skipped_rows(self):
        for i in range(2, 10):
            self.append(atMs=1000 - i, outputSequence=i)
        self.append(atMs=1500, outputSequence=10, status='succeeded', terminal=True, exitCode=0)
        args = ['events', self.path, '--status', 'running', '--compact', '--limit', 2]
        raw = self.cli(*args)
        first = self.cli(*args, '--tail', 3)
        self.assertEqual((first['matched'], first['tail'], first['omittedBefore']), (9, 3, 6))
        self.assertEqual([r['line'] for r in first['events']], [7, 8])
        self.assertNotIn('afterObservation', first)
        cursor = ['--cursor', first['nextCursor']]
        last = self.cli(*args, '--tail', 3, *cursor)
        self.assertEqual(last['events'][0]['line'], 9)
        self.assertIsNone(last['nextCursor'])
        self.assertNotIn('afterObservation', last)
        self.cli(*args, *cursor, fail=True)
        self.cli(*args, '--tail', 4, *cursor, fail=True)
        self.cli(*args, '--tail', 3, '--cursor', raw['nextCursor'], fail=True)
        for option in (['--tail', 0], ['--tail', 101], ['--tail', 1, '--group'],
                       ['--tail', 1, '--count-by', 'actor'], ['--tail', 2, '--after-observation', '0.x']):
            self.cli(*args, *option, fail=True)

    def test_tail_preserves_transition_predecessor_and_whole_intervals(self):
        self.append(atMs=600)
        self.append(atMs=700, status='succeeded', terminal=True, exitCode=0)
        args = ['events', self.path, '--tail', 1]
        change = self.cli(*args, '--changed', 'status')['events'][0]
        self.assertEqual(change['previous']['atMs'], 600)
        timeline = self.cli(*args, '--timeline', '--status', 'running')
        self.assertEqual(timeline['events'][0]['throughLine'], 2)
        self.assertEqual(timeline['events'][0]['fromLine'], 1)
        self.assertEqual((timeline['matched'], timeline['intervals'], timeline['omittedBefore']), (2, 1, 0))
        empty = self.cli(*args, '--status', 'failed')
        self.assertEqual((empty['matched'], empty['omittedBefore'], empty['events']), (0, 0, []))

    def test_compact_distinguishes_absent_null_and_numeric_types(self):
        rows = [dict(a=None, b=[False], c=0, same='я'), dict(b=[0], c=False, same='я')]
        page = query.pack_events(dict(events=[], nextCursor=None), rows, 0, 'x', 2, 1024, compact=True)
        self.assertEqual(page['common'], {'same': 'я'})
        self.assertEqual([encode(page['common'] | r) for r in page['events']],
                         [encode({'same': 'я'} | r) for r in rows])

    def test_event_budget_at_exact_cursor_and_watermark_boundaries(self):
        rows = [{'text': 'я"\\' * 7, 'i': i} for i in range(104)]
        for start in (0, 8, 98):
            for count in (1, 2, 6):
                end = start + count
                expected = dict(events=rows[start:end], nextCursor=f't.{end}' if end < len(rows) else None,
                                afterObservation='104.watermark')
                # The watermark is reserved even when a cursor hides it.
                budget = len(encode(expected).encode()) + 1
                if expected['nextCursor']:
                    del expected['afterObservation']

                def pack(size):
                    envelope = dict(events=[], nextCursor=None, afterObservation='104.watermark')
                    return query.pack_events(envelope, rows, start, 't', 100, size)

                with self.subTest(start=start, count=count):
                    self.assertEqual(pack(budget), expected)
                    if count == 1:
                        with self.assertRaisesRegex(DiagnosticError, 'increase-byte-budget'):
                            pack(budget - 1)
                    else:
                        smaller = pack(budget - 1)
                        self.assertEqual(smaller['events'], rows[start:end-1])
                        self.assertEqual(smaller['nextCursor'], f't.{end-1}')
                        self.assertNotIn('afterObservation', smaller)

    def test_watch_parses_only_new_complete_lines_and_matches_fresh_read(self):
        self.append(atMs=550, outputTruncated=True)
        self.append(atMs=600)
        base = self.path.read_bytes()
        next_row = encode(self.row | dict(atMs=650, outputSequence=3)).encode()
        writes = iter([base + b'{"at', base + next_row, base + next_row + b'\n',
                       base + next_row + b'\n{"partial"'])
        with patch('time.monotonic', side_effect=[0, 0, 1, 2, 3, 4]), patch(
                'time.sleep', side_effect=lambda _: self.path.write_bytes(next(writes))), patch.object(
                    observations, 'parse', wraps=observations.parse) as parse:
            result = self.cli('watch', self.path, '--seconds', 4)
        self.assertEqual(sum(b'"atMs"' in call.args[0] for call in parse.call_args_list), 4)
        self.assertTrue(result['incompleteTail'])
        self.assertEqual(result['flags'], ['output-loss'])
        self.assertEqual(result['records'], 4)
        self.assertEqual(result, dict(observation='unchanged', **self.cli('summary', self.path)))

    def test_running_watch_rejects_modified_history_and_invalid_appends(self):
        first = self.path.read_bytes()
        header = self.context.read_bytes()
        for change in (
                lambda: self.path.write_bytes(first),
                lambda: self.path.write_bytes(first.replace(b'"atMs":500', b'"atMs":501') + first * 2),
                lambda: self.context.write_bytes(header + b' '),
                lambda: self.append(outputSequence=1),
                lambda: self.append(originalWorkerGeneration=self.row['workerGeneration'],
                                    originalWorkerGenerationMatches=True),
                lambda: self.append(liveAuthorityGranted=True),
                lambda: self.path.write_bytes(first * 2 + b'{bad}\n')):
            with self.subTest(change=change):
                self.context.write_bytes(header)
                self.path.write_bytes(first * 2)
                with patch('time.sleep', side_effect=lambda _: change()), patch(
                        'time.monotonic', side_effect=[0, 0, 1]):
                    self.cli('watch', self.path, '--seconds', 1, fail=True)

    def test_running_watch_detects_transient_after_multiple_appends(self):
        generation = str(uuid.uuid4())

        def burst():
            self.append(atMs=610, workerGeneration=generation)
            self.append(atMs=620)
            self.append(atMs=630)

        steps = iter([lambda: self.append(atMs=600), burst])
        with patch('time.sleep', side_effect=lambda _: next(steps)()):
            view = self.cli('watch', self.path)
        self.assertEqual(view['firstChange']['line'], 3)
        self.assertEqual(view['changedFields'], ['workerGeneration', 'flags'])
        self.assertEqual(view['currentFlags'], [])
        self.assertEqual(view['flags'], ['generation-changed'])
        fresh = self.cli('summary', self.path)
        self.assertEqual({k: view[k] for k in fresh}, fresh)

    def test_watch_reports_transient_change_even_when_final_flags_match(self):
        before = self.cli('summary', self.path)
        self.append(atMs=600, outputSequence=3)
        self.append(atMs=700, outputSequence=3, originalContextMatches=False)
        self.append(atMs=800, outputSequence=3)
        with patch('sys.stdin') as stream:
            stream.buffer.read.return_value = encode(before).encode()
            result = self.cli('watch', self.path, '--from-summary', '--seconds', 0)
            stream.buffer.read.return_value = encode(before | dict(taskId=str(uuid.uuid4()))).encode()
            self.cli('watch', self.path, '--from-summary', '--seconds', 0, fail=True)
        self.assertEqual((result['observation'], result['changedFields']), ('changed', ['flags']))
        self.assertEqual(result['firstChange']['line'], 3)
        self.assertEqual(result['firstChange']['flags'], ['context-mismatch'])
        self.assertEqual((result['currentFlags'], result['records']), ([], 4))
        again = self.cli('watch', self.path, '--seconds', 0, '--after', result['changeToken'])
        self.assertEqual(again['observation'], 'unchanged')

    def test_watch_progress_does_not_extend_deadline_or_hide_terminal(self):
        with patch('time.monotonic', side_effect=[0, 0, 1, 2]), patch(
                'time.sleep', side_effect=lambda _: self.append(atMs=600, outputSequence=3)):
            result = self.cli('watch', self.path, '--seconds', 2)
        self.assertEqual((result['observation'], result['records'], result['outputSequence']),
                         ('unchanged', 3, 3))
        self.append(atMs=800, outputSequence=3, status='failed', terminal=True, exitCode=1)
        with patch('time.sleep', side_effect=AssertionError):
            changed = self.cli('watch', self.path, '--after', result['changeToken'])
            self.assertEqual(changed['observation'], 'changed')
            self.assertTrue(changed['terminal'])
            self.assertFalse(changed['liveAuthorityGranted'])
            self.assertEqual(self.cli('watch', self.path)['observation'], 'terminal')

    def test_watch_pins_completed_records_and_context_but_not_partial_tail(self):
        raw = self.path.read_bytes()
        self.path.write_bytes(raw + b'{')
        token = self.cli('summary', self.path)['changeToken']
        args = ('watch', self.path, '--seconds', 0, '--after', token)
        self.path.write_bytes(raw)
        self.append(atMs=400)
        self.assertEqual(self.cli(*args)['changedFields'], ['clockRegressed'])
        self.cli(*args, '--until-report', fail=True)
        self.cli(*args[:-1], 'invalid', fail=True)
        self.path.write_bytes(raw.replace(b'500', b'501', 1))
        self.cli(*args, fail=True)
        self.path.write_bytes(raw)
        self.context.write_bytes(self.context.read_bytes() + b' ')
        self.cli(*args, fail=True)

    def test_first_sample_has_flags_but_is_never_a_transition(self):
        self.path.write_bytes(b'')
        self.append(outputTruncated=True)
        args = ('events', self.path, '--flag', 'output-loss')
        self.assertEqual(self.cli(*args)['matched'], 1)
        result = self.cli(*args, '--changed', 'any')
        self.assertEqual((result['records'], result['matched']), (1, 0))

    def test_changes_compare_immediate_previous_line_outside_filters(self):
        self.append(atMs=600, originalContextMatches=False)
        self.append(atMs=700, originalContextMatches=False)
        self.append(atMs=800)
        args = ('events', self.path, '--changed', 'flags')
        self.assertEqual(self.cli(*args, '--lines', 3, 3)['matched'], 0)
        result = self.cli(*args, '--level', 'info', '--since', '1970-01-01T00:00:00.800Z')
        row, = result['events']
        self.assertEqual(row['line'], 4)
        self.assertEqual(row['previous'], dict(atMs=700, flags=['context-mismatch']))
        self.assertEqual(row['flags'], [])
        self.assertEqual(self.cli(*args, '--flag', 'context-mismatch')['matched'], 1)
        self.assertEqual(self.cli(*args, '--flag', 'output-loss')['matched'], 0)

    def test_changes_cross_watermark_and_agree_with_watch(self):
        self.append(atMs=600, outputSequence=3)
        args = ('events', self.path, '--changed', 'any')
        before = self.cli(*args)
        self.assertEqual(before['events'], [])
        token = self.cli('summary', self.path)['changeToken']
        self.append(atMs=550, outputSequence=3, outputDrainedAtObservation=False)
        self.append(atMs=700, outputSequence=4, status='failed', terminal=True, exitCode=1)
        tail = ('--after-observation', before['afterObservation'])
        first = self.cli(*args, *tail, '--limit', 1)
        self.assertEqual(first['matched'], 2)
        self.assertNotIn('afterObservation', first)
        row, = first['events']
        self.assertEqual(row['previous'], dict(atMs=600, drained=True))
        watched = self.cli('watch', self.path, '--after', token, '--seconds', 0)
        self.assertEqual(row['changedFields'], watched['changedFields'])
        self.assertEqual(row['changedFields'], ['drained', 'clockRegressed'])
        cursor = ('--cursor', first['nextCursor'])
        self.cli(*args, *tail, '--flag', 'output-loss', fail=True)
        self.cli('events', self.path, '--changed', 'drained', *tail, fail=True)
        self.cli(*args, *cursor, fail=True)
        last, = self.cli(*args, *tail, *cursor)['events']
        self.assertEqual(last['previous']['status'], 'running')
        self.assertEqual(last['status'], 'failed')

    def test_flags_and_changes_are_disjunctions_within_each_field(self):
        self.append(atMs=600, outputTruncated=True)
        self.append(atMs=700, workerGeneration=str(uuid.uuid4()))
        args = ('events', self.path, '--flag', 'output-loss', '--flag', 'generation-changed')
        self.assertEqual(self.cli(*args, '--timeline')['intervals'], 2)
        changes = ('--changed', 'status', '--changed', 'workerGeneration')
        row, = self.cli(*args, *changes)['events']
        self.assertEqual(row['previous']['workerGeneration'], self.row['workerGeneration'])
        self.assertEqual(row['previous']['flags'], ['output-loss'])
        self.assertEqual(self.cli(*args, '--group')['groups'], 2)
        page = self.cli(*args, '--limit', 1)
        self.cli(*args[:-2], '--cursor', page['nextCursor'], fail=True)

    def test_timeline_separates_repeated_states_across_filter_gaps_and_clock_changes(self):
        self.append(atMs=650)
        self.append(atMs=1100)
        self.append(atMs=1150, outputTruncated=True)
        self.append(atMs=1200)
        self.append(atMs=1199)
        self.append(atMs=1300, outputSequence=3)
        args = ('events', self.path, '--timeline')
        r = self.cli(*args, '--level', 'info')
        self.assertEqual((r['matched'], r['intervals']), (6, 4))
        self.assertEqual([(e['fromLine'], e['throughLine']) for e in r['events']],
                         [(1, 3), (5, 5), (6, 6), (7, 7)])
        self.assertEqual(r['events'][0]['maxGapMs'], 450)
        self.assertNotIn('gapBeforeMs', r['events'][1])
        self.assertTrue(r['events'][2]['clockRegressed'])
        self.assertEqual(r['events'][3]['gapBeforeMs'], 101)
        selected = self.cli(*args, '--lines', 2, 4)
        self.assertEqual(selected['events'][0]['count'], 2)
        self.assertEqual(selected['events'][1]['flags'], ['output-loss'])
        raw = self.cli('events', self.path, '--lines', 4, 4, '--snapshot', r['snapshot'])
        self.assertEqual([e['line'] for e in raw['events']], [4])
        self.cli(*args, '--lines', 0, 1, fail=True)
        self.cli(*args, '--lines', 2, 1, fail=True)

    def test_timeline_tracks_generation_and_drain_even_without_status_change(self):
        self.append(atMs=550, outputDrainedAtObservation=False)
        self.append(atMs=600, workerGeneration=str(uuid.uuid4()))
        self.append(atMs=650, workerGeneration=str(uuid.uuid4()))
        r = self.cli('events', self.path, '--timeline')
        self.assertEqual(r['intervals'], 4)
        self.assertFalse(r['events'][1]['drained'])
        self.assertNotEqual(r['events'][2]['workerGeneration'], r['events'][3]['workerGeneration'])
        self.assertEqual(r['events'][3]['flags'], ['generation-changed'])

    def test_timeline_continuation_binds_mode_and_line_range(self):
        self.append(atMs=600, outputSequence=3)
        args = ('events', self.path, '--timeline', '--lines', 1, 20)
        first = self.cli(*args, '--limit', 1, '--max-bytes', 1024)
        self.assertNotIn('afterObservation', first)
        cursor = first['nextCursor']
        self.cli('events', self.path, '--lines', 1, 20, '--cursor', cursor, fail=True)
        self.cli('events', self.path, '--timeline', '--cursor', cursor, fail=True)
        second = self.cli(*args, '--cursor', cursor)
        self.append(atMs=400, outputSequence=3)
        token = ('--after-observation', second['afterObservation'])
        self.cli('events', self.path, '--timeline', *token, fail=True)
        row, = self.cli(*args, *token)['events']
        self.assertEqual(row['fromLine'], 3)
        self.assertTrue(row['clockRegressed'])

    def test_focus_uses_last_status_boundary_and_reports_clock_regression(self):
        first = self.cli('triage', self.path, '--focus')['focus']
        self.assertIsNone(first['previous'])
        self.append(atMs=700, outputSequence=5)
        self.append(atMs=600, status='failed', terminal=True, exitCode=1, outputSequence=6)
        with self.path.open('ab') as f:
            f.write(b'{')
        result = self.cli('triage', self.path, '--focus')
        self.assertTrue(result['incompleteTail'])
        detail = result['focus']
        self.assertEqual(detail['kind'], 'last-status')
        self.assertEqual(detail['previous'], dict(line=2, atMs=700, status='running', outputSequence=5))
        self.assertEqual(detail['first'], dict(line=3, atMs=600, status='failed', outputSequence=6))
        self.assertTrue(detail['clockRegressed'])
        self.assertFalse(result['liveAuthorityGranted'])

    def test_triage_collapses_duplicate_samples_and_keeps_flags(self):
        for _ in range(60):
            self.append()
        self.append(status='failed', terminal=True, exitCode=2, outputTruncated=True)
        with self.path.open('ab') as stream:
            stream.write(b'{"incomplete"')
        result = self.cli('triage', self.path)
        self.assertTrue(result['incompleteTail'])
        self.assertEqual(result['signal']['exitCode'], 2)
        self.assertEqual(result['facts']['flags'], ['output-loss'])
        self.assertEqual(result['recentStates'], [[1, 'running'], [62, 'failed']])
        self.assertEqual(result['adjacentStates'][0]['status'], 'running')
        self.assertLessEqual(len(encode(result)) + 1, 2048)

    def test_append_after_empty_filter_rejects_rewritten_prefix_and_scope(self):
        args = ['events', self.path, '--level', 'error']
        first = self.cli(*args)
        self.assertEqual(first['matched'], 0)
        self.append(atMs=600, status='failed', terminal=True, exitCode=1)
        query_args = ['--after-observation', first['afterObservation']]
        second = self.cli(*args, *query_args)
        self.assertEqual([r['line'] for r in second['events']], [2])
        self.cli('events', self.path, *query_args, fail=True)
        self.path.write_bytes(self.path.read_bytes().replace(b'"atMs":500', b'"atMs":501', 1))
        self.cli(*args, *query_args, fail=True)

    def test_truncated_tail_not_consumed(self):
        last = encode(self.row | dict(atMs=700)).encode()
        with self.path.open('ab') as f:
            f.write(last[:-1])
        first = self.cli('events', self.path)
        self.assertTrue(first['incompleteTail'])
        self.assertEqual(first['matched'], 1)
        with self.path.open('ab') as f:
            f.write(b'}\n')
        second = self.cli('events', self.path, '--after-observation', first['afterObservation'])
        self.assertEqual(second['matched'], 1)
        self.assertFalse(second['incompleteTail'])

    def test_grouping_distinguishes_generation_or_output_loss(self):
        self.append(atMs=600, workerGeneration=str(uuid.uuid4()), originalContextMatches=False)
        self.append(atMs=700, outputTruncated=True, status='succeeded', terminal=True, exitCode=0,
                    outputDrainedAtObservation=False)
        result = self.cli('events', self.path, '--group', '--level', 'warning')
        self.assertEqual(result['groups'], 2)
        self.assertIn('generation-changed', result['events'][0]['flags'])
        self.assertIn('not-drained', result['events'][1]['flags'])
        self.assertIsNone(result['validationPassed'])
        self.assertFalse(result['liveAuthorityGranted'] or result['processOwnershipConfirmed'])

    def test_pagination_does_not_skip_appended_lines(self):
        self.append(atMs=550)
        first = self.cli('events', self.path, '--limit', '1')
        self.assertNotIn('afterObservation', first)
        second = self.cli('events', self.path, '--cursor', first['nextCursor'])
        self.append(atMs=600)
        third = self.cli('events', self.path, '--after-observation', second['afterObservation'])
        self.assertEqual(third['events'][0]['line'], 3)
        self.cli('events', self.path, '--cursor', first['nextCursor'], fail=True)

    def test_malformed_mixed_or_contradictory_observations(self):
        before = self.path.read_bytes()
        for change in [dict(taskId=str(uuid.uuid4())), dict(outputSequence=1),
                       dict(validationPassed=True), dict(terminal=True), dict(liveAuthorityGranted=True)]:
            self.path.write_bytes(before)
            self.append(**change)
            self.cli('summary', self.path, fail=True)
        self.path.write_bytes(before + b'{}\n')
        self.cli('summary', self.path, fail=True)


class TestReviewTests(CliCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.enterContext(patch.object(catalog, 'ROOT', self.root))

    def result(self, index, outcomes, *, mode='full', incomplete=False):
        path = self.root / f'20261229-131558-{index:08x}/result'
        path.parent.mkdir()
        native_fixture(path, count=1, passed=all(state != 'FAILED' for _, state in outcomes))
        report = json.loads((path / 'report.json').read_bytes())
        report['validationMode'] = mode
        command = report['commands'][0]
        command['elapsedMs'] = 1000 + index
        command['testArrival'] = dict(startedMs=0, results=[
            dict(name=name, outcome=status, atMs=i) for i, (name, status) in enumerate(outcomes)])
        text = f'running {len(outcomes)} tests\n' + ''.join(
            f'test {name} ... {status}\n' for name, status in outcomes)
        (path / command['stdout']).write_text(PRIVATE if incomplete else text)
        write(path / 'report.json', report)
        seal(path)
        return path

    def test_current_required_names_include_never_seen_and_bind_profile_to_cursor(self):
        runner = script('check-updater')
        runner.PROFILES = self.root / 'profile.json'
        self.enterContext(patch('wb_diag.test_review.script', return_value=runner))
        spec = dict(name='command-0', requiredPasses=['always', 'never', 'sometimes'])
        profile = dict(schemaVersion=1, modes={'full': dict(tests=[spec]),
                       'updater-dev': dict(tests=[dict(name='command-0', platforms=['local'])])})
        write(runner.PROFILES, profile)
        a = self.result(1, [('always', 'ok'), ('sometimes', 'ignored')])
        b = self.result(2, [('always', 'ok'), ('sometimes', 'FAILED')])
        c = self.result(3, [('never', 'ok')], mode='updater-dev')
        args = ['test-review', 'command-0', a, b, c, '--show', 'required']
        view = self.cli(*args)
        self.assertFalse(view['releaseValidated'])
        self.assertEqual(view['total'], 3)
        self.assertFalse(view['byMode']['updater-dev']['inProfile'])
        self.assertEqual(view['byMode']['full']['allRunsOkNames'], 1)
        never, sometimes, always = view['tests']
        self.assertEqual((never['test'], never['unknown'], never['runIndexes']), ('never', 2, [0, 1]))
        self.assertEqual((sometimes['failed'], sometimes['ignored']), (1, 1))
        self.assertEqual(always['runIndexes'], [])
        self.cli(*args, '--test-prefix', 'always', fail=True)
        first = self.cli(*args, '--limit', 1)
        cursor = ['--cursor', first['nextCursor']]
        self.assertEqual(self.cli(*args, *cursor)['tests'], view['tests'][1:])
        spec['requiredPasses'].append('extra')
        write(runner.PROFILES, profile)
        self.cli(*args, *cursor, fail=True)
        spec['requiredPasses'].append('always')
        write(runner.PROFILES, profile)
        self.assertEqual(self.cli(*args, fail=True)['error'], 'invalid-profile')

    def test_required_review_does_not_promote_partial_index_coverage(self):
        runner = script('check-updater')
        runner.PROFILES = self.root / 'profile.json'
        self.enterContext(patch('wb_diag.test_review.script', return_value=runner))
        write(runner.PROFILES, dict(schemaVersion=1, modes={'full': dict(tests=[
            dict(name='command-0', requiredPasses=['t'])])}))
        path = self.result(1, [('t', 'ignored')])
        ref, = catalog.add([path])['refs']
        args = ['test-review', 'command-0', ref, '--show', 'required']
        partial = self.cli(*args)
        self.assertEqual(partial['byMode']['full']['limitedRuns'], 1)
        self.assertEqual(partial['tests'][0]['unknown'], 1)
        catalog.add([path], with_tests=True)
        detail = self.cli(*args)
        self.assertEqual(detail['tests'][0]['ignored'], 1)
        self.assertNotEqual(detail['snapshot'], partial['snapshot'])

    def test_add_details_once_preserves_base_and_offline_named_events(self):
        path = self.result(1, [('area::one', 'ok'), ('area::two', 'ignored'), ('other', 'ok')])
        ref, = catalog.add([path])['refs']
        base = catalog.read(ref)
        args = ('--test-prefix', 'area::', '--phase', 'command-0')
        direct = self.cli('events', path, *args)
        self.assertEqual(self.cli('events', ref, *args, fail=True)['error'], 'test-details-not-indexed')
        self.assertEqual(self.cli('catalog', *args)['withoutTestDetails'], 1)
        with patch('wb_diag.native.verified', wraps=catalog.native.verified) as verify:
            upgrade = self.cli('index', '--with-tests', path)
        verify.assert_called_once()
        self.assertEqual((upgrade['added'], upgrade['unchanged'], upgrade['testDetailsAdded']), (0, 1, 1))
        self.assertEqual(self.cli('index', path, '--with-tests')['testDetailsAdded'], 0)
        self.assertEqual(catalog.add([path])['unchanged'], 1)
        self.assertEqual(catalog.read(ref), base)
        path.rename(self.root / 'unmounted')
        indexed = self.cli('events', ref, *args)
        self.assertEqual(indexed['events'], direct['events'])
        self.assertEqual(indexed['snapshot'], direct['snapshot'])
        self.assertFalse(indexed['sourceRechecked'])
        first = self.cli('events', ref, *args, '--limit', 1)
        self.assertEqual(self.cli('events', ref, *args, '--cursor', first['nextCursor'])['events'],
                         direct['events'][1:])
        self.assertEqual(self.cli('test-history', 'command-0', 'area::two')['countsByMode']['full']['ignored'], 1)
        self.assertEqual(self.cli('test-history', 'command-0', 'area::')['runs'][0]['reason'], 'name-absent')
        result = self.cli('catalog', *args, '--status', 'ignored')
        self.assertEqual((result['withoutTestDetails'], result['runs'][0]['first']['test']), (0, 'area::two'))
        self.assertEqual(self.cli('catalog', '--phase', 'absent', '--test-prefix', 'area')['withoutArrivals'], 1)
        raw = (self.root / '.winbridge/diagnostics/reports-v1.sqlite3').read_bytes()
        self.assertNotIn(PRIVATE.encode(), raw)
        self.assertNotIn(str(self.root).encode(), raw)

    def test_detailed_failed_report_and_snapshot_invalidation(self):
        old = self.result(1, [('x', 'ok'), ('helper', 'ignored')])
        new = self.result(2, [('x', 'ok'), ('y', 'FAILED'), ('z', 'FAILED')])
        refs = catalog.add([old, new])['refs']
        before = self.cli('test-review', 'command-0', *refs, '--limit', 1)
        direct = self.cli('test-diff', 'command-0', old, new)
        catalog.add([new], with_tests=True)
        self.cli('test-review', 'command-0', *refs, '--cursor', before['nextCursor'], fail=True)
        mixed = self.cli('catalog', '--test-prefix', 'x')
        self.assertEqual((mixed['scanned'], mixed['withoutTestDetails'], len(mixed['runs'])), (2, 1, 1))
        self.assertFalse(mixed['runs'][0]['reportedPassed'])
        self.assertEqual(mixed['runs'][0]['first']['status'], 'ok')
        catalog.add([old], with_tests=True)
        diff = self.cli('test-diff', 'command-0', *refs)
        self.assertEqual((diff['transitions'], diff['tests']), (direct['transitions'], direct['tests']))
        self.assertEqual(self.cli('test-review', 'command-0', '--show', 'ignored')['total'], 1)
        self.assertIsNone(catalog.read(refs[1])[1])

    def test_incomplete_details_and_corruption_never_become_a_pass(self):
        path = self.result(1, [('area::a', 'ok')], incomplete=True)
        ref, = catalog.add([path], with_tests=True)['refs']
        self.assertEqual(self.cli('test-history', 'command-0', 'area::a')['runs'][0]['reason'],
                         'incomplete-arrivals')
        self.assertEqual(self.cli('catalog', '--test-prefix', 'area')['incompleteArrivals'], 1)
        view = self.cli('events', ref, '--test-prefix', 'area')
        self.assertEqual((view['matched'], view['incompleteArrivals']), (0, 1))
        with catalog.database(write=True) as db:
            db.execute("UPDATE test_arrivals SET data=X'7B7D'")
        for args in [('test-review', 'command-0'), ('events', ref, '--test-prefix', 'a'),
                     ('catalog', '--test-prefix', 'a'), ('test-history', 'command-0', 'area::a')]:
            self.assertEqual(self.cli(*args, fail=True)['error'], 'index-corrupt')
        self.assertEqual(self.cli('index', path, '--with-tests', fail=True)['error'], 'index-conflict')

    def test_details_transaction_rolls_back_and_parallel_upgrade_is_idempotent(self):
        one = self.result(1, [('a', 'ok')])
        two = self.result(2, [('b', 'ignored')])
        catalog.add([one, two])
        (two / 'command-0.log').write_text('changed')
        seal(two)
        self.assertEqual(self.cli('index', '--with-tests', one, two, fail=True)['error'], 'index-conflict')
        self.assertEqual(self.cli('catalog', '--test-prefix', 'a')['withoutTestDetails'], 2)
        with ThreadPoolExecutor(max_workers=2) as pool:
            changes = list(pool.map(lambda _: catalog.add([one], with_tests=True)['testDetailsAdded'], range(2)))
        self.assertEqual(sorted(changes), [0, 1])
        self.assertEqual(self.cli('catalog', '--test-prefix', 'a')['withoutTestDetails'], 1)

    def test_missing_details_subset_pages_before_filtering_and_after_upgrade(self):
        sources = [self.result(i, [('x', 'ok')]) for i in range(4)]
        refs = catalog.add(sources)['refs']
        args = ('catalog', '--without-test-details', '--limit', 1)
        self.assertEqual(self.cli(*args)['runs'][0]['ref'], refs[-1])
        catalog.add(sources[1::2], with_tests=True)
        page = self.cli(*args)
        self.assertEqual(page['nextBefore'], refs[2])
        self.assertEqual(page['runs'][0]['ref'], refs[2])
        last = self.cli(*args, '--before', page['nextBefore'])
        self.assertFalse(last['more'])
        self.assertEqual(last['runs'][0]['ref'], refs[0])
        catalog.add(sources[::2], with_tests=True)
        self.assertEqual(self.cli(*args)['runs'], [])
        self.assertEqual(len(self.cli('catalog')['runs']), 4)

    def test_detail_binding_rejects_swapped_data_even_when_test_names_match(self):
        one = self.result(1, [('a', 'ok')])
        two = self.result(2, [('a', 'ignored')])
        first, second = catalog.add([one, two], with_tests=True)['refs']
        with catalog.database(write=True) as db:
            db.execute('UPDATE test_arrivals SET (checksum,data) = '
                       '(SELECT checksum,data FROM test_arrivals WHERE run=?) WHERE run=?',
                       (second[1:], first[1:]))
        self.assertEqual(self.cli('events', first, '--test-prefix', 'a', fail=True)['error'], 'index-corrupt')
        self.assertEqual(self.cli('events', second, '--test-prefix', 'a')['events'][0]['status'], 'ignored')

    def test_review_separates_modes_and_counts_each_run_once(self):
        runs = [self.result(1, [('x', 'FAILED'), ('y', 'ok')]),
                self.result(2, [('x', 'FAILED'), ('y', 'ignored')]),
                self.result(3, [('x', 'ok')]),
                self.result(4, [('x', 'FAILED')], mode='updater-dev')]
        args = ('test-review', 'command-0', *runs)
        result = self.cli(*args)
        self.assertEqual(result['byMode']['full'], dict(runs=3, named=2, failed=1,
                         repeatedFailures=1, gaps=1, ignored=1, limitedRuns=0))
        self.assertEqual(result['byMode']['updater-dev']['repeatedFailures'], 0)
        self.assertEqual(result['tests'][0]['runIndexes'], [0, 1])
        gap, = self.cli(*args, '--show', 'gaps')['tests']
        self.assertEqual((gap['test'], gap['runIndexes']), ('y', [2]))
        ignored, = self.cli(*args, '--show', 'ignored')['tests']
        self.assertEqual((ignored['test'], ignored['runIndexes']), ('y', [1]))
        self.assertFalse(result['releaseValidated'])
        self.cli(*args, '--before', '@20261229-131558-00000001', fail=True)
        self.cli(*args, '--test-prefix', '.*', fail=True)

    def test_diff_tracks_actual_transitions_without_inventing_missing_outcomes(self):
        old = self.result(1, [('x', 'ok'), ('y', 'ignored'), ('z', 'FAILED'), ('other', 'ok')])
        new = self.result(2, [('x', 'FAILED'), ('y', 'ok'), ('z', 'ok'), ('added', 'ignored')],
                          mode='updater-dev')
        args = ('test-diff', 'command-0', old, new)
        diff = self.cli(*args)
        self.assertFalse(diff['sameMode'])
        self.assertEqual(diff['transitions'], dict(ok=dict(failed=1, unknown=1), ignored=dict(ok=1),
                                                  failed=dict(ok=1), unknown=dict(ignored=1)))
        self.assertEqual(diff['tests'][0], dict(test='x', before='ok', after='failed'))
        selected = self.cli(*args, '--from-status', 'ok', '--to-status', 'unknown')
        self.assertEqual(selected['transitions'], diff['transitions'])
        self.assertEqual(selected['tests'], [dict(test='other', before='ok', after='unknown')])
        self.assertEqual(self.cli(*args, '--to-status', 'failed')['total'], 1)
        cursor = self.cli(*args, '--limit', 1)['nextCursor']
        self.cli(*args, '--cursor', cursor, '--from-status', 'ok', fail=True)
        self.assertEqual(self.cli(*args, '--test-prefix', 'y')['transitions'], {'ignored': {'ok': 1}})
        self.assertEqual(self.cli('test-diff', 'absent', old, new)['runs'][0]['coverage'], 'command-absent')
        self.cli('test-diff', 'command-0', old, old, fail=True)

    def test_index_omissions_are_visible_and_sources_cannot_be_counted_twice(self):
        old = self.result(1, [('x', 'ok'), ('y', 'ignored')])
        new = self.result(2, [('x', 'ok'), ('z', 'FAILED')])
        refs = catalog.add([old, new])['refs']
        result = self.cli('test-review', 'command-0')
        self.assertEqual(result['byMode']['full']['limitedRuns'], 2)
        self.assertEqual(result['tests'][0]['unknown'], 1)
        self.assertEqual([r['coverage'] for r in result['runs']], ['failures-only', 'ok-only'])
        diff = self.cli('test-diff', 'command-0', *refs)
        self.assertEqual(diff['transitions'], {'ok': {'unknown': 1}, 'unknown': {'failed': 1}})
        self.cli('test-diff', 'command-0', old, refs[0], fail=True)
        self.cli('test-review', 'command-0', refs[0], refs[0], fail=True)
        self.cli('test-review', 'command-0', old.parent, fail=True)
        (old / 'command-0.log').write_text('changed')
        self.cli('test-review', 'command-0', old, fail=True)
        self.assertEqual(self.cli('test-review', 'command-0', *refs)['total'], 1)

    def test_mismatch_missing_and_duplicate_results_are_not_success(self):
        incomplete = self.result(1, [('x', 'ok')], incomplete=True)
        duplicate = self.result(2, [('x', 'ok'), ('x', 'FAILED')])
        unknown = self.cli('test-review', 'command-0', incomplete)
        self.assertEqual(unknown['runs'][0]['coverage'], 'incomplete-arrivals')
        self.assertFalse(unknown['runs'][0]['counts'])
        self.cli('test-review', 'command-0', duplicate, fail=True)
        native_fixture(self.root / 'result')
        missing = self.cli('test-review', 'command-0', self.root / 'result')
        self.assertEqual(missing['runs'][0]['coverage'], 'no-arrivals')

    def test_review_index_window_and_cursor_detect_newer_insertions(self):
        sources = [self.result(i, [('suite::a', 'FAILED'), ('suite::b', 'FAILED')]) for i in range(33)]
        catalog.add(sources[:32])
        args = ('test-review', 'command-0', '--limit', 1)
        previous = self.cli(*args)
        self.assertNotIn('nextBefore', previous)
        catalog.add(sources[32:])
        self.cli(*args, '--cursor', previous['nextCursor'], fail=True)
        first = self.cli(*args)
        self.assertEqual(first['tests'][0]['failed'], 32)
        self.assertEqual(first['byMode']['full']['repeatedFailures'], 2)
        self.assertEqual(len(first['runs']), 32)
        last = self.cli(*args, '--before', first['nextBefore'])
        self.assertEqual([run['ref'] for run in last['runs']], ['@' + sources[0].parent.name])
        self.assertEqual(last['tests'][0]['failed'], 1)
        self.assertNotIn('nextBefore', last)
        self.cli('test-review', 'command-0', *sources, fail=True)

    def test_byte_budget_and_cursor_bind_layout_prefix_and_input_order(self):
        names = ['suite::' + 'x' * 300 + str(i) for i in range(32)]
        old = self.result(1, [(name, 'ok') for name in names])
        new = self.result(2, [(name, 'FAILED') for name in names])
        args = ('command-0', old, new, '--limit', 32)
        first = self.cli('test-review', *args)
        self.assertLessEqual(len(encode(first)) + 1, 8192)
        cursor = ('--cursor', first['nextCursor'])
        self.assertIsNotNone(cursor[1])
        second = self.cli('test-review', *args, *cursor)
        self.assertEqual([r['test'] for r in first['tests'] + second['tests']], sorted(names))
        self.cli('test-review', *args, '--show', 'gaps', *cursor, fail=True)
        self.cli('test-review', *args, '--test-prefix', 'suite', *cursor, fail=True)
        self.cli('test-review', 'command-0', new, old, *cursor, fail=True)
        self.cli('test-diff', *args, *cursor, fail=True)


class IndexTests(CliCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.enterContext(patch.object(catalog, 'ROOT', self.root))
        self.db = self.root / '.winbridge/diagnostics/reports-v1.sqlite3'
        self.run = '20261229-092314-7ebbaf3d'
        self.ref = '@' + self.run
        self.source = self.root / self.run / 'result'
        self.source.parent.mkdir()
        native_fixture(self.source)

    def test_automatic_triage_index_never_infers_cache_reuse(self):
        for log in self.source.glob('command-*.jsonl'):
            log.write_text('')
        seal(self.source)
        self.cli('index', self.source)
        result = self.cli('triage', self.ref, '--auto')
        self.assertEqual(result['cargo'], dict(unavailable='not-indexed'))
        self.assertFalse(self.follow(self.ref, result)['sourceRechecked'])

    def test_history_separates_exact_results_and_unknown_evidence_by_mode(self):
        sources = []
        for i, outcome in enumerate(('ok', 'FAILED', 'ignored', 'incomplete', 'absent')):
            source = self.root / f'20261229-131558-{i:08x}/result'
            source.parent.mkdir()
            native_fixture(source, passed=outcome != 'FAILED')
            path = source / 'report.json'
            report = json.loads(path.read_bytes())
            if outcome == 'FAILED':
                report['validationMode'] = 'updater-dev'
            if outcome != 'absent':
                command = report['commands'][0]
                observed = 'ok' if outcome == 'incomplete' else outcome
                command['testArrival'] = dict(startedMs=0, results=[
                    dict(name='area::case', outcome=observed, atMs=0)])
                name = 'other' if outcome == 'incomplete' else 'area::case'
                (source / command['stdout']).write_text(f'running 1 test\ntest {name} ... {observed}\n')
                write(path, report)
                seal(source)
            sources.append(source)
        catalog.add(sources)
        args = ('test-history', 'command-0', 'area::case')
        result = self.cli(*args)
        self.assertFalse(result['sourceRechecked'])
        self.assertFalse(result['releaseValidated'])
        self.assertEqual(result['countsByMode'], {
            'full': dict(ok=1, failed=0, unknown=3),
            'updater-dev': dict(ok=0, failed=1, unknown=0)})
        self.assertEqual([r.get('reason', r['outcome']) for r in result['runs']],
                         ['no-arrivals', 'incomplete-arrivals', 'no-indexed-outcome', 'failed', 'ok'])
        page = self.cli(*args, '--limit', 3)
        last = self.cli(*args, '--before', page['nextBefore'])
        self.assertEqual(page['runs'] + last['runs'], result['runs'])
        self.assertFalse(last['more'])
        partial = self.cli('test-history', 'command-0', 'area::ca')
        self.assertEqual(partial['runs'][-2]['reason'], 'failures-only')
        self.assertTrue(all(r['outcome'] == 'unknown' for r in partial['runs']))
        other = self.cli('test-history', 'command-1', 'area::case')
        self.assertTrue(all(r['outcome'] == 'unknown' for r in other['runs']))
        unrelated = self.cli('test-history', 'report', 'area::case')
        self.assertTrue(all(r['reason'] == 'command-absent' for r in unrelated['runs']))
        self.cli('test-history', 'command-0', '.*', fail=True)

    def test_search_matches_events_and_accounts_for_missing_times(self):
        catalog.add([self.source])
        self.source.rename(self.root / 'unmounted')
        args = ('--actor', 'cargo', '--phase', 'command-0', '--phase', 'command-2',
                '--level', 'warning', '--level', 'error')
        result = self.cli('catalog', *args)
        row, = result['runs']
        events = self.cli('events', self.ref, *args)
        self.assertEqual((row['matched'], row['first']), (2, events['events'][0]))
        self.assertTrue(row['reportedPassed'])
        self.assertFalse(result['sourceRechecked'])
        self.assertFalse(result['releaseValidated'])
        missing = self.cli('catalog', *args, '--since', '1970-01-01T00:00:00Z')
        self.assertEqual((missing['runs'], missing['excludedUnknownTime']), ([], 2))
        timed = self.cli('catalog', '--actor', 'runner', '--since', '2026-12-29T00:00:01Z',
                         '--until', '2026-12-29T00:00:02Z')
        self.assertEqual(timed['runs'][0]['first']['phase'], 'command-1')
        self.assertEqual(timed['runs'][0]['matched'], 1)
        self.assertEqual(self.cli('catalog', '--failed', *args)['scanned'], 0)
        self.cli('catalog', '--since', 'bad', fail=True)

    def test_continue_after_empty_search_page_and_after_plain_listing(self):
        other = self.root / '20261229-131558-99a72601/result'
        other.parent.mkdir()
        native_fixture(other)
        native_fixture(self.source, passed=False)
        catalog.add([self.source, other])
        args = ('catalog', '--level', 'error', '--limit', 1)
        page = self.cli(*args)
        self.assertEqual((page['runs'], page['scanned'], page['more']), ([], 1, True))
        self.assertEqual(page['nextBefore'], '@' + other.parent.name)
        self.assertEqual(self.cli('catalog', '--limit', 1)['nextBefore'], page['nextBefore'])
        last = self.cli(*args, '--before', page['nextBefore'])
        self.assertFalse(last['more'])
        self.assertEqual(last['runs'][0]['ref'], self.ref)
        self.assertNotIn('nextBefore', last)
        self.cli(*args, '--before', '@../bad', fail=True)

    def test_catalog_byte_limit_continues_without_skipping_a_match(self):
        sources = []
        for i in range(32):
            path = self.root / f'20261229-131558-{i:08x}/result'
            path.parent.mkdir()
            native_fixture(path, count=1)
            report = json.loads((path / 'report.json').read_bytes())
            report['commands'][0]['name'] = 'command-' + 'x' * 80 + str(i)
            write(path / 'report.json', report)
            seal(path)
            sources.append(path)
        catalog.add(sources)
        history = self.cli('test-history', 'a' * 96, 'b' * 320, '--limit', 32)
        self.assertEqual(len(history['runs']), 32)
        self.assertLessEqual(len(encode(history)) + 1, 8192)
        args = ('catalog', '--level', 'warning', '--limit', 32)
        page = self.cli(*args)
        self.assertTrue(page['more'])
        self.assertLessEqual(len(encode(page)) + 1, 8192)
        following = self.cli(*args, '--before', page['nextBefore'])
        self.assertFalse(following['more'])
        self.assertEqual([r['ref'] for r in page['runs'] + following['runs']],
                         ['@' + p.parent.name for p in reversed(sources)])

    def test_offline_is_explicit_and_preserves_projection(self):
        original = query.load(self.source)
        direct = cost.compare([self.source], None, 3)
        measured = self.cli('cost', self.source, '--overlap', '--top-command')
        self.assertEqual(catalog.add([self.source])['added'], 1)
        self.assertEqual(catalog.add([self.source])['unchanged'], 1)
        self.source.rename(self.root / 'unmounted')
        with self.assertRaises(FileNotFoundError):
            query.load(self.source)
        copy, _ = catalog.read(self.ref)
        self.assertEqual((copy.sha, copy.summary, copy.events), (original.sha, original.summary, original.events))
        self.assertFalse(copy.scope['sourceRechecked'])
        self.assertEqual(self.cli('cost', self.ref, '--overlap', '--top-command'),
                         measured | dict(indexedSamples=1))
        self.assertEqual(cost.compare([self.ref], None, 3, catalog.read), direct | dict(indexedSamples=1))
        self.assertNotIn(PRIVATE.encode(), self.db.read_bytes())
        self.assertNotIn(str(self.source).encode(), self.db.read_bytes())
        self.assertEqual(self.db.stat().st_mode & 0o777, 0o600)
        self.db.rename(self.db.with_suffix('.test'))
        with self.assertRaises(FileNotFoundError):
            catalog.read(self.ref)

    def test_read_does_not_create_db(self):
        with self.assertRaises(FileNotFoundError):
            catalog.listing(3, False)
        self.assertFalse(self.db.parent.exists())
        with self.assertRaises(DiagnosticError):
            catalog.read('@../result')

    def test_atomic_batch_refuses_rebound_run(self):
        catalog.add([self.source])
        before = catalog.read(self.ref)
        other = self.root / '20261229-131558-99a72601/result'
        other.parent.mkdir()
        native_fixture(other, count=4)
        native_fixture(self.source, passed=False)
        with self.assertRaisesRegex(DiagnosticError, 'index-conflict'):
            catalog.add([other, self.source])
        self.assertEqual(before, catalog.read(self.ref))
        self.assertEqual(len(catalog.listing(5, False)['runs']), 1)

    def test_failed_report_retains_events_only(self):
        native_fixture(self.source, passed=False)
        catalog.add([self.source])
        self.assertEqual(catalog.listing(1, True)['runs'][0]['ref'], self.ref)
        self.assertTrue(catalog.read(self.ref)[0].summary['failedCommands'])
        with self.assertRaisesRegex(DiagnosticError, 'not-comparable'):
            cost.compare([self.ref], None, 3, catalog.read)

    def test_two_writers_share_one_immutable_projection(self):
        with ThreadPoolExecutor(max_workers=2) as pool:
            saved = list(pool.map(catalog.add, [[self.source], [self.source]]))
        self.assertEqual(sum(r['added'] for r in saved), 1)
        self.assertEqual(sum(r['unchanged'] for r in saved), 1)
        self.assertEqual(catalog.listing(1, False)['more'], False)

    def test_changed_row_fails_closed(self):
        catalog.add([self.source])
        with catalog.database(write=True) as db:
            db.execute("UPDATE snapshots SET mode='updater-dev'")
        with self.assertRaisesRegex(DiagnosticError, 'index-corrupt'):
            catalog.read(self.ref)
        with self.assertRaisesRegex(DiagnosticError, 'index-corrupt'):
            catalog.listing(1, False)
        self.assertEqual(self.cli('catalog', '--level', 'error', fail=True)['error'], 'index-corrupt')
        self.assertEqual(self.cli('test-history', 'command-0', 'case', fail=True)['error'], 'index-corrupt')

    def test_refuse_alias_and_private_store_escape(self):
        (self.root / '.winbridge').mkdir()
        self.db.parent.symlink_to(self.source)
        with self.assertRaises(DiagnosticError):
            catalog.add([self.source])
        self.assertFalse(self.db.exists())


class AttemptComparisonTests(CliCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        root = Path(temp.name)
        self.left = root / 'state.json'
        self.right = root / 'next' / 'state.json'
        self.right.parent.mkdir()
        expected = dict(installationId=str(uuid.uuid4()), scopeSha256='c' * 64)
        worker = dict(instanceId='worker', journalIncarnation=PRIVATE)
        before = dict(fencedRequests=dict(context=worker), nodeId='windows', instanceId='worker')
        request = dict(idempotencyKey=PRIVATE, expected=expected)
        self.a = state_fixture()
        self.a.update(phase='prepared', updateId=None,
                      prepared=dict(before=before, request=dict(request=request)))
        self.b = json.loads(encode(self.a))
        self.b.update(phase='indeterminate', createdAt=2, lastProbeAt=5,
                      tasks=[dict(action='Start', issuedAt=3)], lastObservationError=PRIVATE)
        self.b['prepared']['request']['request']['idempotencyKey'] = 'other'
        write(self.left, self.a)

    def test_intent_is_distinct_from_acceptance_and_history(self):
        write(self.right, self.b)
        original = [p.read_bytes() for p in (self.left, self.right)]
        result = self.cli('attempts', self.left, self.right)
        self.assertLessEqual(len(encode(result)) + 1, 2048)
        self.assertFalse(result['live'])
        self.assertFalse(result['releaseValidated'])
        self.assertEqual(result['before']['startIntents'], 0)
        self.assertIsNone(result['before']['startToLastProbeMs'])
        current = result['after']
        self.assertEqual(current['phase'], 'indeterminate')
        self.assertEqual(current['startIntents'], 1)
        self.assertTrue(current['unconfirmedStart'])
        self.assertEqual(current['startToLastProbeMs'], 2000)
        self.assertIsNone(current['verifiedHistory'])
        self.assertEqual(original, [p.read_bytes() for p in (self.left, self.right)])

    def test_attempts_reject_different_installation_or_journal(self):
        prep = self.b['prepared']
        expected = prep['request']['request']['expected']
        for row, field, value in [(expected, 'scopeSha256', 'd'*64),
                                  (expected, 'installationId', str(uuid.uuid4())),
                                  (self.b['runnerContext'], 'journalIncarnation', 'other'),
                                  (prep['before']['fencedRequests']['context'], 'journalIncarnation', 'other')]:
            with self.subTest(field=field):
                with patch.dict(row, {field: value}):
                    write(self.right, self.b)
                    r = self.cli('attempts', self.left, self.right, fail=True)
                    self.assertEqual(r['error'], 'different-installation-or-context')

    def test_replayed_ids_and_invalid_order(self):
        write(self.right, self.b)
        self.cli('attempts', self.right, self.left, fail=True)
        self.cli('attempts', self.left, self.left, fail=True)
        self.a['updateId'] = self.b['updateId'] = str(uuid.uuid4())
        write(self.left, self.a)
        write(self.right, self.b)
        self.assertEqual(self.cli('attempts', self.left, self.right, fail=True)['error'], 'same-attempt')
        self.b['updateId'] = str(uuid.uuid4())
        self.b['lastProbeAt'] = 2
        write(self.right, self.b)
        self.assertEqual(self.cli('attempts', self.left, self.right, fail=True)['error'], 'invalid-observation-order')


class EvidenceTests(CliCase):
    """Exercise the installed operator's classifier on copies, without a dispatch."""

    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.path = Path(temp.name) / 'state.json'
        self.state = state_fixture()
        # Reuse the operator's canonical confirmation fixture with typed CLI identities.
        prepared, probe = script('test-installed-update-operator').confirmed()
        identities = {'update': self.state['updateId'], 'target': 'a' * 40}

        def bind(row):
            return {k: identities.get(v, v) if isinstance(v, str) else v for k, v in row.items()}

        prepared, self.probe = json.loads(encode([prepared, probe]), object_hook=bind)
        self.root = self.probe['status']['operation']['update']
        self.root['revision'] = 17
        prepared['history'] = dict(through=4, tasks=3, events=9, chunks=8, outputBytes=42, sha256='b'*64)
        self.probe['history'] = prepared['history'].copy()
        self.state.update(prepared=prepared, phase='succeeded', lastProbe=self.probe, lastProbeAt=7,
                          parameters=dict(verifyHistory=True))

    def view(self):
        write(self.path, self.state)
        before = self.path.read_bytes()
        result = self.cli('summary', self.path)
        self.assertEqual(self.path.read_bytes(), before)
        return result

    def test_comparison_keeps_verified_history_with_its_original_attempt(self):
        installation = str(uuid.uuid4())
        for request in (self.state['prepared']['request']['request'], self.root['request']):
            request['expected'].update(installationId=installation, scopeSha256='b' * 64)
        self.probe['supervisor']['journal']['installationId'] = installation
        write(self.path, self.state)
        current = self.path.parent / 'current' / 'state.json'
        current.parent.mkdir()
        state = json.loads(encode(self.state).replace(self.state['updateId'], str(uuid.uuid4()))
                           .replace('original-key', 'new-key'))
        state['createdAt'] = 8
        state['lastProbeAt'] = 9
        state['lastProbe']['history']['outputBytes'] += 1
        write(current, state)
        result = self.cli('attempts', self.path, current)
        self.assertEqual(result['before']['phase'], 'succeeded')
        self.assertEqual(result['before']['verifiedHistory']['outputBytes'], 42)
        self.assertIsNone(result['after']['verifiedHistory'])
        self.assertEqual(result['after']['phase'], 'needs-inspection')
        self.assertEqual(result['after']['errorCode'], 'history-unconfirmed')

    def test_missing_history_and_mismatched_output(self):
        view = self.view()
        self.assertEqual(view['lastProbeVerdict'], 'succeeded')
        self.assertEqual(view['verifiedHistory'], dict(tasks=3, events=9, chunks=8, outputBytes=42))
        self.probe['history']['outputBytes'] += 1
        for missing in (False, True):
            if missing:
                del self.probe['history']
            view = self.view()
            self.assertIsNone(view['verifiedHistory'])
            self.assertEqual(view['phase'], 'needs-inspection')
            self.assertEqual(view['errorCode'], 'history-unconfirmed')
            events = self.cli('events', self.path, '--actor', 'operator', '--phase', 'Probe',
                              '--status', 'needs-inspection')
            self.assertEqual([e['atMs'] for e in events['events']], [7000])

    def test_observation_succeeds_before_saved_phase_changes(self):
        self.state['phase'] = 'indeterminate'
        self.state['tasks'] = [dict(action='Start', issuedAt=1)]
        view = self.view()
        self.assertTrue(view['unconfirmedStart'])
        self.assertEqual((view['phase'], view['lastProbeVerdict']), ('indeterminate', 'succeeded'))
        self.assertEqual(view['startIntents'], 1)

    def test_same_update_earlier_revision(self):
        self.root.update(phase='awaiting_controller', revision=16)
        view = self.view()
        self.assertEqual((view['phase'], view['lastProbeVerdict']), ('needs-inspection', 'waiting'))
        self.assertIsNone(view['verifiedHistory'])
        self.root.update(phase='committed', revision=17)
        self.view()
        with patch('sys.stdin') as stream:
            stream.buffer.read.return_value = encode(view).encode()
            result = self.cli('watch', self.path, '--seconds', 0, '--from-summary')
        self.assertIn('lastProbeVerdict', result['changedFields'])
        self.assertIn('verifiedHistory', result['changedFields'])

    def test_activation_marker_requires_bound_journal_and_operator_support(self):
        self.state['phase'] = 'waiting'
        self.state['prepared']['request']['request']['expected']['scopeSha256'] = 'scope'
        self.root.update(phase='awaiting_controller', revision=16)
        self.root['request']['expected']['scopeSha256'] = 'scope'
        info = dict(activeUpdateId=self.state['updateId'], installationId='installation', scopeSha256='scope')
        journal = dict(kind='update_journal', readOnly=True, update=self.root, info=info,
                       activationProgress='controller-confirmed')
        self.state['lastProbe'] = dict(status=dict(error=PRIVATE), journalObservation=journal)
        view = self.view()
        self.assertEqual(view['lastProbeVerdict'], 'waiting')
        supported = hasattr(script('update-installed'), 'activation_stage')
        self.assertEqual(view['stage'], 'controller-confirmed' if supported else None)
        journal['activationProgress'] = 'lifetime-issued'
        self.assertEqual(self.view()['changeToken'] != view['changeToken'], supported)
        info['scopeSha256'] = 'other'
        invalid = self.view()
        self.assertEqual(invalid['lastProbeVerdict'], 'needs-inspection')
        self.assertIsNone(invalid['stage'])

    def test_operator_cursor_from_before_probe_events_is_rejected(self):
        self.view()
        snap = query.load(self.path)
        old_key = digest(encode([3, snap.header(), [{}, None, None, False], 0]).encode())
        self.cli('events', self.path, '--cursor', old_key + '.1', fail=True)
        first = self.cli('events', self.path, '--limit', 1)
        page = self.cli('events', self.path, '--cursor', first['nextCursor'])
        self.assertEqual(page['events'][0]['phase'], 'Probe')

    def test_rollback_receipt_and_probe_have_separate_meanings(self):
        self.root.update(phase='replacing', revision=14)
        self.state.update(phase='rolled-back', rollbackDispatch={'request': {'operationId': 'op'}},
                          rollbackResult=dict(kind='installed_rollback_verified', updateId=self.state['updateId']))
        self.assertEqual(self.view()['phase'], 'rollback-needs-inspection')
        receipt = dict(operationId='op', phase='exited', exitCode=0)
        self.state['rollbackResponse'] = {'reply': {'operation': receipt}}
        view = self.view()
        self.assertEqual((view['phase'], view['lastProbeVerdict']), ('rolled-back', 'waiting'))
        self.assertIsNone(view['verifiedHistory'])
        receipt['operationId'] = 'different'
        self.assertEqual(self.view()['phase'], 'rollback-needs-inspection')


class LocalTests(CliCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name) / 'local-203'
        self.root.mkdir()
        self.path = self.root / 'report.json'
        self.log = self.root / 'build.log'
        self.report = dict(schemaVersion=1, kind='updater_development_checks', platform='local',
                           mode='updater-dev', passed=True, endToEndUpdateValidated=False,
                           commands=[dict(name='build', arguments=[PRIVATE])],
                           results=[dict(name='build', exitCode=0, elapsedMs=1)])

    def test_automatic_triage_keeps_partial_log_and_report_separate(self):
        self.log.write_text('error: ' + PRIVATE + '\n')
        for source, reason in [(self.root, 'recent-files'), (self.log, 'signal-window')]:
            result = self.cli('triage', source, '--auto')
            self.assertEqual(result['next']['reason'], reason)
            self.assertEqual(self.follow(source, result)['matched'], 1)
        write(self.path, self.report)
        result = self.cli('triage', self.root, '--auto')
        self.assertEqual(result['source'], 'local-result')
        self.assertEqual(self.follow(self.root, result)['matched'], 2)

    def test_compare_local_reports_without_opening_logs(self):
        other = self.root.parent / 'local-current'
        other.mkdir()
        self.report['commands'][0]['executable'] = 'cargo'
        write(self.path, self.report)
        self.log.symlink_to(self.path)
        self.report['results'][0]['elapsedMs'] = 3
        write(other / 'report.json', self.report)
        args = ('cost', '--baseline', self.path, other, '--focus', 'build')
        result = self.cli(*args)
        auto = self.cli(*args[:-2], '--top-command')
        self.assertEqual(auto.pop('focusSelection')['command'], 'build')
        self.assertEqual(auto, result)
        slow = self.cli(*args, '--slowdowns', 2, 200)
        self.assertEqual(slow['commandSum']['signal'], 'median')
        self.assertEqual(slow['costs'][0]['hits'], 1)
        self.cli(*args[:-2], '--slowdowns', 1, 0, '--scan-tests', 1, fail=True)
        self.assertEqual(result['commandSum'], dict(baselineMs=1, currentMs=3, deltaMs=2))
        self.cli(*args, '--test-prefix', 'area::', fail=True)
        self.assertEqual(result['costs'][0]['deltaMs'], 2)
        self.assertEqual(result['platform'], 'local')
        self.assertEqual(self.cli(*args, '--overlap', fail=True)['error'], 'command-clock-required')
        self.assertFalse(result['releaseValidated'])
        self.assertNotIn('arrivalIntervals', result)
        self.assertNotIn('commandWindow', result)
        self.assertEqual(self.cli('cost', self.root, other)['medianCommandSumMs'], 2)
        self.cli('cost', self.root, '--baseline', self.path, fail=True)
        self.report['commands'][0]['arguments'].append('--different')
        write(other / 'report.json', self.report)
        self.cli(*args, fail=True)
        windows = self.root.parent / 'result'
        native_fixture(windows)
        self.cli('cost', self.path, windows, fail=True)

    def test_cost_requires_complete_local_success_and_integer_times(self):
        self.cli('cost', self.root, fail=True)
        self.report['commands'][0]['executable'] = 'cargo'
        for field, value in [('elapsedMs', True), ('elapsedMs', -2), ('exitCode', False)]:
            with self.subTest(field=field, value=value):
                row = dict(self.report['results'][0], **{field: value})
                write(self.path, dict(self.report, results=[row]))
                self.cli('cost', self.root, fail=True)
        write(self.path, dict(self.report, passed=False))
        self.cli('cost', self.root, fail=True)

    def test_local_log_truncated_line_slow_marker_and_changed_snapshot(self):
        self.log.write_bytes((PRIVATE + '\r\ntest area::case has been running for over 60 seconds'
                              '\r\ntest area::case ... FAILED').encode())
        view = self.cli('summary', self.log)
        self.assertTrue(view['incompleteTail'])
        self.assertIsNone(view['reportedPassed'])
        events = self.cli('events', self.log, '--actor', 'libtest')
        row, = events['events']
        self.assertEqual((row['status'], row['line'], row['overSeconds']), ('slow-test', 2, 60))
        with self.log.open('ab') as stream:
            stream.write(b'\n')
        self.cli('events', self.log, '--snapshot', view['snapshot'], fail=True)
        changed = self.cli('events', self.log, '--level', 'error')
        self.assertFalse(changed['incompleteTail'])
        self.assertEqual(changed['events'][0]['test'], 'area::case')
        self.assertEqual(changed['events'][0]['line'], 3)

    def test_slow_marker_invalidates_older_report_offsets_without_changing_outcome(self):
        self.log.write_text('test suite::slow has been running for over 60 seconds\n'
                            'test result: ok. 1 passed; 0 failed; 0 ignored;\n')
        write(self.path, self.report)
        snap = query.load(self.path)
        old_key = digest(encode([3, snap.header(), [{}, None, None, False], 0]).encode())
        self.cli('events', self.path, '--cursor', old_key + '.1', fail=True)
        page = self.cli('events', self.path, '--limit', 1)
        self.assertEqual(page['events'][0]['status'], 'slow-test')
        rest = self.cli('events', self.path, '--cursor', page['nextCursor'])
        self.assertEqual(rest['events'][0]['status'], 'test-result')
        self.assertTrue(self.cli('summary', self.path)['reportedPassed'])

    def test_named_log_outcomes_are_opt_in_and_omit_unfinished_lines(self):
        self.log.write_text('test area::one ... ok\ntest unrelated ... ok\n'
                            'test area::two ... ignored, ' + PRIVATE + '\n'
                            'test area::three ... FAILED')
        self.assertEqual(self.cli('events', self.log)['matched'], 0)
        view = self.cli('events', self.log, '--test-prefix', 'area::')
        self.assertTrue(view['incompleteTail'])
        self.assertEqual([(e['line'], e['status']) for e in view['events']], [(1, 'ok'), (3, 'ignored')])
        self.cli('events', self.root, '--test-prefix', 'area::', fail=True)
        self.cli('events', self.log, '--test-prefix', '.*', fail=True)

    def test_log_source_requires_local_directory_and_never_infers_success(self):
        data = 'test result: ok. 1 passed; 0 failed; 0 ignored;\n'
        other = self.root.parent / 'other.log'
        other.write_text(data)
        self.cli('summary', other, fail=True)
        self.log.write_text(data)
        self.assertIsNone(self.cli('summary', self.log)['reportedPassed'])
        (self.root / 'alias.log').symlink_to(self.log)
        self.cli('summary', self.root / 'alias.log', fail=True)

    def test_focus_retains_local_gaps_and_excludes_synthetic_report_marker(self):
        self.log.write_text('warning: ' + PRIVATE)
        partial = self.cli('triage', self.root, '--focus')
        self.assertIsNone(partial['facts']['reportedPassed'])
        self.assertEqual(partial['focus']['bytes'], self.log.stat().st_size)
        self.report['commands'].append(dict(name='report'))
        self.report['results'].append(dict(name='report', exitCode=1, elapsedMs=15))
        self.report['passed'] = False
        write(self.path, self.report)
        view = self.cli('triage', self.root, '--focus')
        self.assertEqual(view['focus']['levels'], {'unknown': 1, 'error': 1})
        self.assertEqual(view['focus']['actors'], {'log': 1, 'runner': 1})
        self.assertEqual(view['gaps'], {'missing': 1})
        (self.root / 'report.log').write_text('error: ' + PRIVATE)
        view = self.cli('triage', self.root, '--focus')
        self.assertEqual(view['focus']['levels'], {'error': 2})
        self.assertEqual(view['signal']['actor'], 'log')

    def test_triage_never_infers_verdict_or_joins_unrelated_phases(self):
        self.log.write_text('error: ' + PRIVATE + '\n')
        partial = self.cli('triage', self.root)
        self.assertIsNone(partial['facts']['reportedPassed'])
        self.assertEqual(partial['evidence'], 'file-metadata-only')
        self.report['commands'].append(dict(name='verify'))
        self.report['results'].append(dict(name='verify', exitCode=101, elapsedMs=25))
        self.report['passed'] = False
        write(self.path, self.report)
        view = self.cli('triage', self.root)
        self.assertEqual(view['signal']['phase'], 'verify')
        self.assertEqual(view['gaps'], {'missing': 1})
        (self.root / 'verify.log').write_text('test x::y ... FAILED\n')
        view = self.cli('triage', self.path)
        self.assertEqual(view['signal']['test'], 'x::y')
        self.assertEqual(view['commandResult']['exitCode'], 101)

    def test_raw_log_line_filter_never_returns_text_or_mixes_sources(self):
        self.log.write_text('warning: ' + PRIVATE + '\nerror: ' + PRIVATE + '\n')
        row, = self.cli('events', self.log, '--lines', 2, 2)['events']
        self.assertEqual((row['line'], row['level']), (2, 'error'))
        self.cli('events', self.log, '--timeline', fail=True)
        self.cli('events', self.root, '--lines', 1, 2, fail=True)

    def test_delta_keeps_local_growth_and_full_new_log_or_report(self):
        before = self.cli('summary', self.root)
        quiet = self.delta(self.root, before, '--until-report')
        self.assertEqual((quiet['observation'], quiet['delta']), ('timeout', {}))
        self.log.write_text(PRIVATE)
        progress = self.delta(self.root, before, '--until-report')
        self.assertEqual((progress['observation'], progress['files']), ('timeout', 1))
        self.assertNotIn('delta', progress)
        result = self.delta(self.root, before)
        self.assertEqual(result['observation'], 'new-log')
        self.assertNotIn('delta', result)
        self.log.write_text(PRIVATE * 2)
        delta = self.delta(self.root, result)['delta']
        self.assertIn('snapshot', delta)
        write(self.path, self.report)
        report = self.delta(self.root, result)
        self.assertEqual(report['observation'], 'report')
        self.assertTrue(report['reportedPassed'])

    def test_partial_then_new_log_and_report(self):
        view = self.cli('watch', self.root, '--seconds', 0)
        self.assertEqual(view['observation'], 'unchanged')
        self.assertIsNone(view['reportedPassed'])
        with patch('time.sleep', side_effect=lambda _: self.log.write_text(PRIVATE)):
            view = self.cli('watch', self.root)
        self.assertEqual(view['observation'], 'new-log')
        self.assertIsNone(view['reportedPassed'])
        with patch('time.sleep', side_effect=lambda _: write(self.path, self.report)):
            view = self.cli('watch', self.root)
        self.assertEqual(view['observation'], 'report')
        self.assertTrue(view['reportedPassed'])
        self.assertFalse(view['releaseValidated'])
        self.assertFalse(view['endToEnd'])

    def test_wait_for_report_skips_new_logs_and_preserves_failed_verdict(self):
        before = self.cli('summary', self.root)
        self.log.touch()
        self.report.update(passed=False, blockedBefore='test')
        self.report['commands'].append(dict(name='test'))
        steps = iter([(self.root / 'next.log').touch, lambda: write(self.path, self.report)])
        with patch('time.sleep', side_effect=lambda _: next(steps)()) as sleep:
            result = self.cli('watch', self.root, '--until-report', '--after', before['changeToken'])
        self.assertEqual(sleep.call_count, 2)
        self.assertEqual(result['observation'], 'report')
        self.assertFalse(result['reportedPassed'])
        self.assertEqual(result['blockedBefore'], 'test')

    def test_wait_rechecks_incomplete_json_once_on_the_same_file(self):
        args = ('watch', self.root, '--until-report')
        self.path.write_text('{')
        with patch('time.sleep') as sleep:
            self.cli(*args, '--seconds', 0, fail=True)
            sleep.assert_not_called()
            self.cli(*args, fail=True)
            sleep.assert_called_once()
        with patch('time.sleep', side_effect=lambda _: write(self.path, self.report)):
            self.assertTrue(self.cli(*args)['reportedPassed'])
        self.path.write_text('{')
        replacement = self.root / 'replacement'
        write(replacement, self.report)
        with patch('time.sleep', side_effect=lambda _: replacement.replace(self.path)):
            self.assertEqual(self.cli(*args, fail=True)['error'], 'source-changed')

    def test_wait_for_report_has_one_deadline_and_rejects_disappearing_logs(self):
        args = ('watch', self.root, '--until-report', '--seconds', 2)
        with patch('time.monotonic', side_effect=[10, 10, 11, 12]), \
                patch('time.sleep', side_effect=lambda _: self.log.touch()):
            result = self.cli(*args)
        self.assertEqual(result['observation'], 'timeout')
        self.assertEqual(result['files'], 1)
        self.assertIsNone(result['reportedPassed'])
        with patch('time.sleep', side_effect=lambda _: self.log.unlink()):
            self.assertEqual(self.cli(*args, fail=True)['error'], 'log-disappeared')
        state = self.root / 'state.json'
        write(state, state_fixture())
        self.cli('watch', state, '--seconds', 0, '--until-report', fail=True)

    def test_watch_between_calls_ignores_growth_and_binds_directory(self):
        self.log.write_text('a')
        before = self.cli('summary', self.root)
        self.log.write_text('ab')
        args = ('--seconds', 0, '--after', before['changeToken'])
        self.assertEqual(self.cli('watch', self.root, *args)['observation'], 'unchanged')
        other = self.root.parent / 'local-other'
        other.mkdir()
        write(other / 'report.json', self.report)
        self.cli('watch', other, *args, fail=True)
        (self.root / 'next.log').touch()
        with patch('sys.stdin') as stream:
            stream.buffer.read.return_value = encode(before).encode()
            view = self.cli('watch', self.root, '--seconds', 0, '--from-summary')
        self.assertEqual(view['observation'], 'new-log')
        self.log.unlink()
        self.cli('watch', self.root, *args, fail=True)
        self.cli('watch', self.root, '--seconds', 0, '--after', view['changeToken'], fail=True)

    def test_missing_log_and_snapshot_change(self):
        write(self.path, self.report)
        view = self.cli('summary', self.path)
        self.assertEqual(view['firstMissing'], ['build'])
        self.log.write_text('warning: ' + PRIVATE)
        self.cli('events', self.root, '--snapshot', view['snapshot'], fail=True)
        self.assertEqual(self.cli('summary', self.root)['missingLogs'], 0)

    def test_failure_markers_without_message_text(self):
        self.report['passed'] = False
        self.report['results'][0]['exitCode'] = 101
        write(self.path, self.report)
        self.log.write_text('error[E0123]: ' + PRIVATE + '\ntest a::b ... FAILED\n'
                            'test result: FAILED. 0 passed; 1 failed; 0 ignored;')
        self.assertEqual(self.cli('summary', self.path)['firstFailed'], ['build'])
        row, = self.cli('events', self.root, '--actor', 'log', '--group')['events']
        self.assertEqual(row['code'], 'E0123')
        row, = self.cli('events', self.root, '--actor', 'libtest', '--status', 'failed')['events']
        self.assertEqual((row['test'], row['line']), ('a::b', 2))

    def test_blocked_and_inconsistent_plan(self):
        self.report.update(results=[], blockedBefore='build')
        write(self.path, self.report)
        self.cli('summary', self.root, fail=True)
        self.report['passed'] = False
        write(self.path, self.report)
        self.assertEqual(self.cli('summary', self.root)['blockedBefore'], 'build')
        self.report['blockedBefore'] = 'other'
        write(self.path, self.report)
        self.cli('summary', self.root, fail=True)

    def test_unsafe_sources(self):
        write(self.path, self.report)
        self.log.symlink_to(self.path)
        self.cli('summary', self.root, fail=True)
        self.report['commands'][0]['name'] = self.report['results'][0]['name'] = '../escape'
        write(self.path, self.report)
        self.cli('summary', self.root, fail=True)


if __name__ == '__main__':
    unittest.main()
