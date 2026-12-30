"""Observation journals and attempt tracking. Run through test-wb.py."""
import json
from pathlib import Path
import tempfile
from unittest.mock import patch
import uuid

import wb
from wb_diag import attempt_delta, observations, query
from wb_diag.common import DiagnosticError, digest, encode
from wb_test_support import CliCase, PRIVATE, state_fixture, write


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

    def test_totals_keep_clock_range_and_partial_tail_without_advancing(self):
        self.append(atMs=100)
        self.append(atMs=300)
        with self.path.open('ab') as stream:
            stream.write(b'{')
        result = self.cli('events', self.path, '--totals', '--status', 'running', '--lines', 1, 2)
        self.assertTrue(result['incompleteTail'])
        self.assertEqual((result['matched'], result['earliestMs'], result['latestMs']), (2, 100, 500))
        self.assertNotIn('afterObservation', result)
        self.assertNotIn('nextCursor', result)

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
        window = self.follow(self.path, quiet)
        self.assertEqual(window['order'], 'consecutive-lines')
        self.assertEqual(window['intervals'], 1)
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
        result = self.cli(*args, *changes)
        self.assertEqual(result['matched'], 1)
        self.assertEqual(len(result['events']), 1)
        row = result['events'][0]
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
