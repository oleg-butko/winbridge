"""Temporary Git fixtures for the offline check planner, run via test-wb.py."""
import hashlib
import json
import os
import shutil
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import wb
from wb_diag import check_plan as planner, doc_map, source_review
from wb_diag.common import DiagnosticError


class CheckPlanTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        # Only synthetic inputs. Each test gets its own index, refs and objects.
        cls.seed = Path(cls.enterClassContext(tempfile.TemporaryDirectory())).resolve()
        cls.git_at(cls.seed, 'init', '-q', '--template=', '-b', 'main')
        for name in ('docs/start.md', 'crates/protocol/src/example.rs'):
            (cls.seed / name).parent.mkdir(parents=True)
            (cls.seed / name).write_text('fixture')
        cls.git_at(cls.seed, 'add', '-A')
        cls.git_at(cls.seed, 'commit', '-q', '-m', 'initial')
        cls.git_at(cls.seed, 'update-ref', 'refs/remotes/origin/main', 'HEAD')

    def setUp(self):
        directory = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()
        self.root = shutil.copytree(self.seed, directory / 'repo')
        self.enterContext(patch.object(planner, 'ROOT', self.root))

    @staticmethod
    def git_at(root, *args, ok=True):
        env = {k: v for k, v in os.environ.items() if not k.startswith('GIT_')}
        p = subprocess.run(['git', '-c', 'user.name=Fixture', '-c', 'user.email=fixture@example.invalid',
                            '-c', 'commit.gpgsign=false', '-c', 'core.hooksPath=/dev/null', *args],
                           cwd=root, env=env, capture_output=True, check=ok)
        return p.stdout.strip().decode()

    def git(self, *args, ok=True):
        return self.git_at(self.root, *args, ok=ok)

    def write(self, name, content='fixture'):
        p = self.root / name
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(content)

    def commit(self, msg):
        self.git('add', '-A')
        self.git('commit', '-q', '-m', msg)
        return self.git('rev-parse', 'HEAD')

    def plan(self, *args):
        return self.advice(wb.run(wb.arguments(['check-plan', *args])))

    def rule(self, paths, *args):
        parsed = wb.arguments(['check-plan', *args])
        with patch.object(planner, 'git', side_effect=AssertionError('unexpected Git read')):
            return self.advice(planner.recommend({'untracked': set(paths)}, parsed.context))

    def advice(self, result):
        self.assertFalse(result['executed'])
        self.assertFalse(result['releaseValidated'])
        self.assertNotIn('PRIVATE', json.dumps(result))
        return result

    def source(self, *args):
        from wb_diag import source
        with patch.object(source, 'ROOT', self.root):
            result = wb.run(wb.arguments(['source', *args]))
        self.assertLessEqual(len(wb.encode(result)) + 1, 8192)
        return result

    def test_source_committed_windows_and_map(self):
        path = 'apps/demo/src/lib.rs'
        self.write(path, 'first\nfn load() {}\n// привет\nload(); save();\nlast\nload_other();\n')
        self.write('apps/demo/more.rs', 'load();\n')
        self.write('apps/demo/secret.txt', 'load();')
        self.write('docs/other.rs', 'load();')
        self.commit('fixture')
        self.write(path, 'never read local changes')
        view = self.source('load', 'save', '--path', 'apps/demo', '--around', '1')
        self.assertEqual(view['selectedLines'], 6)
        self.assertEqual(view['blocks'][-1], dict(path=path, start=1, lines=[
            'first', 'fn load() {}', '// привет', 'load(); save();', 'last']))
        self.assertIsNone(view['next'])
        self.assertEqual(self.source('load', 'save', '--map')['files'], [
            dict(path=path, first=dict(load=2, save=4)),
            dict(path='apps/demo/more.rs', first=dict(load=1))])
        self.assertEqual(self.source('missing')['blocks'], [])
        self.assertEqual(self.source('load', '--path', path, '--around', '0')['selectedLines'], 2)

    def from_page(self, before, *args):
        with patch('sys.stdin') as stream:
            stream.buffer.read.return_value = (wb.encode(before) + '\n').encode()
            result = self.source(*args, '--from-page')
            stream.buffer.read.assert_called_once_with(8193)
            return result

    def test_source_reuse_preserves_paths_numbers_unicode_and_context(self):
        body = 'open ' + 'слово' * 10
        self.write('apps/demo/a.rs', f'first\n{body}\n{body}\nlast\n')
        self.write('apps/demo/b.rs', f'first\n{body}\n{body}\nlast\n')
        self.commit('copies')
        before = self.source('open', '--around', '0', '--path', 'apps/demo/a.rs')
        page = self.source('open', '--terms')
        compact = self.from_page(before, 'open', '--terms')
        self.assertEqual(compact['reusedLines'], 2)
        self.assertEqual(compact['windows'][0]['parts'], ['first', {'seen': 2}, 'last'])
        self.assertEqual(compact['windows'][1]['parts'], page['blocks'][1]['lines'])
        self.assertLess(len(wb.encode(compact)), len(wb.encode(page)))
        self.assertEqual(wb.encode(source_review.expand(before, compact)), wb.encode(page))
        with self.assertRaisesRegex(DiagnosticError, 'invalid-source-page'):
            self.from_page(compact, 'open')
        with self.assertRaisesRegex(DiagnosticError, 'source-review-base'):
            source_review.expand(page, compact)

    def test_source_reuse_no_gain_and_invalid_input(self):
        self.write('crates/demo/a.rs', 'tiny\n')
        self.commit('tiny')
        before = self.source('tiny')
        self.assertEqual(self.from_page(before, 'tiny'), before)
        self.assertEqual(self.from_page(self.source('missing'), 'tiny'), before)
        self.assertEqual(self.from_page(before, 'missing'), self.source('missing'))
        with self.assertRaisesRegex(DiagnosticError, 'source-blocks-required'):
            self.from_page(before, 'tiny', '--map')
        for change in [dict(live=True), dict(offset=True), dict(selectedLines=2),
                       dict(next='bad'), dict(blocks=before['blocks'] * 2),
                       dict(blocks=[dict(path='a', start=1, lines=[1])])]:
            with self.subTest(change=change), self.assertRaisesRegex(DiagnosticError, 'invalid-source-page'):
                self.from_page(before | change, 'tiny')
        with self.assertRaisesRegex(DiagnosticError, 'invalid-source-page'):
            self.from_page(self.source('tiny', '--map'), 'tiny')
        bad = json.loads(wb.encode(before))
        bad['blocks'][0]['lines'][0] = 'wrong'
        with self.assertRaisesRegex(DiagnosticError, 'source-line-mismatch'):
            self.from_page(bad, 'tiny')
        self.write('crates/demo/b.rs', 'other')
        self.commit('different commit with unchanged matching line')
        with self.assertRaisesRegex(DiagnosticError, 'source-commit-mismatch'):
            self.from_page(before, 'tiny')
        self.assertEqual(self.from_page(before, 'tiny', '--rev', before['commit']), before)

    def test_source_reuse_keeps_cursors_and_restores_every_page(self):
        lines = [f'open file_{i} ' + 'x' * 96 for i in range(170)]
        self.write('modules/demo.rs', '\n'.join(lines))
        self.commit('multiple pages')
        first = self.source('open')
        self.assertIsNotNone(first['next'])
        cursor, output = [], []
        while True:
            page = self.source('open', '--focus', *cursor)
            compact = self.from_page(first, 'open', '--focus', *cursor)
            self.assertEqual(compact['next'], page['next'])
            self.assertEqual(source_review.expand(first, compact), page)
            if not cursor:
                self.assertEqual(compact['reusedLines'], len(page['blocks'][0]['lines']))
            output.extend(page['blocks'][0]['lines'])
            if not page['next']:
                break
            cursor = ['--after', compact['next']]
        self.assertEqual(output, lines)

    def test_source_lines_order_overlap_and_git_line_endings(self):
        a, b = 'apps/demo/a.rs', 'crates/demo/b.rs'
        self.write(a, 'first\nsecond\nlast')
        self.write(b, 'temp')
        (self.root / b).write_bytes('строка\r\n\n'.encode())
        self.commit('lines')
        rev = self.git('rev-parse', 'HEAD')
        self.write(a, 'local change')
        result = self.source('--lines', a + ':2-3', '--lines', b + ':1-2', '--lines', a + ':1-3')
        self.assertEqual(result['commit'], rev)
        self.assertEqual(result['selectedLines'], 5)
        self.assertEqual(result['blocks'], [
            dict(path=a, start=2, lines=['second', 'last']),
            dict(path=b, start=1, lines=['строка\r', '']),
            dict(path=a, start=1, lines=['first'])])
        self.assertEqual(self.source('--lines', a + ':1')['blocks'][0]['lines'], ['first'])

    def test_source_lines_reject_bad_ranges_and_partial_success(self):
        path = 'modules/demo.rs'
        self.write(path, 'one\ntwo\n')
        self.write('modules/empty.rs', '')
        self.write('modules/nul.rs', 'binary\0data')
        self.commit('ranges')
        for spec in (path + ':0', path + ':2-1', path + ':2-3', path + ':-3', path + ':1-',
                     'modules/empty.rs:1', 'modules/nul.rs:1', 'modules:1', 'docs/start.md:1',
                     'modules/../demo.rs:1', 'modules/missing.rs:1', 'modules/*.rs:1'):
            with self.subTest(spec=spec), self.assertRaises(DiagnosticError):
                self.source('--lines', path + ':1', '--lines', spec)
        for args in (['one'], ['--around', '2'], ['--path', path], ['--lines', path + ':1'] * 8):
            with self.subTest(args=args), self.assertRaises(DiagnosticError):
                self.source('--lines', path + ':1', *args)

    def test_source_lines_cursor_and_delta_restore(self):
        path = 'apps/demo/src/lib.rs'
        lines = [f'row_{i} ' + 'x' * 150 for i in range(120)]
        self.write(path, '\n'.join(lines))
        self.commit('long ranges')
        args = ['--lines', path + ':1-120']
        first = self.source(*args)
        self.assertIsNotNone(first['next'])
        with self.assertRaisesRegex(DiagnosticError, 'cursor-mismatch'):
            self.source('--lines', path + ':2-120', '--after', first['next'])
        prior = self.source('row_50', '--around', '12')
        restored = []
        cursor = []
        count = 0
        while True:
            ordinary = self.source(*args, *cursor)
            compact = self.from_page(prior, *args, *cursor)
            self.assertEqual(ordinary, source_review.expand(prior, compact))
            restored.extend(ordinary['blocks'][0]['lines'])
            count += compact.get('reusedLines', 0)
            if not ordinary['next']:
                break
            cursor = ['--after', ordinary['next']]
        self.assertEqual(restored, lines)
        self.assertEqual(count, 25)

    def test_source_terms_whole_components_and_merged_context(self):
        path = 'apps/demo/src/lib.rs'
        self.write(path, 'restore\nstore\nblank\nblank\nblank\nHTTPStore\nline\nstore_busy\nend\n')
        self.write('apps/demo/src/next.rs', 'restore\nstorehouse\nHTTP2Client\n')
        self.commit('components')
        result = self.source('StoreBusy', 'store', '--terms', '--around', '1')
        self.assertEqual(result['terms'], ['store', 'busy'])
        self.assertEqual(result['blocks'], [
            dict(path=path, start=5, lines=['blank', 'HTTPStore', 'line', 'store_busy', 'end']),
            dict(path=path, start=1, lines=['restore', 'store', 'blank'])])
        self.assertEqual(result['selectedLines'], 8)
        self.assertEqual(self.source('HTTP2Client', '--terms', '--around', '0')['terms'], ['http', 'client'])
        self.assertEqual(self.source('store', '--terms', '--around', '0')['selectedLines'], 3)
        self.assertEqual(self.source('store', '--around', '0')['selectedLines'], 1)
        self.assertEqual(self.source('StoreBusy', '--terms', '--path', 'apps/demo/src/next.rs')['blocks'], [])

    def test_source_terms_invalid_and_cursor_isolation(self):
        for name in ['io_v2', '_', '_'.join('term' + chr(i) for i in range(97, 122))]:
            with self.assertRaisesRegex(DiagnosticError, 'invalid-source-terms'):
                self.source(name, '--terms')
        self.write('modules/part.rs', '\n'.join(f'log_entry({i}); // ' + 'я' * 50 for i in range(100)))
        self.commit('long windows')
        first = self.source('log_entry', '--terms')
        self.assertIsNotNone(first['next'])
        with self.assertRaisesRegex(DiagnosticError, 'source-cursor-mismatch'):
            self.source('log_entry', '--focus', '--after', first['next'])
        lines = []
        while True:
            self.assertEqual(first['offset'], len(lines))
            lines.extend(first['blocks'][0]['lines'])
            if first['next'] is None:
                break
            first = self.source('log_entry', '--terms', '--after', first['next'])
        self.assertEqual(lines, (self.root / 'modules/part.rs').read_text().splitlines())

    def test_source_focus_counts_distinct_names_and_keeps_ties(self):
        a, b = 'apps/example/a.rs', 'apps/example/b.rs'
        self.write(a, 'send send send send_more\n\nopen\nsend\n\nopen\n')
        self.write(b, 'send open\n\nsend\n')
        self.commit('windows')
        result = self.source('send', 'open', 'open', '--focus', '--around', '0')
        self.assertEqual(result['selectedLines'], 6)
        self.assertEqual([(x['path'], x['start']) for x in result['blocks']],
                         [(a, 3), (b, 1), (a, 1), (a, 6), (b, 3)])
        self.assertEqual(result['blocks'][0]['lines'], ['open', 'send'])
        self.assertEqual(self.source('missing', '--focus')['blocks'], [])

    def test_source_focus_paging_preserves_every_line_and_binds_order(self):
        path = 'crates/demo/lib.rs'
        self.write(path, '\n'.join(f'open // {i} ' + 'я' * 75 + (' send' if i % 3 else '') + '\n'
                                   for i in range(60)))
        self.commit('pages')
        args = ['open', 'send', '--around', '0']
        plain, focus = self.source(*args), self.source(*args, '--focus')
        for query, cursor in [(args, focus['next']), (args + ['--focus'], plain['next'])]:
            with self.assertRaisesRegex(DiagnosticError, 'source-cursor-mismatch'):
                self.source(*query, '--after', cursor)
        output = []
        while True:
            self.assertEqual(len(output), focus['offset'])
            output.extend(x['start'] for x in focus['blocks'])
            if not focus['next']:
                break
            focus = self.source(*args, '--focus', '--after', focus['next'])
        self.assertEqual(output, [2 * i + 1 for i in sorted(range(60), key=lambda i: i % 3 == 0)])

    def test_source_pages_pin_snapshot_and_query(self):
        lines = [f'call(); // "строка {i}" ' + 'x' * 80 for i in range(240)]
        self.write('modules/a.rs', '\n'.join(lines))
        self.commit('large')
        page = self.source('call')
        first = page['next']
        self.assertIsNotNone(first)
        self.write('modules/a.rs', 'changed')
        self.commit('next')
        for args in [('call',), ('other', '--rev', page['commit']),
                     ('call', '--rev', page['commit'], '--map'),
                     ('call', '--rev', page['commit'], '--around', '0')]:
            with self.assertRaisesRegex(DiagnosticError, 'source-cursor-mismatch'):
                self.source(*args, '--after', first)
        output = []
        while True:
            self.assertEqual(page['offset'], len(output))
            self.assertEqual(page['blocks'][0]['start'], len(output) + 1)
            output.extend(page['blocks'][0]['lines'])
            if page['next'] is None:
                break
            page = self.source('call', '--rev', page['commit'], '--after', page['next'])
        self.assertEqual(output, lines)

    def test_source_map_pages_and_oversize_line(self):
        paths = [f'crates/demo/src/part_{i:03}.rs' for i in range(180)]
        for path in paths:
            self.write(path, 'needle ' + 'x' * 8300 if path == paths[0] else 'needle')
        self.commit('many')
        with self.assertRaisesRegex(DiagnosticError, 'source-line-too-large'):
            self.source('needle')
        page = self.source('needle', '--map')
        self.assertIsNotNone(page['next'])
        found = []
        while True:
            found.extend(row['path'] for row in page['files'])
            if page['next'] is None:
                break
            page = self.source('needle', '--map', '--after', page['next'])
        self.assertEqual(found, paths)

    def test_source_rejects_untrusted_selectors(self):
        for args in [('a.*',), ('bad\nname',), ('a', '--rev', 'HEAD:apps'),
                     ('a', '--path', 'apps/../docs'), ('a', '--path', 'apps/*'),
                     ('a', '--path', 'docs/start.md'), ('a', '--around', '21'),
                     ('a', '--path', 'apps/absent.rs'), ('a',) * 9]:
            with self.subTest(args=args), self.assertRaises(DiagnosticError):
                self.source(*args)

    def test_docs_map_committed_paths_and_simulated_loss(self):
        self.write('README.md', '[entry](docs/start.md)')
        self.write('AGENTS.md', '[code](docs/%61.md#old)')
        self.write('docs/README.md', '[guide](guide.html)')
        self.write('docs/guide.html', '<a href="a.md">A</a><script>ignore</script>')
        self.write('docs/a.md', '[`step`](b.md)\n```md\n[skip](other.md)\n```')
        self.write('docs/b.md', '[step](c.md) [linked](c.md#anchor)')
        self.write('docs/c.md', 'back [link](b.md)')
        self.write('docs/other.md', 'PRIVATE')
        commit = self.commit('fixture links')
        self.write('docs/README.md', '[change](other.md)')
        with patch.object(doc_map, 'ROOT', self.root):
            result = wb.run(wb.arguments(['docs-map', '--omit', 'docs/a.md']))
            self.assertEqual(result['commit'], commit)
            self.assertEqual(result['edges'], 7)
            self.assertEqual(result['lostReachability']['items'], ['docs/b.md', 'docs/c.md'])
            self.assertEqual(result['unreachable']['items'], ['docs/other.md'])
            self.assertEqual(result['affectedLinks']['total'], 2)
            self.assertTrue(result['affectedLinks']['items'][0]['fragment'])
            self.assertFalse(result['safeToArchiveVerified'])
            self.assertNotIn('PRIVATE', json.dumps(result))
            for paths in (['AGENTS.md'], ['../private.md'], ['docs/a.md'] * 2):
                with self.assertRaises(DiagnosticError):
                    doc_map.audit(paths, 1)

    def test_docs_map_distinguishes_cycles_missing_targets_and_group_omissions(self):
        docs = {'AGENTS.md': '', 'README.md': '', 'docs/README.md': '[a](a.md) [b](b.md)',
                'docs/a.md': '[c](c.md) [hidden](gone.md) [out](https://example.org/test.md)',
                'docs/b.md': '[c](c.md)', 'docs/c.md': 'self [c](c.md)',
                'docs/d.md': '[f](f.md)', 'docs/f.md': '[d](d.md)'}
        single = doc_map.review(docs, {'docs/a.md'}, 1)
        self.assertEqual(single['lostReachability']['total'], 0)
        self.assertEqual(single['missingLinks']['items'], [dict(source='docs/a.md', line=1)])
        self.assertEqual(single['noIncoming']['total'], 0)
        self.assertEqual(single['unreachable'], dict(total=2, items=['docs/d.md']))
        both = doc_map.review(docs, {'docs/a.md', 'docs/b.md'}, 1)
        self.assertEqual(both['lostReachability']['items'], ['docs/c.md'])
        self.assertEqual(both['affectedLinks']['total'], 2)

    def test_component_readme_and_desktop_verifier_have_distinct_requirements(self):
        self.write('crates/transport/README.md')
        self.assertEqual(self.plan()['required'], [planner.SCAFFOLD])
        self.write('scripts/validate-desktop-prepare-native.py')
        r = self.plan()
        self.assertIn(planner.FULL, r['required'])
        self.assertIn('python3 scripts/test-desktop-prepare-proof.py', r['required'])
        self.assertIn('desktop-worker-integration', r['required'])
        self.assertTrue(r['needsReview'])
        self.write('crates/transport/src/ipc.rs')
        self.assertIn('transport-integration', self.plan()['required'])

    def test_extracted_diagnostics_still_require_cli_and_export(self):
        paths = ('scripts/wb_cargo_cases.py', 'scripts/wb_cost_cases.py', 'scripts/wb_catalog_cases.py',
                 'scripts/wb_local_cases.py', 'scripts/wb_observation_cases.py', 'scripts/wb_test_support.py',
                 'scripts/wb_diag/session_review.py')
        for path in paths:
            with self.subTest(path=path):
                self.write(path)
                plan = self.rule([path])
                self.assertEqual(plan['scope'], {'diagnostics': 1})
                self.assertEqual(set(plan['required']), {planner.CLI, planner.EXPORT})
        combined = self.plan()
        self.assertEqual(combined['scope'], {'diagnostics': len(paths)})
        self.assertEqual(set(combined['required']), {planner.CLI, planner.EXPORT})

    def test_compact_keeps_all_decisions_on_unknown_and_missing_base(self):
        self.write('unknown.x')
        for base in ('HEAD', 'missing-ref'):
            full = planner.plan(base, ['release'])
            short = planner.compact(full)
            for key in ('head', 'required', 'needsReview', 'executed', 'releaseValidated', 'context'):
                self.assertEqual(short[key], full[key])
            self.assertEqual(short.get('problems', []), full['problems'])
            self.assertEqual(short.get('unknownPathsCount', 0), full['unknownPathsCount'])
            self.assertIn(planner.FULL, short['required'])

    def install_catalog(self):
        path = self.root / planner.CATALOG
        path.parent.mkdir()
        shutil.copyfile(Path(__file__).resolve().parents[1] / planner.CATALOG, path)
        self.commit('pilot catalog')
        self.git('update-ref', 'refs/remotes/origin/main', 'HEAD')
        return path

    def test_iteration_manual_focus_paths_never_expand_automatic_selection(self):
        self.install_catalog()
        for index, module in enumerate(('supervisor.rs', 'runtime_replacement/driver.rs',
                                        'journal/activation_finalization/verified_snapshot/parallel.rs')):
            with self.subTest(module=module):
                self.git('switch', '-q', '-c', f'manual-{index}', 'origin/main')
                self.write('apps/update/src/' + module)
                self.commit('manual candidate')
                result = self.plan()
                focus = result['iteration']
                self.assertTrue(focus['catalogSha256'])
                self.assertEqual(focus['groups'], [])
                self.assertIn('no-pilot-match', focus['blockers'])
                self.assertFalse(focus['automatic'])
                self.assertIn(planner.FULL, result['required'])
                self.write(planner.PHYSICAL)
                self.commit('include physical')
                mixed = self.plan()
                self.assertEqual(mixed['iteration']['groups'], [planner.REPLACEMENT])
                self.assertIn('outside-pilot', mixed['iteration']['blockers'])
                self.assertFalse(mixed['iteration']['automatic'])
                self.assertTrue(set(result['required']) <= set(mixed['required']))

    def test_iteration_published_examples_205(self):
        fixture = 'docs/agents/focus-v1-examples.json'
        self.assertIn(planner.CLI, self.rule([fixture])['required'])
        source = Path(__file__).resolve().parents[1] / fixture
        examples = json.loads(source.read_bytes())
        self.assertEqual(len(examples), 2)
        catalog = self.install_catalog()
        for index, case in enumerate(examples):
            with self.subTest(paths=case['committed']):
                self.git('switch', '-q', '-c', f'example-{index}', 'origin/main')
                for name in case['committed']:
                    self.write(name, 'pilot change')
                self.commit('pilot example')
                report = self.plan()
                self.assertEqual(report['layers'], dict(committed=len(case['committed']),
                                                       staged=0, unstaged=0, untracked=0))
                self.assertTrue(set(case['requiredIncludes']) <= set(report['required']))
                focus = report['iteration']
                self.assertRegex(focus['localInputsSha256'], r'^[0-9a-f]{64}$')
                self.assertEqual(focus['catalogSha256'], hashlib.sha256(catalog.read_bytes()).hexdigest())
                for key, value in case['expected'].items():
                    if key == 'iteration':
                        self.assertEqual({k: focus[k] for k in value}, value)
                    else:
                        self.assertEqual(report[key], value)
                self.assertEqual(self.plan('--compact'), planner.compact(report))

    def test_iteration_invalid_catalog_never_selects_groups(self):
        catalog = self.install_catalog()
        self.write(planner.PHYSICAL)
        self.commit('replacement')
        valid = catalog.read_bytes()
        invalid = [b'{}', b'{}{}', b'\xff', b' ' * 262145,
                   valid.replace(b'"schemaVersion": 1', b'"schemaVersion": 1, "schemaVersion": 1')]
        for field, value in [('schemaVersion', True), ('schemaVersion', 2), ('schemaVersion', 1.0),
                             ('areas', {planner.REPLACEMENT: ['foreign']}), ('groups', {}),
                             ('groups', {'foreign': {}}), ('command', 'PRIVATE')]:
            invalid.append(json.dumps(dict(json.loads(valid), **{field: value})).encode())
        for field, value in [('requires', ['foreign']), ('requires', [planner.REPLACEMENT]),
                             ('suite', 'foreign'), ('common', []), ('windows', [1]),
                             ('common', ['a::b', 'a::b']), ('command', 'PRIVATE')]:
            obj = json.loads(valid)
            obj['groups'][planner.REPLACEMENT][field] = value
            invalid.append(json.dumps(obj).encode())
        for index, data in enumerate(invalid):
            with self.subTest(index=index):
                catalog.write_bytes(data)
                focus = self.plan()['iteration']
                self.assertIn('catalog-invalid', focus['blockers'])
                self.assertIsNone(focus['catalogSha256'])
                self.assertEqual(focus['groups'], [])
                self.assertFalse(focus['automatic'])

    def test_iteration_catalog_and_parent_links_rejected(self):
        path = self.install_catalog()
        self.write(planner.PHYSICAL)
        target = self.root / 'other'
        path.rename(target)
        path.symlink_to(target)
        self.assertIn('catalog-invalid', self.plan()['iteration']['blockers'])
        path.unlink()
        target.rename(path)
        path.parent.rename(self.root / 'linked')
        path.parent.symlink_to(self.root / 'linked', target_is_directory=True)
        self.assertIn('catalog-invalid', self.plan()['iteration']['blockers'])

    def test_iteration_catalog_bytes_and_review(self):
        path = self.install_catalog()
        self.write(planner.PHYSICAL)
        initial = self.plan()['iteration']
        self.assertTrue(initial['automatic'])
        self.assertIsNone(initial['verifiedArchive'])
        self.assertFalse(self.plan('--context', 'release')['iteration']['automatic'])
        self.assertFalse(self.plan('--base', 'absent')['iteration']['automatic'])
        self.write('PRIVATE')
        unknown = self.plan()['iteration']
        self.assertIn('unknown-path', unknown['blockers'])
        self.assertFalse(unknown['automatic'])
        (self.root / 'PRIVATE').unlink()
        path.write_bytes(path.read_bytes().replace(b'\n', b'\r\n'))
        report = self.plan()
        focus = report['iteration']
        self.assertNotEqual(initial['catalogSha256'], focus['catalogSha256'])
        self.assertEqual(focus['catalogSha256'], hashlib.sha256(path.read_bytes()).hexdigest())
        self.assertFalse(focus['automatic'])
        self.assertEqual(focus['groups'], [planner.REPLACEMENT])
        self.assertIn('outside-pilot', focus['blockers'])
        self.assertTrue({'review-check-selection', planner.CLI, planner.FULL,
                         'python3 scripts/test-updater-dev.py'} <= set(report['required']))

    def rust_review(self, path, *args):
        result = self.advice(wb.run(wb.arguments(['plan-rust', path, *args])))
        self.assertTrue(result['hintsOnly'])
        self.assertFalse(result['automatic'])
        return result

    def test_plan_rust_related_exact_calls_and_false_matches(self):
        path = 'apps/update/src/sample.rs'
        child = 'apps/update/src/sample/tests.rs'
        self.write(path, 'fn target() {}\nfn more() {}\nmod tests;\n')
        self.write(child, """use super::{target, more};
#[test]
fn qualified() { super::target(); }
#[tokio::test]
#[ignore]
async fn imported() { more::<u32>(); target(); }
#[test]
fn other() {
    foreign::target();
    obj.target();
    let s = r#"target()"#;
    // target();
    /* target() */
    super::super::target();
    super :: super :: target();
}
#[test]
fn shadow() { let target = || 1; target(); }
""")
        self.commit('base module')
        self.write(path, 'fn target() { one(); }\nfn more() { two(); }\nmod tests;\n')
        self.write(child, (self.root / child).read_text().replace('qualified()', 'renamed()'))
        self.commit('modify both files')
        self.write(child, '#[test]\nfn PRIVATE() { super::target(); }')
        self.assertNotIn('related', self.rust_review(path, '--tests')['after'])
        result = self.rust_review(path, '--related', '--tests')
        for key, expected in [('before', 'qualified'), ('after', 'renamed')]:
            related = result[key]['related']
            self.assertEqual((related['scanned'], related['skipped']), (1, 0))
            first, second = related['tests']
            self.assertEqual((first['path'], first['name'], first['calls']), (child, expected, ['target']))
            self.assertEqual((second['name'], second['calls']), ('imported', ['more', 'target']))
            self.assertTrue(second['ignored'])
            self.assertNotIn('changed', first)
        limited = self.rust_review(path, '--related', '--limit', '1')
        self.assertEqual(limited['after']['related']['omittedTests'], 1)

    def test_plan_rust_related_module_layout_and_shadowing(self):
        path = 'crates/example/src/lib.rs'
        self.write(path, 'fn target() {}\nmod tests;\nmod more_tests;\n')
        self.write('crates/example/src/tests/mod.rs', """use super::*;
fn target() {}
#[test]
fn local() { target(); }
#[test]
fn actual() { super::target(); }
""")
        self.write('crates/example/src/more_tests.rs', """use super::*;
use foreign::target;
#[test]
fn collision() { target(); }
""")
        self.write('crates/example/src/unrelated.rs', '#[test]\nfn PRIVATE() { super::target(); }')
        self.commit('add module')
        result = self.rust_review(path, '--related')
        self.assertEqual(result['before']['related']['scanned'], 0)
        self.assertEqual(result['after']['related']['scanned'], 2)
        self.assertEqual([t['name'] for t in result['after']['related']['tests']], ['actual'])

    def test_plan_rust_related_limits_and_empty_diff_side(self):
        path = 'apps/update/src/core.rs'
        self.write(path, 'fn edited() {}\n' + ''.join(f'mod case{i}_tests;\n' for i in range(10)))
        for i in range(10):
            self.write(f'apps/update/src/core/case{i}_tests.rs', '#[test]\nfn direct() { super::edited(); }')
        self.commit('module fanout')
        info = self.rust_review(path, '--related', '--limit', '2')['after']['related']
        self.assertEqual((info['scanned'], info['skipped'], info['omittedTests']), (8, 2, 6))
        self.assertEqual(len(info['tests']), 2)
        self.git('rm', path)
        self.commit('delete parent')
        result = self.rust_review(path, '--related')
        self.assertEqual(result['before']['related']['scanned'], 8)
        self.assertEqual(result['after']['related']['scanned'], 0)

    def test_plan_rust_related_explicit_paths_are_local_and_per_module(self):
        path = 'apps/update/src/sample.rs'
        self.write(path, """fn target() {}
#[path = "unit/custom.rs"]
mod custom_tests;
#[path = "../private.rs"]
mod outside_tests;
#[cfg_attr(windows, path = "other.rs")]
mod conditional_tests;
mod tests;
""")
        self.write('apps/update/src/unit/custom.rs', '#[test]\nfn custom() { super::target(); }')
        self.write('apps/update/src/sample/tests.rs', '#[test]\nfn normal() { super::target(); }')
        for name in ('private.rs', 'src/other.rs', 'src/sample/conditional_tests.rs'):
            self.write('apps/update/' + name, '#[test]\nfn PRIVATE() { super::target(); }')
        self.commit('explicit path')
        info = self.rust_review(path, '--related')['after']['related']
        self.assertEqual((info['scanned'], info['skipped']), (2, 2))
        self.assertEqual([t['name'] for t in info['tests']], ['custom', 'normal'])

    def test_plan_rust_related_unavailable_children_and_path_override(self):
        path = 'apps/update/src/sample.rs'
        self.write(path, 'fn target() {}\nmod tests;\nmod missing_tests;\nmod link_tests;\n')
        root = self.root / 'apps/update/src/sample'
        root.mkdir()
        (root / 'link_tests.rs').symlink_to('tests.rs')
        self.write('apps/update/src/sample/tests.rs', '#[test]\nfn PRIVATE() { super::target(); }')
        self.write('apps/update/src/sample/tests/mod.rs', 'fn ambiguous() {}')
        self.commit('unavailable child modules')
        info = self.rust_review(path, '--related')['after']['related']
        self.assertEqual((info['scanned'], info['skipped'], info['tests']), (0, 3, []))
        self.git('rm', 'apps/update/src/sample/tests/mod.rs')
        self.write(path, 'fn target() { edit(); }\n#[path = "different.rs"]\nmod tests;\n')
        self.commit('redirected module')
        info = self.rust_review(path, '--related')['after']['related']
        self.assertEqual((info['scanned'], info['skipped'], info['tests']), (0, 1, []))

    def test_plan_rust_test_hints_both_revisions_and_limits(self):
        path = 'apps/update/src/sample.rs'
        text = """fn target() { one(); }
#[test]
fn direct() { assert!(target()); }
#[tokio::test(flavor = "current_thread")]
#[ignore = "native only"]
async fn native() { obj.target(); }
#[test]
fn unrelated() {
    // target();
    let s = r#"target()"#;
}
#[test]
fn edited() { old(); }
"""
        self.write(path, text)
        self.commit('before')
        self.write(path, text.replace('one()', 'two()').replace('old()', 'new()'))
        self.commit('after')
        plain = self.rust_review(path)
        review = self.rust_review(path, '--tests')
        for key in ('before', 'after'):
            self.assertNotIn('testHints', plain[key])
            hints = review[key]['testHints']
            self.assertEqual([t['name'] for t in hints], ['direct', 'native', 'edited'])
            self.assertEqual([t['ignored'] for t in hints], [False, True, False])
            self.assertEqual([t['changed'] for t in hints], [False, False, True])
            self.assertEqual(hints[0]['calls'], ['target'])
            self.assertEqual(hints[2]['calls'], [])
        limited = self.rust_review(path, '--tests', '--limit', '1')
        self.assertEqual(limited['after']['omittedTests'], 2)
        self.assertEqual(limited['after']['testHints'][0]['name'], 'direct')
        self.git('rm', path)
        self.commit('remove')
        deleted = self.rust_review(path, '--tests')
        self.assertEqual(deleted['after']['testHints'], [])
        self.assertEqual(len(deleted['before']['testHints']), 4)

    def test_plan_rust_attribute_change_alone_is_visible(self):
        path = 'apps/update/src/sample.rs'
        self.write(path, '#[test]\nfn still_here() {}\n')
        self.commit('before')
        self.write(path, '#[test]\n#[ignore = "requires Windows"]\nfn still_here() {}\n')
        self.commit('disable')
        result = self.rust_review(path, '--tests')['after']
        self.assertEqual(result['functions'], [])
        self.assertEqual(result['outsideRanges'], [[2, 2]])
        self.assertEqual(result['testHints'], [dict(name='still_here', line=3, ignored=True,
                                                    changed=True, calls=[], omittedCalls=0)])

    def test_why_projection_is_not_a_plan_or_a_waiver(self):
        self.install_catalog()
        self.write(planner.PHYSICAL)
        before = self.plan()
        why = self.plan('--why', 'focus')
        self.assertEqual(why['decision'], 'eligible')
        self.assertTrue(why['needsReview'])
        self.assertNotIn('iteration', why)
        self.assertTrue(why['explanationOnly'])
        self.assertEqual(before['required'], why['required'])
        self.assertEqual(self.plan('--why', 'full')['triggeredBy'], ['package'])
        self.assertEqual(self.plan('--why', 'updater-dev')['triggeredBy'], ['updater'])
        self.assertEqual(self.plan('--why', 'Main33')['decision'], 'no-matching-rule')
        self.assertEqual(self.plan('--why', 'Main33', '--context', 'main33')['triggeredContexts'], ['main33'])
        self.assertEqual(self.plan('--why', 'full', '--context', 'release')['triggeredContexts'], ['release'])
        self.assertEqual(before, self.plan())
        self.write('PRIVATE')
        blocked = self.plan('--why', 'focus')
        self.assertEqual(blocked['decision'], 'blocked')
        self.assertIn('unknown-path', blocked['blockers'])
        self.assertEqual(self.plan('--why', 'Main33')['decision'], 'unresolved')
        self.assertEqual(self.plan('--why', 'full')['decision'], 'required')
        self.assertEqual(self.plan('--why', 'resolve-git-scope', '--base', 'missing')['decision'], 'required')
        with self.assertRaisesRegex(DiagnosticError, 'unknown-check'):
            self.plan('--why', 'PRIVATE')

    def test_recovery_and_observation_require_manual_gates(self):
        for name, gate in [('archive-test-creation.py', 'windows-test-recovery'),
                           ('complete-test-rollback.ps1', 'windows-test-recovery'),
                           ('test-creation-recovery.ps1', 'windows-test-recovery'),
                           ('recover-test-build.ps1', 'windows-test-recovery'),
                           ('recover-windows-test-runtime.ps1', 'windows-test-recovery'),
                           ('launcher-journal-probe.ps1', 'windows-launcher-recovery'),
                           ('observe-installed-history.py', 'windows-installed-observation'),
                           ('observe-installed-desktop.ps1', 'windows-installed-observation'),
                           ('observe-installed-tray.ps1', 'windows-installed-observation')]:
            with self.subTest(name=name):
                r = self.rule(['scripts/' + name])
                self.assertEqual(r['unknownPathsCount'], 0)
                self.assertTrue({planner.FULL, gate, 'review-check-selection',
                                 'python3 scripts/test-installed-update-operator.py',
                                 'python3 scripts/test-installed-cycle.py'} <= set(r['required']))
        native = self.rule(['scripts/lib/test-activation-archive-native.cs'])
        self.assertTrue({'review-recovery-scope', 'windows-test-recovery', 'ownership-and-recovery'}
                        <= set(native['required']))
        gui = self.rule(['scripts/test-installed-gui-progress.ps1'])
        self.assertTrue({'windows-gui-progress', 'desktop-worker-integration', planner.FULL}
                        <= set(gui['required']))
        self.assertEqual(self.rule(['scripts/recover-unknown.ps1'])['unknownPathsCount'], 1)

    def test_plan_rust_same_file_different_scopes_and_no_worktree(self):
        path = 'apps/update/src/supervisor.rs'
        initial = ('fn unrelated() {}\nconst LIMIT: u32 = 5;\n'
                   'impl Handle {\n    pub(crate) async fn stop(\n        &self,\n    ) {\n'
                   '        let delay = 1;\n    }\n}\n')
        self.write(path, initial)
        self.commit('initial Rust')
        changed = initial.replace('= 5', '= 8').replace('= 1', '= 2')
        self.write(path, changed)
        commit = self.commit('change timeout and method')
        self.write(path, 'fn PRIVATE() {')
        result = self.rust_review(path, '--ref', commit)
        for key in ('before', 'after'):
            side = result[key]
            self.assertEqual(side['outsideRanges'], [[2, 2]])
            self.assertEqual(side['outside'], 1)
            self.assertEqual(side['changed'], 2)
            self.assertEqual(side['functions'], [dict(name='stop', start=4, end=8, changed=1)])

    def test_plan_rust_literals_nested_comments_and_add_delete(self):
        path = planner.PHYSICAL
        self.write(path, '''fn outer<'a>(s: &'a str) {
    let a = br##"{
fn PRIVATE() { } // }
"##;
    /* } /* { */ } */
    let b = '}';
    let c = "}";
    // }
}
fn second() {}
''')
        self.commit('added')
        result = self.rust_review(path, '--limit', '1')
        self.assertEqual(result['before']['changed'], 0)
        self.assertEqual(result['after']['omitted'], 1)
        self.assertEqual(result['after']['outside'], 0)
        self.assertEqual(result['after']['functions'][0]['end'], 9)
        self.git('rm', path)
        self.commit('deleted')
        removed = self.rust_review(path)
        self.assertEqual(removed['after']['changed'], 0)
        self.assertEqual([f['name'] for f in removed['before']['functions']], ['outer', 'second'])

    def test_plan_rust_missing_invalid_and_non_regular_inputs(self):
        path = planner.PHYSICAL
        self.write(path, 'fn open() { /* }')
        self.commit('unclosed')
        for candidate, args in ((path, []), ('../x.rs', []), ('docs/start.md', []),
                                (path, ['--limit', '21']), (path, ['--ref=--help']),
                                ('apps/update/src/missing.rs', [])):
            with self.assertRaises(DiagnosticError):
                self.rust_review(candidate, *args)
        link = 'apps/update/src/link.rs'
        (self.root / link).symlink_to('PRIVATE')
        self.commit('link')
        with self.assertRaisesRegex(DiagnosticError, 'rust-file-required'):
            self.rust_review(link)
        with self.assertRaisesRegex(DiagnosticError, 'no-text-changes'):
            self.rust_review(path)

    def test_plan_rust_does_not_override_repair_or_main33(self):
        self.install_catalog()
        self.write(planner.PHYSICAL, 'fn one() {}')
        self.write('scripts/verify-update-service-main-native.py')
        self.commit('mixed edits')
        before = self.plan()
        self.rust_review(planner.PHYSICAL)
        self.assertEqual(before, self.plan())
        self.assertFalse(before['iteration']['automatic'])
        self.assertTrue({planner.FULL, 'Main33', 'context-integration', 'review-service-scenarios',
                         'python3 scripts/test-update-two-generations-wiring.py'} <= set(before['required']))
        for script in ('repair_runtime.py', 'test_repair_runtime.py', 'repair-windows-runtime.ps1'):
            r = self.rule(['scripts/' + script])
            self.assertTrue({planner.FULL, 'installation-and-recovery', 'ownership-and-recovery',
                             'windows-repair-recovery', 'python3 scripts/test_repair_runtime.py'} <= set(r['required']))
        self.assertEqual(self.rule(['scripts/repair-other.py'])['unknownPathsCount'], 1)

    def briefing(self, *args):
        result = self.advice(wb.run(wb.arguments(['plan-review', *map(str, args)])))
        self.assertTrue(result['reviewOnly'])
        self.assertNotIn('iteration', result)
        return result

    def test_briefing_multicommit_related_and_filter_preserve_requirements(self):
        self.install_catalog()
        path = 'apps/update/src/sample.rs'
        self.write(path, 'fn target() {}\nmod tests;\n')
        self.write('apps/update/src/sample/tests.rs', '#[test]\nfn direct() { super::target(); }')
        self.commit('earlier change')
        self.write(planner.PHYSICAL, 'fn replacement() {}')
        self.write('crates/protocol/src/example.rs', 'pub struct Changed;')
        self.commit('later change')
        self.write('docs/note.md')
        review = self.briefing('--limit', 1)
        self.assertEqual(review['rust']['files'][0]['path'], planner.PHYSICAL)
        self.assertEqual(review['rust']['omitted'], 3)
        filtered = self.briefing('--file', path)
        self.assertEqual(filtered['required'], self.plan()['required'])
        self.assertIn('compatibility-and-generation', filtered['required'])
        self.assertEqual(filtered['focus'], review['focus'])
        self.assertFalse(filtered['focus']['eligible'])
        self.assertEqual(filtered['focus']['groups'], [planner.REPLACEMENT])
        self.assertIn('outside-pilot', filtered['focus']['blockers'])
        self.assertEqual(filtered['rust']['files'][0]['after']['tests'][0]['name'], 'direct')
        self.assertEqual(filtered['layers']['untracked'], 1)

    def test_briefing_ignored_and_dirty_child_tests_are_visible(self):
        path = 'apps/update/src/sample.rs'
        child = 'apps/update/src/sample/tests.rs'
        self.write(path, 'fn target() {}\nmod tests;\n')
        self.write(child, 'use super::*;\n' + ''.join(
            f'#[test]\nfn case{i}() {{ target(); }}\n' for i in range(3)) +
            '#[test]\n#[ignore]\nfn manual() { target(); }')
        self.commit('four child tests')
        side = self.briefing('--file', path)['rust']['files'][0]['after']
        self.assertEqual(side['omittedTests'], 1)
        self.assertTrue(side['tests'][0]['ignored'])
        self.write(child, 'PRIVATE')
        side = self.briefing('--file', path)['rust']['files'][0]['after']
        self.assertNotIn('tests', side)
        self.assertEqual(side['dirtyTestHintsSkipped'], 4)
        self.assertNotIn('omittedTests', side)

    def test_briefing_dirty_versions_and_context(self):
        self.install_catalog()
        self.write(planner.PHYSICAL, 'fn original() {}')
        self.commit('pilot')
        review = self.briefing()
        self.assertTrue(review['focus']['eligible'])
        self.assertEqual(review['next'], 'generate-check-plan')
        self.assertTrue(review['needsReview'])
        self.assertNotIn('history', review)
        release = self.briefing('--context', 'main33')
        self.assertIn('Main33', release['required'])
        self.assertIn('full-context', release['focus']['blockers'])
        self.write(planner.PHYSICAL, 'fn PRIVATE() {}')
        self.git('add', planner.PHYSICAL)
        self.write(planner.PHYSICAL, 'fn PRIVATE2() {}')
        self.write('PRIVATE.rs')
        dirty = self.briefing()
        self.assertEqual(dirty['rust']['dirtyPathsSkipped'], 2)
        self.assertEqual(dirty['rust']['files'], [])
        self.assertEqual(dirty['next'], 'classify-unmapped-changes')
        with self.assertRaisesRegex(DiagnosticError, 'clean-committed'):
            self.briefing('--file', planner.PHYSICAL)
        invalid = self.briefing('--base', 'missing')
        self.assertEqual(invalid['next'], 'resolve-git-scope')
        self.assertEqual(invalid['rust']['status'], 'incomplete-git-scope')

    def test_briefing_bounds_deletions_and_parse_failure(self):
        path = 'apps/update/src/sample.rs'
        self.write(path, 'fn deleted() {}')
        self.commit('before')
        self.git('rm', path)
        self.write('apps/update/src/more.rs', 'fn incomplete() {')
        self.commit('after')
        result = self.briefing('--base', 'HEAD^')
        first, second = result['rust']['files']
        self.assertEqual(first['error'], 'rust-unbalanced')
        self.assertEqual(second['before']['functions'], ['deleted'])
        for args in [('--limit', '0'), ('--limit', '5'), ('--file', '../PRIVATE.rs')]:
            with self.assertRaises(DiagnosticError):
                self.briefing(*args)

    def test_briefing_cost_is_historical_and_rejects_invalid_inputs(self):
        from wb_test_support import native_fixture
        run = self.root.parent / 'result'
        native_fixture(run)
        self.write('docs/start.md', 'edit')
        result = self.briefing('--cost', run)
        self.assertFalse(result['history']['profileInRequired'])
        self.assertEqual(result['history']['slowest']['command'], 'command-2')
        self.assertIn('medianCommandWindowMs', result['history'])
        self.assertFalse(result['history']['sameSourceAndCacheVerified'])
        self.assertEqual(result['required'], [planner.SCAFFOLD])
        with self.assertRaisesRegex(DiagnosticError, 'duplicate-report'):
            self.briefing('--cost', run, '--cost', run)
        local = self.root.parent / 'local-sample'
        local.mkdir()
        raw = dict(schemaVersion=1, kind='updater_development_checks', platform='local', mode='full',
                   passed=True, endToEndUpdateValidated=False,
                   commands=[dict(name='workspace-tests', executable='cargo', arguments=['PRIVATE'])],
                   results=[dict(name='workspace-tests', elapsedMs=3200, exitCode=0)])
        (local / 'report.json').write_text(json.dumps(raw))
        sample = self.briefing('--cost', local, '--context', 'release')['history']
        self.assertTrue(sample['profileInRequired'])
        self.assertEqual(sample['medianCommandSumMs'], 3200)
        with self.assertRaisesRegex(DiagnosticError, 'different-command-selections'):
            self.briefing('--cost', run, '--cost', local)

    def test_briefing_detects_changed_checkout_during_review(self):
        self.write('docs/first.md')
        def change(*args):
            self.write('PRIVATE')
        with patch('wb_diag.plan_review.history', side_effect=change):
            with self.assertRaisesRegex(DiagnosticError, 'review-inputs-changed'):
                self.briefing('--cost', 'fixture')

    def test_briefing_working_in_memory_with_staged_reversal_and_deletion(self):
        path = 'apps/update/src/sample.rs'
        original = 'fn choose() { old(); }\n#[test]\nfn checks() { choose(); }'
        self.write(path, original)
        self.git('update-ref', 'refs/remotes/origin/main', self.commit('base file'))
        self.write(path, original.replace('old()', 'PRIVATE()'))
        self.git('add', path)
        self.write(path, original.replace('old()', 'now()'))
        before = self.git('status', '--porcelain')
        result = self.briefing('--working')
        row = result['rust']['files'][0]
        self.assertEqual(row['after']['functions'], ['choose'])
        self.assertEqual(row['after']['tests'][0]['name'], 'checks')
        self.assertEqual(row['fileSha256'], hashlib.sha256((self.root / path).read_bytes()).hexdigest())
        self.assertEqual(row['removedLines'], 1)
        self.assertEqual(self.plan()['required'], result['required'])
        self.assertEqual(self.git('status', '--porcelain'), before)
        self.write(path, original)
        same = self.briefing('--working')
        self.assertEqual(same['rust']['files'][0]['status'], 'no-net-text-change')
        self.assertEqual(same['required'], result['required'])
        (self.root / path).unlink()
        removed = self.briefing('--working')['rust']['files'][0]
        self.assertIsNone(removed['fileSha256'])
        self.assertEqual(removed['before']['functions'], ['choose', 'checks'])

    def test_briefing_working_untracked_guards_and_change_during_scan(self):
        path = 'apps/update/src/sample.rs'
        self.write(path, 'fn one() {}')
        self.assertEqual(self.briefing('--working')['rust']['files'][0]['after']['functions'], ['one'])
        with patch('wb_diag.plan_review.history', side_effect=lambda *_: self.write(path, 'fn two() {}')):
            with self.assertRaisesRegex(DiagnosticError, 'review-inputs-changed'):
                self.briefing('--working', '--cost', 'fixture')
        for content in ('x' * 1048577, 'fn PRIVATE() {}\x00'):
            self.write(path, content)
            self.assertIn('error', self.briefing('--working')['rust']['files'][0])
        target = self.root.parent / 'PRIVATE'
        target.write_text('fn PRIVATE() {}')
        for link in ('symlink_to', 'hardlink_to'):
            (self.root / path).unlink()
            getattr(self.root / path, link)(target)
            self.assertIn('error', self.briefing('--working')['rust']['files'][0])

    def test_briefing_delta_same_head_payload_roundtrip_and_foreign_keys(self):
        from wb_diag import plan_review
        path = 'apps/update/src/sample.rs'
        self.write(path, 'fn one() { a(); }')
        before = self.briefing('--working', '--context', 'release')
        self.write(path, 'fn one() { b(); }')
        current = self.briefing('--working')
        with patch.object(plan_review, 'baseline', return_value=before):
            delta = self.briefing('--working', '--from-review')
        self.assertEqual(before['head'], current['head'])
        self.assertIn('rust', delta['replace'])
        self.assertIn('context', delta['remove'])
        self.assertNotEqual(delta['fromSha256'], delta['toSha256'])
        restored = {k: v for k, v in before.items() if k not in delta['remove']}
        restored.update(delta['replace'])
        self.assertEqual(restored, current)
        same = plan_review.delta(current, current)
        self.assertEqual(same['fromSha256'], same['toSha256'])
        self.assertEqual(same['replace'], {})
        for invalid in (delta, self.plan(), dict(before, PRIVATE='untrusted'), dict(before, executed=0)):
            with self.assertRaisesRegex(DiagnosticError, 'full-review-required'):
                plan_review.delta(invalid, current)

    def test_briefing_delta_chain_checks_order_and_size(self):
        from io import BytesIO
        from wb_diag import plan_review
        first = self.briefing()
        self.write('docs/first.md')
        second = self.briefing()
        self.write('docs/other.md')
        third = self.briefing()
        a = plan_review.delta(first, second)
        b = plan_review.delta(second, third)
        def chain(*parts):
            return BytesIO('\n'.join(map(json.dumps, parts)).encode())
        self.assertEqual(plan_review.baseline(chain(first, a, b)), third)
        for invalid in (chain(first, b), chain(first, a, a), chain(a), chain(first, dict(a, replace={})),
                        chain(*([first] * 17)), BytesIO(b'x' * 131073)):
            with self.assertRaises(DiagnosticError):
                plan_review.baseline(invalid)

    def test_briefing_auto_cost_one_index_generation_and_matching_profile(self):
        from wb_diag import catalog
        from wb_test_support import native_fixture, write, seal
        self.enterContext(patch.object(catalog, 'ROOT', self.root.parent))
        self.write('docs/a.md')
        self.assertEqual(self.briefing('--auto-cost')['history']['status'], 'no-required-profile')
        self.write(planner.PHYSICAL)
        self.assertEqual(self.briefing('--auto-cost')['history']['status'], 'index-missing')
        paths = []
        for n in range(1, 6):
            path = self.root.parent / f'20261229-131558-{n:08x}/result'
            path.parent.mkdir()
            native_fixture(path, passed=n != 5, count=4 if n == 3 else 3)
            data = json.loads((path / 'report.json').read_bytes())
            data['commands'][0]['elapsedMs'] = 100 * n
            if n == 2:
                data['validationMode'] = 'updater-dev'
            write(path / 'report.json', data)
            seal(path)
            paths.append(path)
        catalog.add(paths)
        with patch.object(catalog, 'database', wraps=catalog.database) as opened:
            history = self.briefing('--auto-cost')['history']
            opened.assert_called_once_with()
        self.assertEqual(history['mode'], 'full')
        self.assertEqual(history['refs'], ['@' + paths[i].parent.name for i in (3, 0)])
        self.assertEqual(history['samples'], 2)
        self.assertFalse(history['latest']['passed'])
        self.assertEqual((history['failures'], history['otherSelections']), (1, 1))
        self.assertFalse(history['sourceRechecked'])
        self.assertFalse(history['currentSelectionVerified'])
        with catalog.database(write=True) as conn:
            conn.execute("UPDATE snapshots SET checksum='bad'")
        with self.assertRaisesRegex(DiagnosticError, 'index-corrupt'):
            self.briefing('--auto-cost')

    def test_failure_source_pins_module_revision_and_reuses_exact_lines(self):
        from wb_diag import failure_source, source_delta
        path = 'apps/update/src/sample.rs'
        test = 'sample::tests::target'
        body = ['    async fn target() {', '        let s = r#"} assert!(false)"#;',
                '        // other.unwrap();', '        assert_eq!(read().unwrap(), 1);',
                *['        do_work();' for _ in range(12)], '    }']
        self.write(path, '\n'.join(['mod other {', '#[test]', 'fn target() {}', '}',
                                  'mod tests {', '    #[tokio::test]', '    #[ignore]', *body, '}']))
        commit = self.commit('two modules')
        self.write(path, 'PRIVATE')
        hint = failure_source.locate('HEAD', test, False)
        self.assertEqual((hint['commit'], hint['first'], hint['last']), (commit, 8, 7 + len(body)))
        self.assertTrue(hint['ignored'])
        self.assertNotIn('lines', hint)
        self.assertEqual(hint['assertLines'], [11])
        self.assertEqual(hint['unwrapLines'], [11])
        self.commit('remove module')
        self.assertEqual(failure_source.locate('HEAD', test, True)['status'], 'no-conventional-match')
        code = failure_source.locate(commit[:10], test, True)
        self.assertEqual(code, dict(hint, lines=body))
        prior = dict(live=False, evidence='local-index', releaseValidated=False,
                     code=dict(code, sameBuildVerified=False))
        page = self.source('--rev', commit, '--lines', f"{path}:7-{code['last']}")
        reuse = source_delta.compact(prior, page)
        self.assertEqual(reuse['reusedLines'], len(body))
        self.assertEqual(reuse['windows'][0]['parts'], ['    #[ignore]', dict(seen=len(body))])
        with patch('sys.stdin') as stream:
            stream.buffer.read.return_value = wb.encode(prior).encode()
            self.assertEqual(self.source('--rev', commit, '--lines', f"{path}:7-{code['last']}", '--from-page'),
                             reuse)
        with self.assertRaisesRegex(DiagnosticError, 'source-commit-mismatch'):
            source_delta.compact(prior, dict(page, commit='0'*40))
        prior['code']['lines'][0] = 'PRIVATE'
        with self.assertRaisesRegex(DiagnosticError, 'source-line-mismatch'):
            source_delta.compact(prior, page)
        prior['code'].pop('lines')
        with self.assertRaisesRegex(DiagnosticError, 'invalid-source-page'):
            source_delta.compact(prior, page)

    def test_failure_source_bounds_and_ambiguous_locations(self):
        from wb_diag import failure_source
        name = 'journal::tests::case'
        path = 'apps/update/src/journal/tests.rs'
        text = '#[test]\nfn case() {\n' + '    work();\n' * 120 + '}'
        self.write(path, text)
        self.commit('external module')
        result = failure_source.locate('HEAD', name, True)
        self.assertEqual(len(result['lines']), 96)
        self.assertEqual(result['remaining'], path + ':98-123')
        self.write('apps/update/src/journal.rs', 'mod tests {\n' + text + '\n}')
        self.commit('ambiguous modules')
        second = failure_source.locate('HEAD', name, True)
        self.assertEqual(second['status'], 'ambiguous-test')
        self.assertNotIn('lines', second)
        (self.root / path).unlink()
        (self.root / path).symlink_to('../journal.rs')
        self.commit('link')
        self.assertEqual(failure_source.locate('HEAD', name, True)['status'], 'source-unavailable')
        for invalid in ('../bad::test', 'x::::test', 'x::'*7 + 'test'):
            self.assertEqual(failure_source.locate('HEAD', invalid, True)['status'], 'unsupported-test-name')

    def test_briefing_explains_same_plan_and_bounds_queries(self):
        self.install_catalog()
        self.write(planner.PHYSICAL)
        queries = ['focus', 'full', 'updater-dev', 'Main33']
        args = [arg for query in queries for arg in ('--why', query)]
        for context in ([], ['--context', 'main33']):
            with patch.object(planner, 'inspect_plan', wraps=planner.inspect_plan) as calls:
                review = self.briefing(*args, *context)
                self.assertEqual(calls.call_count, 2)  # read plus stability check
            self.assertEqual(review['focus']['blockers'], self.plan(*context)['iteration']['blockers'])
            for query in queries:
                reason = self.plan('--why', query, *context)
                projection = review['why'][reason['query']]
                keys = ('decision', 'areas') if query == 'focus' else ('decision', 'triggeredBy', 'triggeredContexts')
                self.assertEqual(projection, {k: reason[k] for k in keys})
                self.assertEqual(review['required'], reason['required'])
        self.write('PRIVATE')
        self.assertEqual(self.briefing('--why', 'Main33')['why']['Main33']['decision'], 'unresolved')
        with self.assertRaisesRegex(DiagnosticError, 'too-many-review-queries'):
            self.briefing(*args, '--why', 'full')
        with self.assertRaisesRegex(DiagnosticError, 'unknown-check'):
            self.briefing('--why', 'PRIVATE')

    def test_briefing_follow_recovers_missed_decision_and_preserves_pilot_identity(self):
        import agent_tmp as tmp
        from wb_diag import plan_review
        self.enterContext(patch.object(tmp, 'ROOT', self.root.parent))
        catalog = self.install_catalog()
        self.write(planner.PHYSICAL, 'fn write() { step(1); }')
        self.git('add', planner.PHYSICAL)
        self.write(planner.PHYSICAL, 'fn write() { step(3); }')
        first = self.briefing('--working', '--session', '205:follow')
        token = first.pop('session')
        self.assertEqual(token.split(':')[-1], plan_review.fingerprint(first))
        self.assertTrue(first['focus']['eligible'])
        self.write(planner.PHYSICAL, 'fn write() { step(2); }')
        self.git('add', planner.PHYSICAL)
        self.write(planner.PHYSICAL, 'fn write() { step(3); }')
        change = self.briefing('--working', '--session', token)
        self.assertEqual(set(change['replace']), {'focus'})
        focus = change['replace']['focus']
        self.assertNotEqual(focus['localInputsSha256'], first['focus']['localInputsSha256'])
        self.assertEqual(focus['localInputsSha256'], self.plan()['iteration']['localInputsSha256'])
        self.assertNotIn('fromSha256', change)
        self.assertNotIn('toSha256', change)
        self.assertEqual(plan_review.fingerprint(dict(first, focus=focus)), change['session'].split(':')[-1])
        catalog.write_bytes(catalog.read_bytes() + b'\n')
        lost = self.briefing('--working', '--session', change['session'])
        self.assertNotEqual(lost['replace']['focus']['catalogSha256'], focus['catalogSha256'])
        self.assertFalse(lost['replace']['focus']['eligible'])
        fresh = self.briefing('--working', '--session', change['session'])
        self.assertTrue(fresh.pop('resynced'))
        current = fresh.pop('session')
        self.assertEqual(fresh, self.briefing('--working'))
        self.assertEqual(self.briefing('--working', '--session', current)['replace'], {})
        for invalid in (current[:-1], current + 'x', '203:new:' + 'a'*64):
            with self.assertRaisesRegex(DiagnosticError, 'invalid-review-session'):
                self.briefing('--session', invalid)

    def test_review_session_selects_diagnostics_and_scratch_checks(self):
        receipts = self.rule(['scripts/wb_diag/run_task.py'])
        self.assertTrue({planner.CLI, planner.EXPORT, 'python3 scripts/test-updater-dev.py'}
                        <= set(receipts['required']))
        self.assertNotIn(planner.FULL, receipts['required'])
        replay = self.rule(['scripts/benchmark-plan-review.py'])
        self.assertTrue({planner.CLI, planner.EXPORT, 'review-check-selection',
                         'python3 scripts/benchmark-plan-review.py'} <= set(replay['required']))
        plan = self.rule(['scripts/wb_diag/review_session.py'])
        self.assertTrue({planner.CLI, planner.EXPORT, 'review-check-selection',
                         'python3 scripts/test-agent-tmp.py'} <= set(plan['required']))
        self.assertNotIn(planner.FULL, plan['required'])
        self.assertTrue(plan['needsReview'])

    def test_briefing_session_refresh_and_sweep(self):
        import agent_tmp as tmp
        import time
        from types import SimpleNamespace
        self.enterContext(patch.object(tmp, 'ROOT', self.root.parent))
        clock = self.enterContext(patch.object(tmp.time, 'time_ns', return_value=time.time_ns() + tmp.DAY))
        self.write('docs/foo.md')
        first = self.briefing('--session', '203:new')
        token = first.pop('session')
        self.assertEqual(first, self.briefing())
        folder = tmp.ROOT.joinpath(*tmp.PREFIX, '203', token.split(':')[1])
        def sweep():
            args = SimpleNamespace(action='sweep', agent='203', apply=True)
            with tmp.directory(None, tmp.ROOT) as root:
                return tmp.run(args, root, (*tmp.PREFIX, '203'))['counts']
        clock.return_value += 6 * tmp.DAY
        self.write('crates/protocol/src/new.rs', 'fn read() {}')
        change = self.briefing('--working', '--session', token)
        self.assertIn(planner.FULL, change['replace']['required'])
        self.assertEqual(self.briefing('--working', '--session', token)['replace'], {})
        full = self.briefing('--working', '--session', token, '--session-full')
        self.assertEqual(full.pop('session'), token)
        self.assertEqual(full, self.briefing('--working'))
        self.assertEqual(json.loads((folder / 'work/review.json').read_bytes()), full)
        clock.return_value += 2 * tmp.DAY
        self.assertEqual(sweep(), {'waiting': 1})
        clock.return_value += 5 * tmp.DAY
        self.assertEqual(sweep(), {'deleted': 1})
        self.assertFalse(folder.exists())
        with self.assertRaises(DiagnosticError):
            self.briefing('--session', token)

    def test_briefing_session_rejects_tampering_foreign_job_and_stale_writer(self):
        import agent_tmp as tmp
        from wb_diag import review_session
        self.enterContext(patch.object(tmp, 'ROOT', self.root.parent))
        result = self.briefing()
        token = review_session.update('203:new', lambda: result)['session']
        name = token.split(':')[1]
        folder = tmp.ROOT.joinpath(*tmp.PREFIX, '203', name)
        other = tmp.allocate('203', 'scratch', 'another-tool')
        for invalid in ('203:../bad', '205:' + name, '203:' + other.parent.name):
            with self.assertRaises(DiagnosticError):
                review_session.update(invalid, lambda: result)
        def race():
            review_session.update(token, lambda: result)
            return result
        with self.assertRaisesRegex(DiagnosticError, 'review-session-changed'):
            review_session.update(token, race)
        path = folder / 'work/review.json'
        previous = path.stat()
        def failed():
            raise FileNotFoundError()
        with self.assertRaises(FileNotFoundError):
            review_session.update(token, failed)
        self.assertEqual(path.stat().st_ino, previous.st_ino)
        with review_session.locked('203', name) as (job, work, owner, stamp):
            with self.assertRaisesRegex(DiagnosticError, 'review-session-busy'):
                review_session.update(token, lambda: result)
            tmp.save(job, owner, 'scratch', review_session.LABEL)
        with self.assertRaisesRegex(DiagnosticError, 'review-session-held'):
            review_session.update(token, lambda: result)
        with tmp.directory(None, folder) as job:
            tmp.save(job, owner, 'scratch', review_session.LABEL, tmp.inventory(job)[0])
        path.write_text('PRIVATE')
        with self.assertRaises(DiagnosticError):
            review_session.update(token, lambda: result)
        self.assertEqual(path.read_text(), 'PRIVATE')
        self.assertEqual(list(other.iterdir()), [])

    def test_briefing_failure_index_scopes_module_phase_and_status(self):
        from wb_diag import catalog
        from wb_test_support import native_fixture, seal, write
        self.enterContext(patch.object(catalog, 'ROOT', self.root.parent))
        self.write('apps/update/src/sample.rs', 'fn target() {}\n#[test]\nfn direct() { target(); }')
        self.assertEqual(self.briefing('--working', '--failures')['failures']['status'], 'index-missing')
        sources = []
        for index, (module, phase, outcome) in enumerate([
                ('sample', 'updater-unit-tests', 'FAILED'),
                ('foreign', 'updater-unit-tests', 'FAILED'),
                ('sample', 'worker-update-control', 'FAILED'),
                ('sample', 'updater-unit-tests', 'ok')]):
            folder = self.root.parent / f'20261229-131558-{index:08x}/result'
            folder.parent.mkdir()
            native_fixture(folder, count=1, passed=outcome == 'ok')
            data = json.loads((folder / 'report.json').read_bytes())
            cmd = data['commands'][0]
            test = module + '::tests::direct'
            cmd.update(name=phase, elapsedMs=1000 + index,
                       testArrival=dict(startedMs=0, results=[dict(name=test, outcome=outcome, atMs=20)]))
            (folder / cmd['stdout']).write_text(f'running 1 test\ntest {test} ... {outcome}\n')
            write(folder / 'report.json', data)
            seal(folder)
            sources.append(folder)
        catalog.add(sources, with_tests=True)
        with patch.object(catalog, 'database', wraps=catalog.database) as opened:
            result = self.briefing('--working', '--failures', '--auto-cost', '--context', 'release')
            opened.assert_called_once_with()
        failures = result['failures']
        self.assertEqual(failures['matchingRuns'], 1)
        self.assertEqual(failures['matches'], [dict(ref='@' + sources[0].parent.name,
                         test='sample::tests::direct', calls=['target'], mode='full',
                         newer=dict(ref='@' + sources[3].parent.name, mode='full', outcome='ok'))])
        self.assertEqual(result['history']['samples'], 1)
        self.assertFalse(failures['sourceRechecked'])
        self.assertEqual(result['required'], self.plan('--context', 'release')['required'])

    def history(self, *args):
        return self.advice(wb.run(wb.arguments(['plan-history', *args])))

    def test_history_first_parent_merge_root_empty_and_unusual_names(self):
        base = self.git('rev-parse', 'HEAD')
        self.git('switch', '-c', 'topic')
        self.write(planner.PHYSICAL)
        self.commit('side branch')
        self.git('switch', 'main')
        self.git('commit', '--allow-empty', '-m', 'empty')
        self.git('merge', '--no-ff', '-m', 'merge', 'topic')
        self.write('PRIVATE\nfile')
        self.write('scripts/not-classified.ps1')
        self.commit('PRIVATE')
        self.write('docs/local.md')
        result = self.history()
        self.assertEqual(result['commits'], 4)
        self.assertEqual(result['oldest'], base)
        self.assertEqual(result['empty'], 1)
        self.assertEqual(result['physicalOnly'], 1)
        self.assertEqual(result['unknownCommits'], 1)
        self.assertEqual(result['unknownPaths'], 2)
        self.assertEqual(result['unknownScripts'], {'scripts/not-classified.ps1': 1})
        self.assertEqual(result['topAreas']['docs'], 1)
        self.assertEqual(self.history('--ref', base)['commits'], 1)

    def test_history_module_counts_are_per_commit_and_preserve_renames(self):
        self.write(planner.PHYSICAL)
        self.write('apps/update/src/runtime_replacement/driver.rs')
        self.commit('two files one module')
        self.write(planner.PHYSICAL, 'changed')
        self.write('docs/example.md')
        self.commit('with docs')
        self.git('mv', planner.PHYSICAL, 'apps/update/src/supervisor.rs')
        self.commit('both modules')
        result = self.history('--count', '3', '--limit', '1')
        self.assertEqual(result['modules'], [dict(module='runtime_replacement', touched=3,
                                                    alone=1, plusDocs=1)])
        self.assertEqual(result['updaterCommits'], 3)
        self.assertEqual(result['physicalOnly'], 0)
        self.assertEqual(len(result['topAreas']), 1)
        self.assertEqual(self.history('--count', '1')['modules'][1]['module'], 'supervisor')

    def test_history_bad_bounds_ref_and_shallow(self):
        for args in [('--count', '0'), ('--count', '1001'), ('--limit', '21'), ('--ref=--help',)]:
            with self.assertRaises(DiagnosticError):
                self.history(*args)
        (self.root / '.git/shallow').write_text(self.git('rev-parse', 'HEAD') + '\n')
        with self.assertRaisesRegex(DiagnosticError, 'shallow-history'):
            self.history()

    def test_history_gap_rules_require_manual_and_local_checks(self):
        for name in ('update-desktop', 'update-refusal', 'update-chain', 'update-cycle', 'helper-recovery'):
            r = self.rule([f'scripts/test-windows-installed-{name}.ps1'])
            self.assertTrue({planner.FULL, 'installation-and-recovery', 'ownership-and-recovery',
                             'windows-installed-scenario'} <= set(r['required']))
            self.assertEqual('desktop-worker-integration' in r['required'], name != 'helper-recovery')
        for script, test, gate in (
                ('launcher-control.py', 'test_launcher_control.py', 'windows-launcher-recovery'),
                ('test-update-health-actor.ps1', 'test-update-activation-resident-proof.py', 'windows-health-actor'),
                ('diagnose-worker-idle-native.py', 'test-worker-idle-diagnostics.py', 'windows-idle-observation'),
                ('measure-worker-idle.ps1', 'test-worker-idle-diagnostics.py', 'windows-idle-observation')):
            result = self.rule(['scripts/' + script])
            self.assertTrue(result['needsReview'])
            self.assertTrue({gate, 'python3 scripts/' + test, 'review-check-selection'} <= set(result['required']))
        self.assertEqual(self.rule(['scripts/test-windows-installed-new.ps1'])['unknownPathsCount'], 1)

    def test_iteration_native_runner_and_bc76abd9(self):
        self.install_catalog()
        native = 'scripts/test-compiler-cache-native.ps1'
        checks = {'windows-runner-validation', 'review-check-selection', 'review-build-inputs',
                  'python3 scripts/test_prebuilt_test_report.py', 'python3 scripts/test-updater-dev.py',
                  planner.FULL}
        self.assertTrue(checks <= set(self.rule([native])['required']))
        for path in (native, 'scripts/check-updater.py', 'scripts/test-updater-dev.py'):
            self.write(path)
        self.commit('bc76abd9 runner paths')
        report = self.plan()
        self.assertEqual(report['unknownPathsCount'], 0)
        self.assertTrue(report['needsReview'])
        self.assertTrue(checks <= set(report['required']))
        self.assertEqual(report['reasons']['windows-runner'], ['windows-runner-validation'])
        self.assertEqual(report['iteration']['groups'], [])
        self.assertFalse(report['iteration']['automatic'])
        self.assertNotIn('windows-runner-validation', self.rule(['scripts/check-updater.py'])['required'])
        self.assertIn('python3 scripts/test-updater-dev.py',
                      self.rule(['scripts/wb_diag/check_plan.py'])['required'])
        self.write(planner.PHYSICAL)
        mixed = self.plan()
        self.assertIn('windows-runner', mixed['iteration']['uncoveredAreas'])
        self.assertEqual(mixed['iteration']['groups'], [planner.REPLACEMENT])
        self.assertFalse(mixed['iteration']['automatic'])
        self.assertTrue(checks <= set(self.plan('--compact')['required']))

    def test_iteration_journal_f801cc04_and_features_never_narrow(self):
        self.install_catalog()
        self.write(planner.PHYSICAL)
        self.write('apps/update/src/journal/runtime_replacement.rs')
        self.commit('f801cc04 replacement and journal paths')
        report = self.plan()
        focus = report['iteration']
        self.assertEqual(focus['groups'], [planner.REPLACEMENT])
        self.assertEqual(focus['uncoveredAreas'], ['package', 'updater'])
        self.assertEqual(focus['blockers'], ['outside-pilot'])
        self.assertFalse(focus['automatic'])
        self.assertTrue({planner.FULL, 'installation-and-recovery'} <= set(report['required']))
        self.git('update-ref', 'refs/remotes/origin/main', 'HEAD')
        self.write(planner.PHYSICAL, 'new')
        self.assertTrue(self.plan()['iteration']['automatic'])
        self.write('crates/update-runtime/Cargo.toml', '[features]')
        self.git('add', 'crates/update-runtime/Cargo.toml')
        result = self.plan()
        self.assertEqual(result['iteration']['uncoveredAreas'], ['build'])
        self.assertFalse(result['iteration']['automatic'])
        self.assertIn('review-build-inputs', result['required'])

    def test_iteration_rename_across_pilot_boundary_with_catalog(self):
        self.install_catalog()
        self.git('mv', 'crates/protocol/src/example.rs', 'dto.tmp')
        path = self.root / planner.PHYSICAL
        path.parent.mkdir(parents=True)
        self.git('mv', 'dto.tmp', planner.PHYSICAL)
        self.commit('move protocol file into pilot')
        report = self.plan()
        self.assertIn('compatibility-and-generation', report['required'])
        self.assertEqual(report['iteration']['blockers'], ['outside-pilot'])
        self.assertFalse(report['iteration']['automatic'])
        self.git('update-ref', 'refs/remotes/origin/main', 'HEAD')
        self.git('mv', planner.PHYSICAL, 'scripts/test-compiler-cache-native.ps1')
        result = self.plan()
        self.assertIn('windows-runner-validation', result['required'])
        self.assertIn('snapshot-unavailable', result['iteration']['blockers'])
        self.assertFalse(result['iteration']['automatic'])

    def test_iteration_replacement_keeps_block_requirements_and_compact(self):
        self.write(planner.PHYSICAL, 'PRIVATE')
        self.commit('physical')
        result = self.plan()
        focus = result['iteration']
        self.assertEqual(focus['areas'], [dict(id='runtime-replacement', reason='physical-file-change',
                                                layers=['committed'])])
        self.assertEqual(focus['blockers'], ['catalog-unavailable'])
        self.assertFalse(focus['automatic'])
        self.assertEqual(focus['groups'], [])
        self.assertTrue(result['needsReview'])
        self.assertTrue({planner.DEV, planner.FULL, 'installation-and-recovery'} <= set(result['required']))
        with patch.object(planner, 'iteration', side_effect=AssertionError('unexpected snapshot work')):
            self.assertEqual(self.plan('--compact'), planner.compact(result))
        self.assertIn('full-context', self.plan('--context', 'release')['iteration']['blockers'])

    def test_iteration_dirty_input_and_index_change_without_new_head(self):
        self.write(planner.PHYSICAL, 'one')
        snapshots = [self.plan()]
        self.git('add', planner.PHYSICAL)
        snapshots.append(self.plan())
        self.write(planner.PHYSICAL, 'two')
        snapshots.append(self.plan())
        self.write(planner.PHYSICAL, 'six')
        snapshots.append(self.plan())
        self.git('add', planner.PHYSICAL)
        self.write(planner.PHYSICAL, 'two')
        snapshots.append(self.plan())
        self.assertEqual(len({r['head'] for r in snapshots}), 1)
        hashes = {r['iteration']['localInputsSha256'] for r in snapshots}
        self.assertEqual(len(hashes), 5)
        self.assertTrue(all(h and len(h) == 64 for h in hashes))
        self.assertEqual(snapshots[-1], self.plan())

    def test_iteration_mixed_diff_rename_and_unknown(self):
        self.write(planner.PHYSICAL)
        self.write('crates/protocol/src/example.rs', 'changed')
        self.commit('mixed')
        result = self.plan()
        self.assertEqual(result['iteration']['uncoveredAreas'], ['protocol'])
        self.assertIn('outside-pilot', result['iteration']['blockers'])
        self.assertIn('compatibility-and-generation', result['required'])
        self.assertIn(planner.FULL, result['required'])
        self.git('mv', planner.PHYSICAL, 'PRIVATE')
        result = self.plan()['iteration']
        self.assertEqual(result['areas'][0]['layers'], ['committed', 'staged'])
        self.assertIn('unknown-path', result['blockers'])
        self.assertIsNone(result['localInputsSha256'])
        self.assertFalse(result['automatic'])

    def test_iteration_incomplete_git_and_unsupported_inputs(self):
        self.write('Cargo.toml', '[features]')
        self.assertIn('no-pilot-match', self.plan()['iteration']['blockers'])
        self.commit('features')
        self.write(planner.PHYSICAL)
        self.assertIn('missing-base', self.plan('--base', 'absent')['iteration']['blockers'])
        path = self.root / planner.PHYSICAL
        path.unlink()
        path.symlink_to(self.root / 'Cargo.toml')
        self.assertIn('snapshot-unavailable', self.plan()['iteration']['blockers'])
        self.commit('symlink')
        focus = self.plan()['iteration']
        self.assertIn('build', focus['uncoveredAreas'])
        self.assertIsNone(focus['localInputsSha256'])
        self.assertFalse(focus['automatic'])

    def test_pilot_keeps_both_suites(self):
        for name in ('scripts/d5-pilot.py', 'scripts/test-d5-pilot.py'):
            self.write(name)
            result = self.rule([name])
            self.assertIn('python3 scripts/test-d5-pilot.py', result['required'])
            self.assertIn(planner.CLI, result['required'])
            self.assertIn(planner.EXPORT, result['required'])

    def test_operator_and_reporting_keep_manual_review_and_specific_suites(self):
        self.write('scripts/test-installed-update-operator.py')
        self.write('scripts/observe-updater-run-native.py')
        narrow = self.plan()
        self.assertTrue(narrow['needsReview'])
        self.assertNotIn(planner.FULL, narrow['required'])
        self.assertIn('python3 scripts/test-installed-update-operator.py', narrow['required'])
        self.assertIn('python3 scripts/test-observe-updater-run-native.py', narrow['required'])
        self.write('scripts/update-installed.py')
        self.assertIn(planner.FULL, self.plan()['required'])
        self.write('scripts/lib/prebuilt-test-pair.ps1')
        self.write('scripts/PRIVATE.py')
        result = self.plan()
        self.assertEqual(result['unknownPathsCount'], 1)
        self.assertIn('installation-and-recovery', result['required'])
        self.assertIn('python3 scripts/test-installed-cycle.py', result['required'])
        self.assertIn('python3 scripts/test_prebuilt_test_report.py', result['required'])
        self.assertIn('python3 scripts/test-updater-dev.py', result['required'])

    def test_inventory_has_targeted_checks(self):
        for path in ('scripts/storage_audit.py', 'scripts/test-storage-audit.py', 'scripts/storage_review.py'):
            self.write(path)
            required = self.plan()['required']
            self.assertIn('python3 scripts/test-storage-audit.py', required)
            self.assertIn(planner.EXPORT, required)
            self.assertIn('review-check-selection', required)
            (self.root / path).unlink()

    def test_transfer_inventory_selection(self):
        for path in ('scripts/storage_transfers.py', 'scripts/test-storage-transfers.py', 'scripts/storage_audit.py',
                     'scripts/transfer_ledger.py', 'scripts/storage_owners.py', 'scripts/storage_inbox.py'):
            self.write(path)
            self.assertIn(planner.TRANSFERS, self.plan()['required'])
            (self.root / path).unlink()

    def test_inbox_checks_cover_entry_and_storage(self):
        for name in ('storage_inbox.py', 'storage_growth.py', 'wb_diag/storage.py',
                     'test-storage-inbox.py', 'wb_diag/brief.py',
                     'storage_review.py', 'agent_tmp.py', 'storage_owners.py'):
            path = 'scripts/' + name
            self.write(path)
            self.assertIn(planner.INBOX, self.plan()['required'])
            (self.root / path).unlink()

    def test_owner_checks_follow_both_dependencies(self):
        for name in ('storage_owners.py', 'test-storage-owners.py', 'agent_tmp.py',
                     'storage_review.py', 'storage_audit.py'):
            path = 'scripts/' + name
            self.write(path)
            self.assertIn('python3 scripts/test-storage-owners.py', self.plan()['required'])
            (self.root / path).unlink()

    def test_scratch_tool_keeps_cleanup_tests(self):
        for path in ('scripts/agent_tmp.py', 'scripts/test-agent-tmp.py'):
            self.write(path)
            required = self.plan()['required']
            self.assertIn('python3 scripts/test-agent-tmp.py', required)
            self.assertIn(planner.EXPORT, required)
            self.assertIn('review-check-selection', required)
            (self.root / path).unlink()

    def test_build_tools_keep_their_own_checks_alongside_full(self):
        for name, check in [('check-scaffold.mjs', planner.SCAFFOLD),
                            ('export-source.py', planner.EXPORT),
                            ('test-export-source.py', planner.EXPORT)]:
            with self.subTest(name=name):
                path = 'scripts/' + name
                self.write(path)
                required = self.plan()['required']
                self.assertIn(check, required)
                self.assertIn(planner.FULL, required)
                self.assertIn('review-check-selection', required)
                (self.root / path).unlink()

    def test_clean_scope_and_invalid_refs_cannot_claim_readiness(self):
        self.assertIn('empty-selection', self.plan()['problems'])
        for ref in ('missing', 'HEAD:PRIVATE', '--help'):
            r = self.plan('--base=' + ref)
            self.assertTrue(r['needsReview'])
            self.assertIn('missing-base', r['problems'])
        self.write('ui/file.ts')
        self.assertIn(planner.FULL, self.plan('--base=missing')['required'])

    def test_union_across_all_layers_and_unusual_paths(self):
        self.write('docs/a b.md')
        self.commit('docs only')
        self.assertEqual(self.plan()['required'], [planner.SCAFFOLD])
        self.write('scripts/wb_diag/check_plan.py')
        self.git('add', 'scripts')
        self.write('crates/protocol/src/example.rs', 'updated')
        self.write('docs/example.html')
        self.write('PRIVATE\n--file')
        before = self.git('status', '--porcelain=v1', '-z')
        result = self.plan()
        self.assertEqual(before, self.git('status', '--porcelain=v1', '-z'))
        self.assertEqual(result['layers'], dict(committed=1, staged=1, unstaged=1, untracked=2))
        self.assertEqual(result['unknownPathsCount'], 1)
        self.assertTrue(result['needsReview'])
        self.assertTrue({planner.FULL, planner.EXPORT, planner.CLI, planner.SCAFFOLD,
                         'compatibility-and-generation', 'browser-review'}.issubset(result['required']))

    def test_rename_delete_and_unstaged_reversal_keep_both_scopes(self):
        self.git('mv', 'crates/protocol/src/example.rs', 'docs/moved.md')
        result = self.plan()
        self.assertEqual(result['scope'], {'docs': 1, 'protocol': 1})
        self.assertIn(planner.FULL, result['required'])
        (self.root / 'docs/moved.md').unlink()
        self.write('crates/protocol/src/example.rs')
        self.assertIn(planner.FULL, self.plan()['required'])
        (self.root / 'crates/protocol/src/example.rs').unlink()
        self.commit('removed dto')
        self.assertIn(planner.FULL, self.plan()['required'])

    def test_uses_merge_base_without_counting_other_branch_work(self):
        fork = self.git('rev-parse', 'HEAD')
        self.git('switch', '-qc', 'other')
        self.write('ui/feature.ts')
        self.commit('peer')
        self.git('switch', '-q', 'main')
        self.write('docs/readme.md')
        self.commit('local')
        r = self.plan('--base', 'other')
        self.assertEqual(r['mergeBase'], fork)
        self.assertNotEqual(r['base'], r['mergeBase'])
        self.assertEqual(r['scope'], {'docs': 1})

    def test_conflicts_and_missing_repository_require_review(self):
        self.git('switch', '-qc', 'other')
        self.write('docs/start.md', 'peer')
        self.commit('peer')
        self.git('switch', '-q', 'main')
        self.write('docs/start.md', 'main')
        self.commit('local')
        self.git('merge', '--no-commit', 'other', ok=False)
        self.assertIn('unmerged-index', self.plan()['problems'])
        with patch.object(planner, 'ROOT', self.root / 'docs'):
            self.assertIn('git-unavailable-or-incomplete', self.plan()['problems'])

    def test_hidden_index_flags_and_unmapped_files_block_shortcuts(self):
        path = 'crates/protocol/src/example.rs'
        for flag in ('assume-unchanged', 'skip-worktree'):
            self.git('update-index', '--' + flag, path)
            self.assertIn('hidden-index-flags', self.plan()['problems'])
            self.git('update-index', '--no-' + flag, path)
        self.write('scripts/PRIVATE.py')
        result = self.plan()
        self.assertTrue(result['needsReview'])
        self.assertIn('classify-unmapped-changes', result['required'])

    def test_archive_advice_is_disposable_and_never_requests_apply(self):
        self.write('scripts/maintain-updater-archives.ps1')
        result = self.plan()
        self.assertIn('python3 scripts/test_updater_archive_retention.py', result['required'])
        self.assertNotIn('-Apply', json.dumps(result))
        self.assertTrue(result['needsReview'])

    def test_context_and_risk_only_add_obligations(self):
        health = 'apps/update/src/health.rs'
        self.write(health)
        initial = self.plan()
        self.assertIn(planner.DEV, initial['required'])
        self.assertTrue(initial['needsReview'])
        args = []
        for context in planner.CONTEXTS:
            args.extend(('--context', context))
            r = self.rule([health], '--context', context)
            self.assertIn(planner.FULL, r['required'])
            self.assertTrue(set(initial['required']).issubset(r['required']))
            if context == 'main33':
                self.assertIn('Main33', r['required'])
        combined = self.plan(*args)
        self.assertEqual(combined['context'], sorted(planner.CONTEXTS))
        self.assertEqual(combined['required'], self.rule([health], *args)['required'])
        paths = [health]
        for path, check in [('apps/update/src/journal/v.rs', 'installation-and-recovery'),
                            ('apps/update/src/supervisor.rs', 'ownership-and-recovery'),
                            ('crates/transport/src/frame.rs', 'transport-integration'),
                            ('apps/controller/src/lib.rs', 'desktop-worker-integration'),
                            ('apps/update/src/desktop_session.rs', 'desktop-worker-integration'),
                            ('scripts/test-workflow-drafts.mjs', 'npm run test:workflow-drafts'),
                            ('scripts/check-updater.py', 'review-check-selection')]:
            with self.subTest(path=path):
                self.write(path)
                paths.append(path)
                required = self.rule([health, path])['required']
                self.assertIn(planner.FULL, required)
                self.assertIn(check, required)
        combined = self.plan()
        self.assertEqual(combined['changedPaths'], len(paths))
        self.assertEqual(combined['required'], self.rule(paths)['required'])
