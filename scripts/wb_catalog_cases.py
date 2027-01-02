"""Index and saved test review suites. Run through test-wb.py."""
from concurrent.futures import ThreadPoolExecutor
import json
from unittest.mock import patch

from wb_diag import catalog, cost, query, run_task
from wb_diag.common import DiagnosticError, encode, script
from wb_test_support import CliCase, PRIVATE, native_fixture, seal, write


class CatalogCase(CliCase):
    def setUp(self):
        self.root = self.temp_root()
        self.enterContext(patch.object(catalog, 'ROOT', self.root))
        self.enterContext(patch.object(run_task, 'ROOT', self.root))


class TestReviewTests(CatalogCase):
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

    def updater_case(self, index, status, mode='full', *, incomplete=False):
        path = self.result(index, [('supervisor::tests::case', status)], mode=mode, incomplete=incomplete)
        report = json.loads((path / 'report.json').read_bytes())
        report['commands'][0]['name'] = 'updater-unit-tests'
        write(path / 'report.json', report)
        seal(path)
        return path

    def task_receipts(self, ref, commit='b'*40):
        run = ref[1:]
        folder = self.root / '.winbridge/updater-dev' / run
        folder.mkdir(parents=True)
        task = '12345678-1234-1234-1234-123456789abc'
        script_body = (f"$peer='K:\\VMs\\shared\\WinBridge\\updater-dev\\{run}\\result'\n"
                       f"'{64*'a'}'\n-Mode 'full'\n{PRIVATE}")
        submission = dict(idempotencyKey='updater-dev-' + run, command=dict(
            kind='direct', executable='pwsh.exe', arguments=['-NoProfile', '-NonInteractive', '-Command', script_body]))
        context = dict(instanceId=PRIVATE, journalIncarnation=1)
        request = dict(requestContractVersion=2, context=context, request=dict(method='submit', request=submission))
        info = dict(schemaVersion=1, taskId=None, mode='full', source=dict(sourceCommit=commit, archiveSha256='a'*64),
                    reportDirectory=f'/mnt/hgfs/shared/WinBridge/updater-dev/{run}/result')
        events = [dict(sequence=i, status=status, summary=PRIVATE)
                  for i, status in enumerate(['queued', 'running', 'running', 'failed'], 1)]
        accepted = dict(taskId=task, submission=submission, status='queued', events=events[:1])
        reply = dict(requestContractVersion=2, context=context, outcome='responded',
                     response=dict(kind='task', task=accepted))
        for name, obj in zip(run_task.FILES, (request, info, reply, dict(info, taskId=task),
                                              dict(accepted, status='failed', exitCode=1, events=events))):
            write(folder / name, obj)
        return folder

    def test_investigate_context_bound_worker_code_and_adjacent_results(self):
        path = self.result(1, [('before', 'ok'), ('sample::tests::fail', 'FAILED'), ('after', 'ignored')])
        report = json.loads((path / 'report.json').read_bytes())
        report['commands'][0]['name'] = 'updater-unit-tests'
        write(path / 'report.json', report)
        seal(path)
        ref = catalog.add([path], with_tests=True)['refs'][0]
        self.task_receipts(ref)
        args = ('investigate', '--run', ref, '--context', '--code', 'HEAD', '--test-prefix', 'sample::')
        with patch('wb_diag.failure_source.locate', return_value=dict(status='hint')) as locate, \
                patch.object(catalog, 'decode', wraps=catalog.decode) as decode:
            answer = self.cli(*args)
            self.assertEqual(decode.call_count, 1)
            locate.assert_called_once_with('HEAD', 'sample::tests::fail', False)
        worker = answer['worker']
        self.assertEqual(worker, self.cli('run-task', ref))
        self.assertEqual(worker['states'], ['queued', 'running', 'failed'])
        self.assertFalse(worker['reportContentVerified'] or worker['live'] or worker['releaseValidated'])
        self.assertEqual(answer['selected']['matched'], 1)
        tests = answer['context']['libtest']
        self.assertEqual(tests['counts'], dict(ok=1, failed=1, ignored=1))
        self.assertEqual([row['test'] for row in tests['adjacentResults']], ['before', 'after'])
        mark = answer['selected']['snapshot']
        plain = self.cli('investigate', '--context', '--run', ref, '--snapshot', mark)
        self.assertEqual(plain['context'], answer['context'])
        self.assertEqual(self.cli('investigate', '--run', ref, '--snapshot', '0'*64, fail=True)['error'],
                         'source-changed')
        self.cli('investigate', '--snapshot', mark, fail=True)

    def test_investigate_context_receipt_pins_code_after_head_moves(self):
        from wb_diag import check_plan
        from wb_plan_cases import CheckPlanTests
        repo = self.temp_root()
        self.enterContext(patch.object(check_plan, 'ROOT', repo))
        git = CheckPlanTests.git_at
        git(repo, 'init', '-q', '--template=', '-b', 'main')
        source = repo / 'apps/update/src/supervisor.rs'
        source.parent.mkdir(parents=True)
        source.write_text('mod tests {\n#[test]\nfn case() { assert!(old()); }\n}\n')
        git(repo, 'add', '-A')
        git(repo, 'commit', '-qm', 'requested')
        commit = git(repo, 'rev-parse', 'HEAD')
        path = self.updater_case(1, 'FAILED')
        ref = catalog.add([path], with_tests=True)['refs'][0]
        self.task_receipts(ref, commit)
        source.write_text(source.read_text().replace('old()', 'new()'))
        git(repo, 'commit', '-qam', 'newer')
        bound = self.cli('investigate', '--code', 'receipt', '--body')
        self.assertEqual(bound['worker']['ref'], bound['selected']['ref'])
        self.assertEqual(bound['code']['lines'], ['fn case() { assert!(old()); }'])
        self.assertTrue(bound['code']['matchesRequestedCommit'])
        self.assertFalse(bound['code']['sameBuildVerified'])
        newer = self.cli('investigate', '--context', '--code', 'HEAD', '--body')
        self.assertFalse(newer['code']['matchesRequestedCommit'])
        self.assertEqual(newer['code']['lines'], ['fn case() { assert!(new()); }'])

    def test_investigate_context_never_substitutes_receipts_or_upgrades_gaps(self):
        first = self.updater_case(1, 'FAILED')
        ref = catalog.add([first])['refs'][0]
        self.task_receipts('@20261229-131558-00000002')
        view = self.cli('investigate', '--context')
        self.assertEqual(view['worker']['state'], 'no-local-receipts')
        with patch('wb_diag.failure_source.locate', side_effect=AssertionError('unexpected fallback')):
            self.assertEqual(self.cli('investigate', '--code', 'receipt')['code']['status'], 'no-accepted-commit')
        self.assertEqual(view['context']['libtest'], dict(coverage='failures-only', recordedFailures=1))
        report = self.cli('investigate', '--context', '--phase', 'report')
        self.assertEqual(report['context']['binding'], 'report-only')
        incomplete = self.updater_case(3, 'FAILED', incomplete=True)
        catalog.add([incomplete], with_tests=True)
        broken = self.cli('investigate', '--context', '--actor', 'runner')
        self.assertEqual(broken['context']['libtest']['coverage'], 'incomplete-arrivals')
        self.assertNotIn('context', self.cli('investigate', '--context', '--run', ref, '--phase', 'other'))
        self.assertNotIn('worker', self.cli('investigate', '--run', ref))

    def test_investigate_context_uses_intervals_and_command_identity(self):
        path = self.root / '20261229-131558-00000004/result'
        path.parent.mkdir()
        native_fixture(path, count=5, passed=False)
        report = json.loads((path / 'report.json').read_bytes())
        for item, (start, duration) in zip(report['commands'], [(2, 5000), (0, 2000), (4, 1200), (7, 1000), (None, 1)]):
            item['startedAt'] = f'2026-12-29T00:00:0{start}Z' if start is not None else None
            item['elapsedMs'] = duration
        write(path / 'report.json', report)
        seal(path)
        catalog.add([path])
        result = self.cli('investigate', '--context', '--actor', 'runner', '--since', '2026-12-29T00:00:06Z')
        ctx = result['context']
        self.assertEqual(ctx['interval']['overlaps'], [dict(command=2, phase='command-2', overlapMs=1200, exitCode=0)])
        self.assertEqual(ctx['interval']['untimed'], 1)
        self.assertEqual(ctx['cargo'], dict(levels=dict(warning=1), untimed=1))
        self.assertEqual(result['selected']['matched'], 1)
        untimed = self.cli('investigate', '--context', '--phase', 'command-4', '--level', 'warning')
        self.assertEqual(untimed['context']['interval'], dict(status='missing-anchor-time'))

    def test_run_task_rejects_mixed_identity_and_tracks_missing_receipts(self):
        ref = '@20261229-131558-00000001'
        folder = self.task_receipts(ref)
        self.cli('run-task', '@../bad', fail=True)
        self.cli('run-task', ref)
        with self.assertRaisesRegex(DiagnosticError, 'run-metadata-mismatch'):
            run_task.read(ref, 'updater-dev')
        for name, path, value in [
                ('request', 'request.request.idempotencyKey', 'wrong'),
                ('run-info', 'reportDirectory', 'wrong'),
                ('accepted-run-info', 'source.archiveSha256', 'c'*64),
                ('acceptance', 'context.journalIncarnation', True),
                ('acceptance', 'response.task.taskId', 'wrong'),
                ('terminal', 'submission.idempotencyKey', 'wrong'),
                ('terminal', 'taskId', 'wrong'), ('terminal', 'exitCode', True),
                ('terminal', 'events', [dict(sequence=1, status='failed')])]:
            with self.subTest(name=name, path=path):
                target = folder / (name + '.json')
                original = target.read_bytes()
                data = row = json.loads(original)
                *keys, key = path.split('.')
                for part in keys:
                    row = row[part]
                row[key] = value
                write(target, data)
                self.cli('run-task', ref, fail=True)
                target.write_bytes(original)
        terminal = folder / 'terminal.json'
        terminal.unlink()
        terminal.symlink_to('acceptance.json')
        self.assertEqual(self.cli('run-task', ref, fail=True)['error'], 'unsafe-receipt')
        terminal.unlink()
        self.assertEqual(self.cli('run-task', ref)['state'], 'no-terminal-receipt')
        (folder / 'accepted-run-info.json').unlink()
        self.assertEqual(self.cli('run-task', ref)['state'], 'acceptance-unconfirmed')

    def test_investigate_code_single_scan_and_pinned_history(self):
        from wb_diag import failure_source, investigate
        paths = [self.updater_case(1, 'FAILED', 'updater-dev'), self.updater_case(2, 'ok'),
                 self.updater_case(3, 'ok', incomplete=True), self.result(4, [('another', 'FAILED')])]
        refs = catalog.add(paths, with_tests=True)['refs']
        locate = self.enterContext(patch.object(failure_source, 'locate', return_value=dict(status='hint')))
        args = ('investigate', '--code', 'HEAD', '--body')
        with patch.object(catalog, 'decode', wraps=catalog.decode) as decoded, \
                patch.object(catalog, 'scan', wraps=catalog.scan) as scan:
            answer = self.cli(*args)
            self.assertEqual(decoded.call_count, 4)
            self.assertEqual(scan.call_count, 1)
        locate.assert_called_once_with('HEAD', 'supervisor::tests::case', True)
        self.assertFalse(answer['code']['sameBuildVerified'])
        self.assertEqual(answer['selected']['ref'], refs[0])
        hist = answer['testHistory']
        self.assertEqual(hist['latestKnownByMode']['full'], dict(ref=refs[1], outcome='ok'))
        self.assertEqual(hist['latestKnownByMode']['updater-dev'], dict(ref=refs[0], outcome='failed'))
        self.assertEqual(hist['unknownReasons'], {'command-absent': 1, 'incomplete-arrivals': 1})
        self.assertEqual(hist['newerNamesSameMode'], {})
        self.assertEqual(hist['countsByMode'], self.cli('test-history', 'updater-unit-tests',
                                                        'supervisor::tests::case')['countsByMode'])
        with patch.object(investigate.OutcomeWindow, '__init__',
                          lambda w: vars(w).update(rows=[], remaining=0)):
            self.assertEqual(self.cli(*args), answer)
        with patch.object(catalog, 'decode', wraps=catalog.decode) as decoded:
            pin = self.cli(*args, '--run', refs[0])
            self.assertEqual(decoded.call_count, 4)
        self.assertTrue(pin['testHistory']['includesSelected'])
        self.assertEqual(pin['scanned'], 1)
        self.assertEqual(pin['selected'], answer['selected'])
        short = self.cli(*args, '--run', refs[0], '--limit', 2)
        self.assertFalse(short['testHistory']['includesSelected'])
        self.assertEqual(short['testHistory']['nextBefore'], refs[2])
        self.assertEqual(short['selected'], pin['selected'])
        locate.reset_mock()
        for ref in refs[1:]:
            empty = self.cli(*args, '--run', ref)
            self.assertEqual(empty['code']['status'], 'no-matching-failure')
            self.assertIsNone(empty['selected'])
        locate.assert_not_called()

    def test_investigate_code_filters_and_unextended_runs(self):
        path = self.updater_case(1, 'FAILED')
        ref = catalog.add([path])['refs'][0]
        args = ('investigate', '--code', '12345678')
        with patch('wb_diag.failure_source.locate', return_value=dict(status='revision-unavailable')):
            self.assertEqual(self.cli(*args)['code']['status'], 'revision-unavailable')
            empty = self.cli(*args, '--test-prefix', 'supervisor::')
            self.assertEqual(empty['withoutTestDetails'], 1)
            self.assertIsNone(empty['selected'])
            catalog.add([path], with_tests=True)
            self.assertEqual(self.cli(*args, '--test-prefix', 'supervisor::')['selected']['ref'], ref)
        for key, value in [('--actor', 'runner'), ('--phase', 'other'), ('--status', 'ok'),
                           ('--level', 'warning'), ('--run', '@bad'), ('--run', ref[:-1] + '2')]:
            self.cli(*args, key, value, fail=True)
        self.cli('investigate', '--body', fail=True)
        self.cli('investigate', '--code', 'HEAD^', fail=True)
        for key, value in [('--limit', 0), ('--before', 'bad')]:
            self.cli('investigate', '--run', ref, key, value, fail=True)
        outside = self.cli('investigate', '--run', ref, '--since', '2027-01-01T00:00:00Z')
        self.assertIsNone(outside['selected'])

    def test_investigate_one_transaction_exact_history_and_context(self):
        cases = [self.result(1, [('a', 'FAILED')]),
                 self.result(2, [('a', 'FAILED'), ('a::extra', 'ok')]),
                 self.result(3, [('a', 'ok')], mode='updater-dev'),
                 self.result(4, [('a', 'ignored')]),
                 self.result(5, [('other', 'ok')])]
        refs = catalog.add(cases, with_tests=True)['refs']
        with patch.object(catalog, 'database', wraps=catalog.database) as opened:
            result = self.cli('investigate')
            opened.assert_called_once_with()
        selected = result['selected']
        self.assertEqual((result['matchingRuns'], selected['ref']), (2, refs[1]))
        self.assertEqual(selected['signal'], self.cli('triage', refs[1], '--auto')['signal'])
        self.assertEqual(selected['commandContext']['exitCode'], 1)
        self.assertFalse(result['live'] or result['sourceRechecked'] or result['releaseValidated'])
        history = result['testHistory']
        self.assertEqual(history['countsByMode'], self.cli('test-history', 'command-0', 'a')['countsByMode'])
        self.assertEqual(history['newerNamesSameMode'], {'ignored': 1, 'unknown': 1})
        self.assertEqual(history['unknownReasons'], {'name-absent': 1})
        self.assertEqual(self.follow(refs[1], selected)['snapshot'], selected['snapshot'])
        self.assertEqual(self.follow(refs[2], selected, fail=True)['error'], 'source-changed')

    def test_investigate_prefix_exposes_gaps_and_uses_only_matching_signal(self):
        failed = self.result(1, [('other', 'FAILED'), ('area::one', 'FAILED')])
        incomplete = self.result(2, [('area::two', 'ok')], incomplete=True)
        unindexed = self.result(3, [('area::three', 'FAILED')])
        catalog.add([unindexed])
        catalog.add([failed, incomplete], with_tests=True)
        args = ('investigate', '--test-prefix', 'area::', '--actor', 'libtest', '--status', 'failed')
        first = self.cli(*args, '--limit', 2)
        self.assertEqual((first['selected'], first['more'], first['withoutTestDetails'],
                          first['incompleteArrivals']), (None, True, 1, 1))
        last = self.cli(*args, '--limit', 2, '--before', first['nextBefore'])
        self.assertFalse(last['more'])
        self.assertEqual(last['scanned'], 1)
        chosen = last['selected']
        self.assertEqual(chosen['signal']['test'], 'area::one')
        self.assertEqual(self.follow(chosen['ref'], chosen)['matched'], 1)
        self.assertEqual(last['testHistory']['countsByMode']['full']['failed'], 1)
        self.cli('investigate', '--test-prefix', '../bad', fail=True)

    def test_investigate_maximum_window_and_long_names(self):
        name = 'a' * 320
        paths = [self.result(i, [(name, 'FAILED')]) for i in range(33)]
        for path in paths:
            report = json.loads((path / 'report.json').read_bytes())
            report['commands'][0]['name'] = '-' + 'b' * 95
            write(path / 'report.json', report)
            seal(path)
        catalog.add(paths[:32], with_tests=True)
        catalog.add(paths[32:], with_tests=True)
        args = ('investigate', '--test-prefix', name, '--limit', 32)
        page = self.cli(*args)
        self.assertLessEqual(len(encode(page)) + 1, 4096)
        self.assertEqual(page['matchingRuns'], 32)
        self.assertEqual(page['testHistory']['countsByMode']['full']['failed'], 32)
        self.follow(page['selected']['ref'], page['selected'])
        end = self.cli(*args, '--before', page['nextBefore'])
        self.assertEqual((end['matchingRuns'], end['more']), (1, False))
        self.assertEqual(end['selected']['ref'], '@' + paths[0].parent.name)

    def test_investigate_detects_corruption_after_first_match(self):
        paths = [self.result(i, [('x', 'FAILED')]) for i in (1, 2)]
        refs = catalog.add(paths, with_tests=True)['refs']
        with catalog.database(write=True) as db:
            db.execute("UPDATE test_arrivals SET data=X'7B7D' WHERE run=?", (refs[0][1:],))
        self.assertEqual(self.cli('investigate', fail=True)['error'], 'index-corrupt')
        self.assertEqual(self.cli('investigate', '--limit', 1)['selected']['ref'], refs[1])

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
                     ('catalog', '--test-prefix', 'a'), ('investigate', '--test-prefix', 'a'),
                     ('test-history', 'command-0', 'area::a')]:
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


