"""Check effective CLI selection and fail-closed full-scenario admission."""
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
import zipfile
from unittest import mock
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parents[1]
loader = importlib.util.spec_from_file_location('updater_check', ROOT/'scripts/check-updater.py')
check = importlib.util.module_from_spec(loader)
loader.loader.exec_module(check)


class UpdaterDevelopmentChecks(unittest.TestCase):
    def test_focus_local_selection_matches_catalog_and_stays_diagnostic(self):
        selected = check.focus_plan('runtime-replacement')
        self.assertEqual(selected['catalogSha256'], hashlib.sha256(check.FOCUS_CATALOG.read_bytes()).hexdigest())
        self.assertFalse(selected['releaseValidated'])
        self.assertFalse(selected['endToEndUpdateValidated'])
        self.assertEqual(len(selected['expectedTests']), 9)
        self.assertEqual(len(selected['windowsOnlyTests']), 3)
        command, = selected['commands']
        args = command['arguments']
        self.assertEqual(args[args.index('--'):], ['--', '--exact', '--format=pretty', '--test-threads=1', *selected['expectedTests']])
        with self.assertRaises(ValueError):
            check.focus_plan('unknown')
        for flags in (['--mode', 'full'], ['--focus-plan', 'absent'], ['--observe', 'absent']):
            with mock.patch.object(sys, 'argv', ['runner', '--focus-group', 'runtime-replacement', *flags]), \
                    mock.patch('sys.stderr'):
                with self.assertRaises(SystemExit) as stopped:
                    check.main()
                self.assertEqual(stopped.exception.code, 2)

    def test_focus_recomputes_git_plan_and_keeps_review(self):
        from wb_diag import check_plan as planner
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(planner, 'ROOT', Path(tmp)):
            root = Path(tmp)
            def git(*args):
                subprocess.run(['git', '-C', tmp, *args], check=True, capture_output=True)
            git('init')
            path = root / planner.PHYSICAL
            path.parent.mkdir(parents=True)
            path.write_text('initial')
            catalog = root / planner.CATALOG
            catalog.parent.mkdir()
            catalog.write_bytes(check.FOCUS_CATALOG.read_bytes())
            def commit():
                git('add', '.')
                git('-c', 'user.name=test', '-c', 'user.email=test@example.org', 'commit', '-m', 'test')
            commit()
            git('tag', 'base')
            supervisor = root / 'apps/update/src/supervisor.rs'
            supervisor.write_text('changed timeout')
            git('add', 'apps/update/src/supervisor.rs')
            unrelated = planner.plan('base', [])
            self.assertFalse(unrelated['iteration']['automatic'])
            self.assertEqual(unrelated['iteration']['groups'], [])
            with self.assertRaises(ValueError):
                check.current_focus(unrelated, 'base', 'local')
            git('rm', '-f', 'apps/update/src/supervisor.rs')
            path.write_text('one')
            plan = planner.plan('base', [])
            selected = check.current_focus(plan, 'base', 'local')
            self.assertTrue(selected['checkPlan']['needsReview'])
            self.assertIn(planner.FULL, selected['checkPlan']['required'])
            check.recheck_focus(selected)
            with self.assertRaises(ValueError):
                check.current_focus(plan, 'base', 'windows')
            path.write_text('two')
            with self.assertRaises(ValueError):
                check.recheck_focus(selected)
            commit()
            plan = planner.plan('base', [])
            self.assertEqual(len(check.current_focus(plan, 'base', 'windows')['expectedTests']), 12)
            for change in [dict(required=[]), dict(iteration=dict(plan['iteration'], schemaVersion=0)),
                           dict(iteration=dict(plan['iteration'], automatic=1))]:
                with self.assertRaises(ValueError):
                    check.current_focus(dict(plan, **change), 'base', 'local')
            (root/'unknown').write_text('mixed')
            with self.assertRaises(ValueError):
                check.current_focus(planner.plan('base', []), 'base', 'local')

    def test_windows_focus_validates_frozen_args_and_exact_results(self):
        selected = check.focus_plan('runtime-replacement', 'windows')
        pin = dict(sourceCommit='a', archiveSha256='b', manifestSha256='c')
        meta = dict(source=pin, selection=selected, verifiedArchive=dict(pin, catalogSha256=selected['catalogSha256']))
        cmd = dict(selected['commands'][0], exitCode=0, stdout='runtime-replacement.jsonl')
        report = dict(validationMode='focus', platform='windows', passed=True, commands=[cmd],
                      catalogSha256=selected['catalogSha256'], manifestSha256='c',
                      runtimeApplied=False, windowsOpened=False, networkStarted=False,
                      releaseValidated=False, endToEndUpdateValidated=False)
        lines = ['test '+t+' ... ok' for t in selected['expectedTests']]
        lines.append('test result: ok. 12 passed; 0 failed; 0 ignored;')
        frozen = (b'',check.FOCUS_CATALOG.read_bytes(),check.PROFILES.read_bytes())
        with mock.patch.object(check, 'frozen_focus_bytes', return_value=frozen):
            def verify(rows):
                check.verify_windows_focus(report, meta, 'archive', {cmd['stdout']: '\r\n'.join(rows).encode()})
            verify(lines)
            meta['selection'] = check.focus_plan('supervisor-abort', 'windows')
            with self.assertRaises(ValueError):
                verify(lines)
            meta['selection'] = selected
            with self.assertRaises(RuntimeError):
                verify(lines[1:])
            with self.assertRaises(ValueError):
                cmd['arguments'].pop()
                verify(lines)

    def test_abort_manual_only_and_exact_on_both_platforms(self):
        group = 'supervisor-abort'
        catalog = json.loads(check.FOCUS_CATALOG.read_bytes())
        self.assertNotIn(group, catalog['areas'])
        for platform in ('local', 'windows'):
            selected = check.focus_plan(group, platform)
            self.assertEqual(selected['selection'], 'manual')
            self.assertEqual(selected['expectedTests'], [
                'supervisor::tests::lost_abort_reply_requires_exact_stopped_successor'])
            self.assertFalse(selected['releaseValidated'])
        catalog['groups'][group]['common'] = []
        with self.assertRaises(ValueError):
            check.focus_selection(group, 'windows', json.dumps(catalog), check.PROFILES.read_bytes())

    def test_wal_selection_excludes_ignored_comparison_and_stays_manual(self):
        group = 'journal-wal'
        prefix = 'journal::activation_finalization::verified_snapshot::parallel::tests::'
        for platform in ('local', 'windows'):
            selection = check.focus_plan(group, platform)
            self.assertEqual(selection['selection'], 'manual')
            self.assertEqual(selection['expectedTests'], [
                prefix + 'wal_commit_between_pins_discards_partial_set_before_any_work',
                prefix + 'wal_commit_after_last_pin_preserves_order_and_exact_coverage',
                prefix + 'reader_error_or_panic_joins_every_worker_and_discards_results',
            ])
        catalog = json.loads(check.FOCUS_CATALOG.read_bytes())
        catalog['areas'][group] = [group]
        with self.assertRaises(ValueError):
            check.focus_selection(group, 'local', json.dumps(catalog), check.PROFILES.read_bytes())

    def test_focus_requires_each_pass_exactly_once(self):
        text = 'test a ... ok\ntest b ... ok\ntest result: ok. 2 passed; 0 failed; 0 ignored;'
        check.verify_focus_output(text, ['b', 'a'])
        for output in ('', text.replace('test b', 'test a'), text.replace('test b', 'test c'),
                       text.replace('test b ... ok', ''), text.replace('2 passed', '0 passed'),
                       text.replace('a ... ok', 'a ... ignored'), text + '\n' + text):
            with self.assertRaises(RuntimeError):
                check.verify_focus_output(output, ['a', 'b'])

    def test_focus_rejects_bad_catalog(self):
        catalog = json.loads(check.FOCUS_CATALOG.read_bytes())
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'catalog.json'
            with mock.patch.object(check, 'FOCUS_CATALOG', path):
                for change in [dict(common=[]), dict(common=['--ignored']), dict(requires=['other']),
                               dict(common=['x::a', 'x::a']), dict(suite='other')]:
                    bad = copy.deepcopy(catalog)
                    bad['groups']['runtime-replacement'].update(change)
                    path.write_text(json.dumps(bad))
                    with self.assertRaises(ValueError):
                        check.focus_plan('runtime-replacement')

    def test_validation_allows_worker_with_normal_description_and_rejects_read_only(self):
        fixture = {'id': 'fixture', 'allowDirectCommands': True}
        info = dict(platform='windows', activeTaskCount=0, maintenanceAvailable=True,
                    runtimeValidation='Локальное выполнение, отмена и восстановление проверены на Windows',
                    controllerConnection={'state': 'connected'}, projects=[fixture])
        self.assertEqual(check.validation_project(info, 'fixture'), fixture)
        with self.assertRaisesRegex(ValueError, 'execution enabled'):
            check.validation_project(dict(info, maintenanceAvailable=False), 'fixture')
        with self.assertRaisesRegex(ValueError, 'direct commands enabled'):
            check.validation_project(info, 'snapshot-fixture')

    def test_local_runner_stops_before_next_stage_if_build_consumes_reserve(self):
        with tempfile.TemporaryDirectory() as d:
            output = Path(d)/'report'
            selected = dict(commands=[
                dict(name='build', executable='cargo', arguments=['build']),
                dict(name='tests', executable='cargo', arguments=['test']),
            ])
            free = iter([8, 8, 2, 2, 2])
            with mock.patch.object(check.shutil, 'disk_usage', side_effect=lambda _: SimpleNamespace(free=next(free)*1024**3)), \
                    mock.patch.object(check.subprocess, 'run', return_value=SimpleNamespace(returncode=0)) as run, \
                    mock.patch.object(check, 'check_compiled_schema', return_value=26):
                with self.assertRaisesRegex(RuntimeError, 'before tests'):
                    check.local_check(selected, output)
            self.assertEqual(run.call_count, 1)
            report = json.loads((output/'report.json').read_text())
            self.assertFalse(report['passed'])
            self.assertEqual(report['blockedBefore'], 'tests')
            self.assertEqual(report['results'][0]['availableBytesAfter'], 2*1024**3)
            self.assertFalse((output/'tests.log').exists())

    def test_actual_compiled_schema_guard_refuses_mixed_sdk_and_malformed_queries(self):
        good = dict(schemaVersion=1, kind='winbridge_updater_bootstrap_support',
                    queryContract=1, updaterJournalSchema=26, descriptor={'role':'updater'})
        check.verify_compiled_schema(good, 26)
        old = copy.deepcopy(good)
        old['updaterJournalSchema'] = 25
        check.verify_compiled_schema(old, 25)
        with self.assertRaises(ValueError):
            check.verify_compiled_schema(old, 26)
        for field, value in [('updaterJournalSchema', True), ('updaterJournalSchema', '26'),
                             ('updaterJournalSchema', None), ('updaterJournalSchema', 27),
                             ('kind', 'foreign'), ('queryContract', 2), ('queryContract', True),
                             ('schemaVersion', 2), ('schemaVersion', True), ('descriptor', {'role':'worker'})]:
            bad = copy.deepcopy(good)
            bad[field] = value
            with self.subTest(field=field, value=value), self.assertRaises(ValueError):
                check.verify_compiled_schema(bad, 26)

    def test_default_command_selects_only_worker_updater_and_helpers(self):
        result = subprocess.run([sys.executable, str(ROOT/'scripts/check-updater.py'), '--dry-run'],
                                check=True, capture_output=True, text=True)
        plan = json.loads(result.stdout)
        self.assertEqual(plan['mode'], 'updater-dev')
        self.assertEqual(plan['components'], ['worker','updater','fixture'])
        self.assertFalse(plan['desktop'])
        self.assertFalse(plan['endToEndUpdateValidated'])
        self.assertEqual({x['executable'] for x in plan['commands']}, {'cargo', sys.executable})
        for row in plan['commands']:
            self.assertNotIn('--workspace', row['arguments'])
            self.assertNotIn('winbridge-controller', row['arguments'])
            self.assertNotIn('winbridge-desktop', row['arguments'])
        self.assertEqual({r['name'] for r in plan['commands']}, {
            'build', 'installed-update-operator', 'installed-cycle', 'desktop-broker-contract', 'desktop-broker-wire', 'supervisor-frames', 'updater-bootstrap-support-cli',
            'updater-agent-contract', 'updater-agent-wire', 'updater-unstarted-recovery-cli',
            'updater-bridge-fixture-cli', 'updater-desktop-support-cli', 'updater-unit-tests',
            'worker-activation-lifetime', 'worker-desktop-broker', 'worker-desktop-exit-observation',
            'worker-desktop-origin', 'worker-opening-cleanup', 'worker-original-abort',
            'worker-runtime-startup', 'worker-update-control',
            'worker-test-launcher', 'worker-test-launcher-binding', 'worker-normal-ipc',
        })

    def test_operator_suites_and_required_windows_outcomes(self):
        for mode, profile in json.loads(check.PROFILES.read_text())['modes'].items():
            for platform in ('local', 'windows'):
                commands = check.plan(mode, platform)['commands']
                python = [c['arguments'] for c in commands if c['executable'] == sys.executable]
                expected = [['scripts/test-installed-update-operator.py'], ['scripts/test-installed-cycle.py']]
                self.assertEqual(python, expected if platform == 'local' else [])
            spec, = [s for s in profile['tests'] if s['name'] == 'updater-unit-tests']
            names = spec['requiredPasses']
            self.assertIn('state_backup::tests::only_fresh_admission_transfers_the_original_backup_permit', names)
            output = 'updater-unit-tests.jsonl'
            rows = [dict(name=spec['name'], stdout=output)]
            lines = ['test ' + name + ' ... ok\r\n' for name in names]
            def verify(text):
                check.verify_required_passes(rows, profile, {output: text.encode()})
            verify(''.join(lines))
            for bad in ('', lines[0] * 2, lines[0].replace('ok', 'ignored'),
                        lines[0].replace('ok', 'FAILED'), 'prefix ' + lines[0]):
                with self.assertRaises(ValueError):
                    verify(bad + ''.join(lines[1:]))
            with self.assertRaises(ValueError):
                check.verify_required_passes(rows, profile, {})
            check.verify_required_passes(rows, {'tests': [{'name': spec['name']}]}, {})

    def test_query_copy_retention_is_explicit_and_saved_with_the_native_request(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            config = root/'controller.json'
            config.write_text(json.dumps(dict(stateDirectory=folder, instanceId='fixture')))
            args = SimpleNamespace(source_archive=Path('/mnt/hgfs/shared/WinBridge/fixture.zip'),
                                   controller_config=config, project='fixture', mode='updater-dev')
            info = dict(platform='windows', activeTaskCount=0, maintenanceAvailable=True,
                        controllerConnection={'state': 'connected'}, fencedRequests={'context': {'instanceId': 'fixture'}},
                        projects=[{'id': 'fixture', 'allowDirectCommands': True, 'workspaceRoot': r'K:\fixture'}])
            observed = []

            def accept(_, endpoint, envelope):
                observed.append(envelope['request']['request']['command']['arguments'][-1])
                return dict(outcome='responded', context=envelope['context'],
                            response={'kind': 'task', 'task': {'taskId': 'fixture'}})

            modules = {
                'updater_archive': SimpleNamespace(archive_pin=lambda *a, **k: {'archiveSha256': 'a'*64}),
                'updater_rpc': SimpleNamespace(call=lambda *a: {'info': info}, ps_string=lambda s: "'"+s+"'"),
                'updater_submit': SimpleNamespace(submit_fenced=accept),
            }
            with mock.patch.object(check, 'ROOT', root), \
                 mock.patch.object(check, 'load', side_effect=lambda name, _: modules[name]), \
                 mock.patch.object(check.zipfile, 'ZipFile') as archive, \
                 mock.patch.object(check.shutil, 'disk_usage', return_value=SimpleNamespace(free=10*1024**3)), \
                 mock.patch.object(check, 'observe') as observer:
                archive.return_value.__enter__.return_value.read.return_value = check.PROFILES.read_bytes()
                for mode, keep, parallel in (('updater-dev', False, False), ('updater-dev', True, False),
                                             ('updater-dev', False, True), ('full', False, False)):
                    args.mode = mode
                    args.keep_query_copies = keep
                    args.parallel_tests = parallel
                    check.windows_check(args, check.plan(args.mode, 'windows'))
                    self.assertEqual(' -KeepQueryCopies' in observed[-1], keep)
                    self.assertEqual(' -ParallelTests' in observed[-1], parallel)
                    meta = json.loads(observer.call_args.args[0].read_text())
                    request = json.loads(observer.call_args.args[0].with_name('request.json').read_text())
                    expected = 5_400_000 if mode == 'full' else 3_600_000
                    self.assertEqual(request['request']['request']['timeoutMs'], expected)
                    self.assertEqual(meta['taskTimeoutMs'], expected)
                    self.assertIs(meta['keepQueryCopies'], keep)
                    self.assertIs(meta.get('parallelTests', False), parallel)

    def test_parallel_switch_is_only_new_windows_updater_dev(self):
        script = ROOT/'scripts/check-updater.py'
        good = subprocess.run([sys.executable,str(script),'--platform','windows','--parallel-tests','--dry-run'],capture_output=True,text=True)
        self.assertEqual(good.returncode,0,good.stderr)
        self.assertIs(json.loads(good.stdout)['parallelTests'],True)
        for extra in ([],['--platform','windows','--mode','full'],['--platform','windows','--observe','missing.json']):
            bad = subprocess.run([sys.executable,str(script),'--parallel-tests','--dry-run',*extra],capture_output=True,text=True)
            self.assertNotEqual(bad.returncode,0)
            self.assertIn('only for a new Windows updater-dev',bad.stderr)

    def test_requested_query_copy_retention_is_required_in_the_report(self):
        profile = dict(build=['build'], roles=[], tests=[])
        meta = dict(mode='updater-dev', components=[], keepQueryCopies=True)
        report = dict(validationMode='updater-dev', passed=True, endToEndUpdateValidated=False,
                      runtimeApplied=False, components=[], artifacts=[], commands=[{
                          'name': 'component-build', 'exitCode': 0, 'arguments': ['build', '--message-format=json']}])
        with mock.patch.object(check, 'profile_for_report', return_value=profile):
            with self.assertRaisesRegex(ValueError, 'copies were not retained'):
                check.verify_report(report, meta)
            report['artifactQueryCopies'] = dict(status='retained', reason='validation-incomplete')
            with self.assertRaisesRegex(ValueError, 'copies were not retained'):
                check.verify_report(report, meta)
            report['artifactQueryCopies'] = dict(status='retained', reason='requested')
            check.verify_report(report, meta)

    def test_activation_lifetime_runs_in_the_daily_and_windows_full_profiles(self):
        for mode, platform in (('updater-dev', 'local'), ('updater-dev', 'windows'), ('full', 'windows')):
            with self.subTest(mode=mode, platform=platform):
                profile = check.plan(mode, platform)
                group, = [row for row in profile['commands'] if row['name'] == 'worker-activation-lifetime']
                self.assertIn('local_service::lifetime', group['arguments'])
                self.assertNotIn('--no-run', group['arguments'])

    def test_windows_management_cases_are_selected_without_an_empty_linux_run(self):
        for mode in ('updater-dev', 'full'):
            windows = check.plan(mode, 'windows')
            group, = [row for row in windows['commands'] if row['name'] == 'worker-installed-management']
            self.assertIn('update_control::management::tests', group['arguments'])
            self.assertNotIn('--no-run', group['arguments'])
            local = check.plan(mode, 'local')
            self.assertNotIn('worker-installed-management', [row['name'] for row in local['commands']])
        profile = json.loads(check.PROFILES.read_text())['modes']['full']
        self.assertIn('worker-installed-management', [row['name'] for row in check.test_specs(profile, 'windows')])
        self.assertNotIn('worker-installed-management', [row['name'] for row in check.test_specs(profile, 'local')])

    def test_abort_reply_loss_and_transport_deadline_are_exercised_together(self):
        for mode, platform in (('updater-dev', 'local'), ('updater-dev', 'windows'), ('full', 'windows')):
            groups = {row['name']: row['arguments'] for row in check.plan(mode, platform)['commands']}
            self.assertIn('supervisor::frames::', groups['supervisor-frames'])
            self.assertIn('winbridge-transport', groups['supervisor-frames'])
            worker = groups['worker-update-control']
            self.assertIn('update_control::tests', worker)
            self.assertIn('winbridge-worker/update-validation', worker[worker.index('--features') + 1].split(','))
            for args in (groups['supervisor-frames'], worker):
                self.assertNotIn('--no-run', args)
                self.assertNotIn('--ignored', args)

    def test_desktop_exit_observation_runs_with_the_existing_worker_test_configuration(self):
        for mode, platform in (('updater-dev', 'local'), ('updater-dev', 'windows'), ('full', 'windows')):
            with self.subTest(mode=mode, platform=platform):
                groups = {row['name']: row['arguments'] for row in check.plan(mode, platform)['commands']}
                base = groups['worker-update-control']
                expected = ['update_control::management_status::tests' if arg == 'update_control::tests' else arg
                            for arg in base]
                self.assertEqual(groups['worker-desktop-exit-observation'], expected)
                if mode == 'full':
                    order = list(groups)
                    for name in ('worker-installed-management', 'worker-desktop-exit-observation'):
                        self.assertLess(order.index(name), order.index('updater-unit-tests'))

    def test_stateless_bootstrap_cli_is_selected_for_daily_and_windows_full_checks(self):
        for mode,platform in (('updater-dev','local'),('updater-dev','windows'),('full','windows')):
            with self.subTest(mode=mode,platform=platform):
                plan=check.plan(mode,platform)
                for group, target in [('updater-bootstrap-support-cli','bootstrap_support_cli'),
                                      ('updater-bridge-fixture-cli','bridge_fixture_cli')]:
                    query,=[row for row in plan['commands'] if row['name']==group]
                    args=query['arguments']
                    self.assertEqual(query['executable'],'cargo')
                    self.assertEqual(args[:3],['test','-p','winbridge-update'])
                    self.assertEqual(args[5:],['--test',target,'--locked','--offline'])
                    self.assertIn('winbridge-update/update-validation',args[4])
                    self.assertNotIn('--ignored',args)
                    self.assertNotIn('--no-run',args)

    def test_daily_and_full_windows_run_original_worker_abort_journal_and_guard_tests(self):
        rows=[r for r in check.plan('full','windows')['commands'] if r['name']=='worker-original-abort']
        self.assertEqual(len(rows),1)
        self.assertIn('update::bridge_abort::tests',rows[0]['arguments'])
        self.assertNotIn('--ignored',rows[0]['arguments'])
        self.assertNotIn('--no-run',rows[0]['arguments'])
        for platform in ('local', 'windows'):
            daily, = [r for r in check.plan('updater-dev', platform)['commands'] if r['name'] == 'worker-original-abort']
            self.assertEqual(daily, rows[0])

    def test_report_rejects_missing_duplicate_failed_or_replaced_test_selection(self):
        for mode in ('updater-dev','full'):
            profile=json.loads(check.PROFILES.read_text())['modes'][mode]
            commands=[]
            for spec in profile['tests']:
                args=spec['arguments']+['--message-format=json']
                if '--no-run' not in args:args+=['--','--test-threads=1']
                commands.append(dict(name=spec['name'],arguments=args,exitCode=0))
            check.verify_test_selections(commands,profile)
            for index in range(len(commands)):
                for fault in ('missing','duplicate','ignored','filter','failed','bool-exit'):
                    bad=copy.deepcopy(commands)
                    if fault=='missing':bad.pop(index)
                    elif fault=='duplicate':bad.append(copy.deepcopy(bad[index]))
                    elif fault=='ignored':bad[index]['arguments'].append('--ignored')
                    elif fault=='filter':bad[index]['arguments'].append('nonexistent_test')
                    elif fault=='failed':bad[index]['exitCode']=1
                    else:bad[index]['exitCode']=False
                    with self.subTest(mode=mode,index=index,fault=fault),self.assertRaises(ValueError):
                        check.verify_test_selections(bad,profile)

    def test_frozen_profile_survives_checkout_changes_and_refuses_archive_replacement(self):
        with tempfile.TemporaryDirectory() as d:
            archive = Path(d)/'source.zip'
            frozen = {'modes': {'updater-dev': {'tests': [{'name':'original-opening'}]}}}
            manifest = b'{"source":"frozen"}'
            with zipfile.ZipFile(archive,'w') as z:
                z.writestr('winbridge/scripts/updater-check-profiles.json',json.dumps(frozen))
                z.writestr('winbridge/winbridge-source-manifest.json',manifest)
            meta=dict(mode='updater-dev',sourceArchivePath=str(archive),source={
                'archiveSha256':hashlib.sha256(archive.read_bytes()).hexdigest(),
                'manifestSha256':hashlib.sha256(manifest).hexdigest()})
            with mock.patch.object(check,'PROFILES',Path(d)/'absent-current-checkout-profile'):
                self.assertEqual(check.profile_for_report(meta),frozen['modes']['updater-dev'])
                legacy=copy.deepcopy(meta);legacy.pop('sourceArchivePath')
                self.assertEqual(check.profile_for_report(legacy,archive),frozen['modes']['updater-dev'])
            bad=copy.deepcopy(meta);bad['source']['manifestSha256']='0'*64
            with self.assertRaises(ValueError):check.profile_for_report(bad)
            archive.write_bytes(archive.read_bytes()+b'changed')
            with self.assertRaises(ValueError):check.profile_for_report(meta)

    def test_daily_and_windows_full_select_opening_cleanup_own_worker_checks(self):
        for mode,platform in (('updater-dev','local'),('updater-dev','windows'),('full','windows')):
            row,=[r for r in check.plan(mode,platform)['commands'] if r['name']=='worker-opening-cleanup']
            self.assertIn('update::bridge_opening::tests',row['arguments'])
            self.assertNotIn('--ignored',row['arguments'])
            self.assertNotIn('--no-run',row['arguments'])

    def test_full_is_explicit_and_adds_whole_workspace_and_ui(self):
        plan = check.plan('full','local')
        self.assertFalse(plan['desktop'])
        self.assertTrue(plan['desktopRequiredOnWindows'])
        self.assertIn('--workspace',plan['commands'][0]['arguments'])
        self.assertIn('build:ui', [r['name'] for r in plan['commands']])
        self.assertFalse(plan['endToEndUpdateValidated'])

    def test_windows_full_executes_desktop_publication_journal_regressions(self):
        commands = check.plan('full', 'windows')['commands']
        row, = [row for row in commands if row['name'] == 'updater-publication-journal']
        self.assertIn('--test', row['arguments'])
        self.assertIn('journal', row['arguments'])
        self.assertNotIn('--ignored', row['arguments'])
        self.assertNotIn('--no-run', row['arguments'])
        self.assertNotIn('updater-publication-journal', [
            row['name'] for row in check.plan('updater-dev', 'windows')['commands']])

    def test_windows_full_executes_directory_name_and_runtime_move_regressions(self):
        for name, selector in (('directory-name-pins', 'source_files::tests'),
                               ('runtime-file-custody', 'runtime_files::')):
            row, = [r for r in check.plan('full', 'windows')['commands'] if r['name'] == name]
            self.assertEqual(row['arguments'], [
                'test', '-p', 'winbridge-platform', '--lib', selector, '--locked', '--offline'])
            self.assertNotIn(name, [r['name'] for r in check.plan('updater-dev', 'windows')['commands']])

    def test_full_main_scenario_rejects_default_before_reading_inputs_or_connecting(self):
        result = subprocess.run([sys.executable, str(ROOT/'scripts/run-update-service-main-native.py'),
            '--source-archive','nonexistent','--target-archive','nonexistent',
            '--test-runtime-directory','nonexistent','--controller-config','nonexistent',
            '--controller-binary','nonexistent'],capture_output=True,text=True)
        self.assertEqual(result.returncode,2)
        self.assertIn('requires --mode full', result.stderr)
        self.assertNotIn('FileNotFoundError', result.stderr)

    def test_windows_full_runs_physical_desktop_launch_gate_tests(self):
        row, = [row for row in check.plan('full', 'windows')['commands']
                if row['name'] == 'desktop-launch-gate']
        self.assertEqual(row['arguments'], [
            'test', '-p', 'winbridge-platform', '--lib', 'desktop_launch_gate::tests',
            '--locked', '--offline'])
        self.assertNotIn('desktop-launch-gate', [
            row['name'] for row in check.plan('updater-dev', 'windows')['commands']])

    def test_windows_full_runs_image_exclusion_tests_without_daily_gui_builds(self):
        expected = {
            'directory-name-pins': 'source_files::tests',
            'desktop-image-gate': 'desktop_image_gate::tests',
            'runtime-file-custody': 'runtime_files::',
        }
        for name, selector in expected.items():
            row, = [row for row in check.plan('full', 'windows')['commands']
                    if row['name'] == name]
            self.assertEqual(row['arguments'], [
                'test', '-p', 'winbridge-platform', '--lib', selector,
                '--locked', '--offline'])
            self.assertNotIn(name, [
                row['name'] for row in check.plan('updater-dev', 'windows')['commands']])

    def test_desktop_exit_state_and_bootstrap_tests_require_explicit_full(self):
        expected = {
            'desktop-state-exit': ['test', '-p', 'winbridge-core', '--lib',
                                   'desktop_state::tests', '--locked', '--offline'],
            'desktop-startup-exit': ['test', '--manifest-path',
                                   'apps/desktop/src-tauri/Cargo.toml', 'launch::tests',
                                   '--locked', '--offline'],
        }
        full = {row['name']: row['arguments'] for row in check.plan('full', 'windows')['commands']}
        for name, arguments in expected.items():
            self.assertEqual(full[name], arguments)
            for platform in ('local', 'windows'):
                self.assertNotIn(name, [row['name'] for row in check.plan('updater-dev', platform)['commands']])

    def test_desktop_query_cli_is_headless_daily_but_positive_probe_requires_full(self):
        for mode in ('updater-dev', 'full'):
            row, = [r for r in check.plan(mode, 'windows')['commands'] if r['name'] == 'updater-desktop-support-cli']
            self.assertEqual(row['arguments'][5:], ['--test','desktop_support_cli','--locked','--offline'])
        profiles = json.loads(check.PROFILES.read_text())['modes']
        self.assertNotIn('desktopLifecycleSupport', profiles['updater-dev'])
        self.assertEqual(profiles['full']['desktopLifecycleSupport'], {
            'queryContract':1,'launchLeaseContract':1,'prepareExitContract':None})

    def test_desktop_support_report_refuses_mixed_image_process_scope_or_claimed_contract(self):
        artifact = {'descriptor':{'role':'desktop','build':{'buildId':'compiled'}},
                    'query':{'image':{'path':'owned-desktop.exe','sha256':'a'*64,'bytes':100}}}
        process = {'processId':100,'birth':'123','hostId':'host','sessionId':1}
        expected = {'queryContract':1,'launchLeaseContract':1,'prepareExitContract':None}
        report = {'schemaVersion':1,'kind':'desktop_lifecycle_support_inspection',
                  'image':copy.deepcopy(artifact['query']['image']), 'probeProcess':process,
                  'readOnly':True,'cleanupVerified':True,'journalBound':False,
                  'support':{'schemaVersion':1,'kind':'winbridge_desktop_lifecycle_support',
                             'descriptor':copy.deepcopy(artifact['descriptor']), 'process':copy.deepcopy(process), **expected}}
        check.verify_desktop_support(report, artifact, expected)
        for path, value in [
            (('schemaVersion',),True), (('schemaVersion',),1.0), (('cleanupVerified',),False),
            (('journalBound',),True), (('readOnly',),False), (('image','sha256'),'b'*64),
            (('support','descriptor','build','buildId'),'foreign'),
            (('support','process','processId'),101), (('support','queryContract'),True),
            (('support','queryContract'),1.0), (('support','launchLeaseContract'),True),
            (('support','prepareExitContract'),1), (('support','schemaVersion'),True),
            (('probeProcess','processId'),True), (('probeProcess','sessionId'),1.0),
            (('probeProcess','birth'),''), (('canCloseDesktop',),True)]:
            bad=copy.deepcopy(report);target=bad
            for key in path[:-1]: target=target[key]
            target[path[-1]]=value
            with self.subTest(path=path,value=value),self.assertRaises(ValueError):
                check.verify_desktop_support(bad,artifact,expected)
        with self.assertRaises(ValueError):check.verify_desktop_support(None,artifact,expected)
        for key, value in [('processId',True),('processId',0),('sessionId',1.0),('birth',''),('hostId','')]:
            bad=copy.deepcopy(report)
            for process in (bad['probeProcess'],bad['support']['process']): process[key]=value
            with self.subTest(coherentStamp=key,value=value),self.assertRaises(ValueError):
                check.verify_desktop_support(bad,artifact,expected)
        wrong=copy.deepcopy(artifact);wrong['descriptor']['role']='worker'
        bad=copy.deepcopy(report);bad['support']['descriptor']=copy.deepcopy(wrong['descriptor'])
        with self.assertRaises(ValueError):check.verify_desktop_support(bad,wrong,expected)

    def test_desktop_query_effects_require_unchanged_exact_images_and_invalid_config_traps(self):
        artifacts=[{'descriptor':{'role':role},'query':{'image':{'bytes':100}},'sha256':'a'*64}
                   for role in ('worker','updater','fixture','desktop')]
        trap=b'{invalid WinBridge readonly-query trap}'
        rows=[dict(path=row['descriptor']['role']+'.exe',kind='file',bytes=100,sha256='a'*64) for row in artifacts]
        rows += [dict(path=name,kind='file',bytes=len(trap),sha256=hashlib.sha256(trap).hexdigest())
                 for name in ('winbridge-desktop.local.json','winbridge-worker.local.json','winbridge-desktop-state.local.json')]
        good=dict(schemaVersion=1,before=rows,after=copy.deepcopy(rows))
        check.verify_desktop_query_effects(good,artifacts)
        for fault in ('changed','new-state','missing','duplicate','bool-bytes','float-bytes','valid-config','schema-bool'):
            bad=copy.deepcopy(good)
            if fault=='changed':bad['after'][0]['sha256']='b'*64
            elif fault=='new-state':bad['after'].append(dict(path='update-state',kind='directory',bytes=0,sha256=None))
            elif fault=='schema-bool':bad['schemaVersion']=True
            else:
                for rows in (bad['before'],bad['after']):
                    if fault=='missing':rows.pop()
                    elif fault=='duplicate':rows[-1]=copy.deepcopy(rows[0])
                    elif fault=='valid-config':rows[-1]['sha256']=hashlib.sha256(b'{}').hexdigest()
                    else:rows[0]['bytes']=True if fault=='bool-bytes' else 100.0
            with self.subTest(fault=fault),self.assertRaises(ValueError):check.verify_desktop_query_effects(bad,artifacts)
        with self.assertRaises(ValueError):check.verify_desktop_query_effects(None,artifacts)

    def test_desktop_origin_admission_is_executed_in_daily_and_full_worker_checks(self):
        for mode,platform in (('updater-dev','local'),('updater-dev','windows'),('full','windows')):
            row,=[row for row in check.plan(mode,platform)['commands']
                  if row['name']=='worker-desktop-origin']
            self.assertEqual(row['arguments'][:3],['test','-p','winbridge-worker'])
            self.assertIn('update_control::desktop_origin::tests',row['arguments'])
            self.assertNotIn('--ignored',row['arguments'])
            self.assertNotIn('--no-run',row['arguments'])

    def test_live_desktop_peer_and_original_handle_observation_require_full(self):
        expected={
            'desktop-local-peer':['test','-p','winbridge-transport','--lib','local_peer::','--locked','--offline'],
            'desktop-process-image-name':['test','-p','winbridge-platform','--lib',
                'infrastructure::tests::pinned_process_image_name_uses_its_original_live_handle','--locked','--offline']}
        full={row['name']:row['arguments'] for row in check.plan('full','windows')['commands']}
        for name,arguments in expected.items():
            self.assertEqual(full[name],arguments)
            for platform in ('windows','local'):
                self.assertNotIn(name,[row['name'] for row in check.plan('updater-dev',platform)['commands']])

    def test_desktop_session_server_wire_and_contract_run_first_in_full(self):
        full=check.plan('full','windows')['commands']
        selected=[row['name'] for row in full if row['name'].startswith('desktop-session-') or row['name']=='desktop-live-session']
        self.assertEqual(selected,['desktop-session-contract','desktop-session-wire','desktop-live-session'])
        for mode in ('local','windows'):
            self.assertTrue(all(row['name'] not in selected for row in check.plan('updater-dev',mode)['commands']))
        tests=json.loads(check.PROFILES.read_text())['modes']['full']['tests']
        self.assertEqual([row['name'] for row in tests[:3]],selected)
        for row in full:
            if row['name'] in selected:
                self.assertNotIn('--no-run',row['arguments'])
                self.assertNotIn('--ignored',row['arguments'])

    def test_broker_storage_contract_and_wire_are_selected_without_daily_gui_build(self):
        expected={'worker-desktop-broker':'update_control::desktop_broker::',
                  'desktop-broker-contract':'update::desktop_broker::tests',
                  'desktop-broker-wire':'desktop_broker::tests'}
        for mode,platform in (('updater-dev','local'),('updater-dev','windows'),('full','windows')):
            commands=check.plan(mode,platform)['commands']
            for name,selection in expected.items():
                row,=[row for row in commands if row['name']==name]
                self.assertIn(selection,row['arguments'])
                self.assertNotIn('--ignored',row['arguments'])
                self.assertNotIn('--no-run',row['arguments'])

    def test_205_slot_cannot_be_used_by_a_legacy_schema_before_reading_inputs(self):
        result = subprocess.run([sys.executable, str(ROOT/'scripts/run-update-two-generations-main-native.py'),
            '--mode','full','--profile','worker19-updater25','--network-slot','debian-205',
            '--source-archive','nonexistent','--target-archive','nonexistent',
            '--second-target-archive','nonexistent','--test-runtime-directory','nonexistent',
            '--controller-config','nonexistent','--controller-binary','nonexistent'],capture_output=True,text=True)
        self.assertEqual(result.returncode, 2)
        self.assertIn('debian-205 slot requires explicit schema26 Main33', result.stderr)
        self.assertNotIn('FileNotFoundError', result.stderr)

    def test_report_reader_parses_verified_snapshot_even_if_path_changes_after_verification(self):
        with tempfile.TemporaryDirectory() as d:
            directory = Path(d)
            verified = b'{"passed":false}'
            def read_snapshot(path):
                self.assertEqual(path, directory)
                (directory/'report.json').write_text('{"passed":true}')
                return {'report.json': verified}
            with mock.patch.object(check, 'load', return_value=SimpleNamespace(verified_files=read_snapshot)):
                self.assertEqual(check.read_verified_report(directory), {'passed': False})

    def test_timing_summary_distinguishes_combined_and_split_logs(self):
        reader = check.load('timing_summary_test', 'summarize-update-timings.py')
        finish = b'Finished `test` profile in 1.00s\n'
        body = b'running 1 test\ntest result: ok. 1 passed; finished in 2.00s\n'
        with tempfile.TemporaryDirectory() as folder:
            directory = Path(folder)
            commands = [dict(name='combined', exitCode=0, elapsedMs=4300, log='combined.log',
                             availableBytesBefore=1000, availableBytesAfter=800),
                        dict(name='split', exitCode=0, elapsedMs=3200, stdout='out.log', stderr='err.log',
                             availableBytesBefore=800, availableBytesAfter=850)]
            files = {'combined.log': finish + body + finish, 'out.log': body, 'err.log': finish,
                     'report.json': json.dumps(dict(passed=True, commands=commands, storage=dict(
                         availableBytesBefore=1000, availableBytesAfter=850))).encode()}
            entries = []
            for name, data in files.items():
                (directory/name).write_bytes(data)
                entries.append(dict(path=name, bytes=len(data), sha256=hashlib.sha256(data).hexdigest()))
            (directory/'report.ready.json').write_text(json.dumps(dict(schemaVersion=1, files=entries)))
            summary = reader.summarize(directory)
            combined, split = summary['commands']
            self.assertEqual(combined['cargoReportedBeforeFirstTestMs'], 1000)
            self.assertEqual(combined['cargoReportedAfterFirstTestMs'], 1000)
            self.assertIsNone(split['cargoReportedBeforeFirstTestMs'])
            self.assertIsNone(split['cargoReportedAfterFirstTestMs'])
            self.assertEqual(split['cargoReportedBuildMs'], 1000)
            self.assertEqual(summary['durationTotals']['reportedTestBodyMs'], 4000)
            self.assertEqual(summary['durationTotals']['recordedCommandElapsedMs'], 7500)
            self.assertIsNone(summary['durationTotals']['commandWindowMs'])
            self.assertEqual(split['diskFreeSpace']['dropBytes'], -50)
            self.assertEqual(summary['diskFreeSpace'], dict(beforeBytes=1000, afterBytes=850, dropBytes=150,
                largestDropsByCommand=[dict(name='combined', beforeBytes=1000, afterBytes=800, dropBytes=200)]))

    def test_timing_summary_distinguishes_passed_and_ignored_tests(self):
        reader = check.load('timing_counts_test', 'summarize-update-timings.py')
        command = dict(name='updater-unit-tests', exitCode=0, elapsedMs=2000,
                       stdout='stdout', stderr='stderr')
        logs = dict(stdout=(b'test result: ok. 640 passed; 0 failed; 36 ignored; '
                            b'0 measured; 0 filtered out; finished in 1.00s\r\n'), stderr=b'')
        summary = reader.summarize_command(command, logs)
        self.assertEqual(summary['reportedTestCounts'], [dict(status='ok', passed=640,
                         failed=0, ignored=36, measured=0, filteredOut=0)])
        logs['stdout'] = b'no complete libtest summary'
        self.assertEqual(reader.summarize_command(command, logs)['reportedTestCounts'], [])

    def test_timing_summary_ranks_sequential_stdout_arrivals(self):
        reader = check.load('timing_arrival_test', 'summarize-update-timings.py')
        logs = {'stdout': (b'running 3 tests\r\ntest module::first ... ok\r\n'
                           b'test module::skipped ... ignored, fixture helper\r\n'
                           b'test module::last ... ok\r\n'
                           b'test result: ok. 2 passed; finished in 2.00s\r\n'),
                'stderr': b'Finished `test` profile in 1.00s\r\n'}
        samples = [dict(name='module::first', outcome='ok', atMs=1290),
                   dict(name='module::skipped', outcome='ignored', atMs=1291),
                   dict(name='module::last', outcome='ok', atMs=3000)]
        command = dict(name='updater-unit-tests', exitCode=0, elapsedMs=3200,
                       stdout='stdout', stderr='stderr',
                       testArrival=dict(startedMs=1000, results=samples))
        observed = reader.summarize_command(command, logs)['sequentialTestArrivals']
        self.assertEqual(observed, dict(status='observed', observedResults=3, slowest=[
            dict(name='module::last', outcome='ok', betweenResultsMs=1709),
            dict(name='module::first', outcome='ok', betweenResultsMs=290)]))
        for invalid in (samples[:2], [*samples[:2], dict(samples[-1], atMs=1290)],
                        [*samples[:2], dict(samples[-1], name='module::other')]):
            with self.subTest(samples=invalid):
                command['testArrival']['results'] = invalid
                self.assertEqual(reader.summarize_command(command, logs)['sequentialTestArrivals'],
                                 dict(status='incomplete'))

    def test_idle_diagnostics_compare_desktop_window_within_same_process(self):
        diagnostics = check.load('idle_diagnostics_test', 'diagnose-worker-idle-native.py')
        base = dict(startedUtc='2026-11-21T00:00:00Z', utc='2026-11-21T00:00:10Z',
                    desktopPid=None, cpuMs=100, userMs=60, kernelMs=40, threads=[])
        worker = dict(base, pid=10, role='worker', path='worker.exe')
        desktop = dict(base, pid=20, role='desktop', path='desktop.exe', mainWindowVisible=True)
        replaced = dict(desktop, pid=30)
        later = dict(utc='2026-11-21T00:00:20Z', cpuMs=200, userMs=120, kernelMs=80)
        first = dict(workerPid=10, processes=[worker, desktop, replaced], skipped=[])
        last = dict(workerPid=10, skipped=[], processes=[
            dict(worker, **later),
            dict(dict(desktop, mainWindowVisible=False), **later),
            dict(dict(replaced, startedUtc='2026-11-21T00:00:15Z'), **later)])
        report = diagnostics.compare(first, last)
        self.assertEqual(report['desktopMainWindows'], [dict(pid=20, before=True, after=False)])
        self.assertEqual([row['pid'] for row in report['entered']], [30])
        self.assertEqual([row['pid'] for row in report['left']], [30])

    def test_idle_diagnostics_require_all_work_counters_to_be_empty(self):
        diagnostics = check.load('idle_boundary_test', 'diagnose-worker-idle-native.py')
        info = dict(generation='g', build={'buildId': 'b'}, activeTaskCount=0,
                    fencedRequests={'context': {'journalIncarnation': 'i'}},
                    contractCatalog=dict(queueControl={'pendingRoots': 0, 'mode': 'running'},
                                         workScheduling=dict(queuedOperations=0, occupiedSlots=0, uncertainSlots=0)))
        idle = diagnostics.worker_boundary(info, info)
        diagnostics.require_idle(idle)
        for field in ('pendingRoots', 'queuedOperations', 'occupiedSlots', 'uncertainSlots'):
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, field):
                diagnostics.require_idle(dict(idle, **{field: 1}))
        with self.assertRaisesRegex(ValueError, 'pendingRoots'):
            diagnostics.require_idle(diagnostics.worker_boundary(dict(info, contractCatalog=None), info))
        held = dict(idle, updatePhase='source_held', occupiedSlots=1)
        diagnostics.require_idle(held)
        with self.assertRaisesRegex(ValueError, 'occupiedSlots=1'):
            diagnostics.require_idle(dict(held, occupiedSlots=2))
        with self.assertRaisesRegex(ValueError, 'outside this idle measurement'):
            diagnostics.require_idle(dict(idle, updatePhase='draining'))
        changed = dict(info, fencedRequests={'context': {'journalIncarnation': 'new'}})
        with self.assertRaisesRegex(ValueError, 'journal changed'):
            diagnostics.worker_boundary(changed, info)

    def test_report_reader_rejects_changed_missing_or_unsafe_report_bytes(self):
        with tempfile.TemporaryDirectory() as d:
            directory = Path(d)
            raw = b'{"passed":false}'
            report = directory/'report.json'
            report.write_bytes(raw)
            entry = dict(path='report.json', bytes=len(raw), sha256=hashlib.sha256(raw).hexdigest())
            marker = directory/'report.ready.json'
            marker.write_text(json.dumps(dict(schemaVersion=1, files=[entry])))
            self.assertEqual(check.read_verified_report(directory), {'passed': False})
            report.write_text('{"passed":true}')
            with self.assertRaisesRegex(ValueError, 'Report bytes changed'):
                check.read_verified_report(directory)
            marker.write_text(json.dumps(dict(schemaVersion=1, files=[])))
            with self.assertRaisesRegex(ValueError, 'Missing measurement report'):
                check.read_verified_report(directory)
            marker.write_text(json.dumps(dict(schemaVersion=1, files=[dict(entry, path='../report.json')])))
            with self.assertRaisesRegex(ValueError, 'Unsafe or duplicate'):
                check.read_verified_report(directory)

    def test_unknown_acceptance_cannot_trigger_a_second_submission(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d)/'run-info.json'
            path.write_text(json.dumps({'taskId':None}))
            with self.assertRaisesRegex(ValueError,'Acceptance unknown'):
                check.observe(path)

    def test_failed_windows_observation_uses_only_verified_failure_details(self):
        with tempfile.TemporaryDirectory() as folder:
            directory = Path(folder)
            config = directory/'controller.json'
            config.write_text(json.dumps(dict(stateDirectory=folder, instanceId='test')))
            receipt = directory/'accepted-run-info.json'
            receipt.write_text(json.dumps(dict(taskId='task', controllerConfig=str(config), reportDirectory=folder)))
            task = dict(taskId='task', status='failed', exitCode=1, reason='Process exited')
            report = directory/'report.json'
            raw = b'{"passed":false,"error":"Less than 6 GiB free before updater-unit-tests"}'
            report.write_bytes(raw)
            (directory/'report.ready.json').write_text(json.dumps(dict(schemaVersion=1, files=[
                dict(path='report.json', bytes=len(raw), sha256=hashlib.sha256(raw).hexdigest())])))
            load = check.load
            rpc = SimpleNamespace(call=lambda _, request: {'task': task} if request['method'] == 'get_task' else {'chunks': []})
            with mock.patch.object(check, 'load', side_effect=lambda name, file:
                                   rpc if name == 'updater_rpc' else load(name, file)):
                with self.assertRaisesRegex(RuntimeError, r'failed \(exit 1\).*Less than 6 GiB.*updater-unit-tests'):
                    check.observe(receipt)
                self.assertEqual(json.loads((directory/'terminal.json').read_text()), task)
                report.write_text('{"passed":false,"error":"Different unverified cause"}')
                with self.assertRaisesRegex(RuntimeError, r'Process exited.*verified report unavailable'):
                    check.observe(receipt)

    def test_idle_windows_observation_preserves_task_and_counts_only_real_progress(self):
        with tempfile.TemporaryDirectory() as folder:
            receipt = Path(folder)/'accepted-run-info.json'
            config = Path(folder)/'controller.json'
            config.write_text(json.dumps(dict(stateDirectory=folder, instanceId='test')))
            receipt.write_text(json.dumps(dict(taskId='original', controllerConfig=str(config))))
            clock = [0]
            def wait(seconds):
                clock[0] += seconds
                self.assertLessEqual(clock[0], 1500)
            def call(_, request):
                self.assertEqual(request['taskId'], 'original')
                if request['method'] == 'get_task':
                    return {'task': {'status': 'running' if clock[0] >= 100 else 'queued'}}
                self.assertEqual(request['method'], 'read_output')
                if clock[0] >= 650 and request['afterSequence'] == 0:
                    return {'chunks': [dict(sequence=1, bytes=list(b'building'))]}
                return {'chunks': []}
            with mock.patch.object(check, 'load', return_value=SimpleNamespace(call=call)), \
                    mock.patch.object(check.time, 'monotonic', lambda: clock[0]), \
                    mock.patch.object(check.time, 'sleep', wait), mock.patch('builtins.print') as output:
                with self.assertRaisesRegex(TimeoutError, 'original indeterminate.*--observe'):
                    check.observe(receipt)
            self.assertTrue(1250 <= clock[0] < 1258)
            self.assertTrue(any('until idle timeout' in str(c) for c in output.call_args_list))
            self.assertFalse(receipt.with_name('terminal.json').exists())

    def test_windows_observer_slows_quiet_polls_and_resets_on_output(self):
        with tempfile.TemporaryDirectory() as folder:
            directory = Path(folder)
            config = directory/'controller.json'
            config.write_text(json.dumps(dict(stateDirectory=folder, instanceId='test')))
            receipt = directory/'accepted-run-info.json'
            receipt.write_text(json.dumps(dict(taskId='task', controllerConfig=str(config), reportDirectory=folder)))
            poll = 0
            def call(_, request):
                nonlocal poll
                if request['method'] == 'get_task':
                    poll += 1
                    return {'task': dict(status='running', exitCode=None) if poll <= 4 else
                            dict(status='failed', exitCode=1, reason='Terminal')}
                chunks = []
                if poll == 4 and request['afterSequence'] == 0:
                    chunks.append(dict(sequence=1, bytes=list(b'progress\n')))
                return {'chunks': chunks}

            load = check.load
            with mock.patch.object(check, 'load', side_effect=lambda name, file:
                                   SimpleNamespace(call=call) if name == 'updater_rpc' else load(name, file)), \
                    mock.patch.object(check.time, 'sleep') as sleep, mock.patch('builtins.print'):
                with self.assertRaisesRegex(RuntimeError, 'Terminal'):
                    check.observe(receipt)
            self.assertEqual([entry.args[0] for entry in sleep.call_args_list], [2, 4, 8, 2])


if __name__ == '__main__':
    unittest.main()
