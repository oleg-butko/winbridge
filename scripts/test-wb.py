"""Offline checks for the agent CLI, never issue Windows commands."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
import uuid
from unittest.mock import patch

import wb
from wb_cargo_cases import CargoCases
from wb_catalog_cases import IndexTests, TestReviewTests
from wb_cost_cases import CostCases
from wb_observation_cases import ObservationTests
from wb_plan_cases import CheckPlanTests
from wb_test_support import CliCase, PRIVATE, native_fixture, seal, state_fixture, write
from wb_diag import brief, guide, query, session_review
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


class GuideTests(CliCase):
    def test_complete_topics_reconstruct_manual_including_fenced_headings(self):
        path = guide.ROOT / guide.MANUAL
        if not path.exists():
            self.skipTest('source export omits documentation')
        index = guide.render(None)
        pieces = []
        for key, title in guide.TOPICS.items():
            self.assertIn(f'{key}  {title}\n', index)
            text = guide.render(key)
            self.assertLessEqual(len(text.encode()), 8192)
            header, body = text.split('\n', 1)
            self.assertIn(guide.MANUAL, header)
            self.assertEqual(body.splitlines()[0].lstrip('# '), title)
            self.assertEqual(body.count('```') % 2, 0)
            pieces.append(body)
        self.assertEqual(''.join(pieces).encode(), path.read_bytes())

    def test_no_partial_fences_path_selection_or_oversize_output(self):
        with tempfile.TemporaryDirectory() as tmp, patch.object(guide, 'ROOT', Path(tmp)), \
                patch.object(guide, 'TOPICS', {'one': 'Первый', 'two': 'Второй'}):
            path = Path(tmp) / guide.MANUAL
            path.parent.mkdir(parents=True)
            block = '## Первый\n```bash\n## Второй\n```\n'
            path.write_text(block + '## Второй\n' + PRIVATE)
            self.assertEqual(guide.render('one').split('\n', 1)[1], block)
            self.cli('guide', '../' + PRIVATE, fail=True)
            for bad in ('```\n', '## Второй\n', 'я' * 4096):
                path.write_text(block + '## Второй\n' + PRIVATE + '\n' + bad)
                self.cli('guide', 'two', fail=True)
            path.unlink()
            self.cli('guide', fail=True)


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

    def test_compact_brief_only_references_visible_whole_local_updates(self):
        update = ['**TEST-205**', 'Do not repeat Start. ' * 8]
        lines = ['# handoff', '', *update, '', 'open issue']
        index = {}
        full, _ = brief.excerpt('docs/handoff.md', lines, None, 1024, handoff=index)
        self.assertIn(update[1].strip(), full)
        roadmap = ['# roadmap', '', 'different', '', *update, '', 'pending']
        text, _ = brief.excerpt('docs/roadmap.md', roadmap, None, 1024, handoff=index)
        self.assertIn('5–6 совпадают с docs/handoff.md:3–4', text)
        self.assertIn('pending', text)
        self.assertNotIn('repeat Start', text)
        for rows in (roadmap[:6] + ['new warning'], roadmap[:5] + [update[1] + '!'],
                     ['```', '', *update, '', '```']):
            visible, _ = brief.excerpt('docs/roadmap.md', rows, None, 1024, handoff=index)
            self.assertIn('repeat Start', visible)
        longer = roadmap[:6] + ['new warning']
        budget = sum(len(line.encode()) + 1 for line in longer[:6])
        truncated, limited = brief.excerpt('docs/roadmap.md', longer, None, budget, handoff=index)
        self.assertTrue(limited)
        self.assertIn('repeat Start', truncated)
        self.assertIn('docs/roadmap.md:7–7', truncated)

    def test_compact_brief_after_does_not_reference_hidden_or_peer_text(self):
        with tempfile.TemporaryDirectory() as name, patch.object(brief, 'ROOT', Path(name)):
            docs = Path(name) / 'docs'
            docs.mkdir()
            update = '**session**\n' + 'hold this attempt ' * 8
            local = docs / 'handoff.md'
            roadmap = docs / 'roadmap.md'
            local.write_text(update)
            roadmap.write_text(update)
            sections = (('docs/handoff.md', None, 1024), ('docs/roadmap.md', None, 1024))
            peers = {}
            with patch.object(brief, 'SECTIONS', sections), patch.object(brief, 'git_brief', return_value=('git', peers)):
                full = brief.render()
                compact = brief.render(compact=True)
                token = compact.splitlines()[-1].split()[1]
                self.assertEqual(full.splitlines()[-1], compact.splitlines()[-1])
                self.assertEqual(compact.count('**session**'), 1)
                self.assertEqual(full.count('**session**'), 2)
                peers['origin/peer'] = update
                roadmap.write_text(update + '\n\nnew')
                change = brief.render(after=token, compact=True)
                self.assertNotIn('совпадают', change)
                self.assertEqual(change.count('**session**'), 2)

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


class OfflineTests(CargoCases, CostCases, CliCase):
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

    def test_totals_cover_all_matches_and_keep_unknown_time(self):
        native_fixture(self.result, passed=False, count=25)
        args = ['events', self.result, '--level', 'warning', '--level', 'error']
        raw = self.cli(*args, '--limit', 100, '--max-bytes', 65536)
        result = self.cli(*args, '--totals', '--snapshot', raw['snapshot'], '--max-bytes', 1024)
        self.assertEqual(result['matched'], len(raw['events']))
        self.assertEqual(result['levels'], {'warning': 25, 'error': 2})
        self.assertEqual(result['unknownTime'], 26)
        self.assertEqual(result['earliestMs'], result['latestMs'])
        self.assertIsNotNone(result['earliestMs'])
        self.assertEqual(result['coverage'], raw['coverage'])
        self.assertFalse(result['live'])
        self.assertNotIn('events', result)
        empty = self.cli(*args, '--totals', '--actor', 'cargo', '--since', '2026-01-01T00:00:00Z')
        self.assertEqual((empty['matched'], empty['excludedUnknownTime']), (0, 25))
        self.assertIsNone(empty['earliestMs'])
        self.assertEqual(empty['levels'], {})
        self.cli(*args, '--totals', '--snapshot', '0' * 64, fail=True)

    def test_totals_reject_page_controls(self):
        native_fixture(self.result)
        for flags in (['--cursor', 'bad'], ['--after-observation', 'bad'], ['--limit', 20],
                      ['--compact'], ['--tail', 1]):
            error = self.cli('events', self.result, '--totals', *flags, fail=True)
            self.assertEqual(error['error'], 'totals-cannot-page')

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
        self.assertEqual(self.cli(*args, fail=True)['error'], 'different-attempt')
        write(self.state, state | {'createdAt': 2, 'updateId': token.split('.')[1]})
        self.assertEqual(self.cli(*args, fail=True)['error'], 'different-attempt')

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