class IndexTests(CatalogCase):
    def setUp(self):
        super().setUp()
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

    def test_investigate_filters_and_time_gaps_do_not_broaden_selection(self):
        native_fixture(self.source, passed=False)
        catalog.add([self.source])
        self.source.rename(self.root / 'unmounted')
        args = ('investigate', '--level', 'warning', '--actor', 'cargo', '--phase', 'command-1')
        selected = self.cli(*args)['selected']
        self.assertEqual(self.cli(*args, '--run', selected['ref'])['selected'], selected)
        self.assertEqual((selected['signal']['phase'], selected['signal']['actor']), ('command-1', 'cargo'))
        self.assertEqual(selected['commandContext']['exitCode'], 0)
        self.assertNotIn('testHistory', self.cli(*args))
        timed = self.cli(*args, '--since', '1970-01-01T00:00:00Z')
        self.assertEqual((timed['excludedUnknownTime'], timed['selected'], timed['more']), (1, None, False))
        error = self.cli('investigate', '--actor', 'runner')['selected']
        self.assertEqual(error['signal']['exitCode'], 1)
        self.assertNotIn('commandContext', error)
        for flags in (['--limit', 0], ['--limit', 33], ['--before', '@bad'], ['--until', 'bad']):
            self.cli('investigate', *flags, fail=True)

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
        self.assertEqual(page['scanned'] + following['scanned'], 32)
        self.assertEqual(page['nextBefore'], page['runs'][-1]['ref'])
        self.assertLessEqual(len(encode(page['runs'])) + 512, 8192)
        self.assertGreater(len(encode(page['runs'] + following['runs'][:1])) + 512, 8192)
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
