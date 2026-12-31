"""Local check reports, logs and wait semantics. Run through test-wb.py."""
from unittest.mock import patch

from wb_diag import query
from wb_diag.common import digest, encode
from wb_test_support import CliCase, PRIVATE, native_fixture, state_fixture, write


class LocalTests(CliCase):
    def setUp(self):
        self.root = self.temp_root() / 'local-203'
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
