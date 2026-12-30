"""Timing and overlap checks inherited by OfflineTests in test-wb.py."""
import json
from unittest.mock import patch

from wb_diag import cost
from wb_diag.common import DiagnosticError
from wb_test_support import native_fixture, seal, write


class CostCases:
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
