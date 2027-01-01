"""Cargo artifact and pair checks inherited by OfflineTests in test-wb.py."""
import json

from wb_test_support import PRIVATE, native_fixture, seal, write


class CargoCases:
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
        self.assertEqual(self.cli(*args, 'command-0', fail=True)['error'], 'distinct-commands-required')
        self.assertEqual(self.cli(*args, 'missing', fail=True)['error'], 'unknown-command')
        self.assertEqual(self.cli(*args, 'command-2', '--snapshot', 'stale', fail=True)['error'],
                         'source-changed')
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
