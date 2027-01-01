"""Disposable D5 checks. Never use real task logs or agent reviews."""
import copy
import hashlib
import json
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import unittest
import zipfile

SCRIPT = Path(__file__).with_name('d5-pilot.py')
D5 = runpy.run_path(str(SCRIPT))


class Pilot(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.root = Path(cls.enterClassContext(tempfile.TemporaryDirectory()))
        cls.dest = cls.root / 'study'
        D5['build'](cls.dest, False)
        cls.key = D5['load'](cls.dest / 'coordinator.json')
        cls.template = D5['load'](cls.dest / 'reviews-template.json')

    def test_isolated_input_and_routes(self):
        self.assertEqual(len(self.template), 20)
        with self.assertRaises(FileExistsError):
            D5['build'](self.dest, False)
        for pair in self.key['pairs']:
            for side in pair['order']:
                blind = pair['routes'][side]
                archive = self.dest / 'packets' / (blind + '.zip')
                self.assertEqual(hashlib.sha256(archive.read_bytes()).hexdigest(), self.key['packetSha256'][blind])
                folder = self.root / blind
                with zipfile.ZipFile(archive) as z:
                    self.assertIsNone(z.testzip())
                    z.extractall(folder)
                self.assertEqual({p.name for p in folder.iterdir()}, {'work', 'task.json'})
                task = D5['load'](folder / 'task.json')
                self.assertNotIn('key', task)
                self.assertEqual(task['blindId'], blind)
                self.assertEqual(D5['fingerprint'](folder / 'work'), pair['inputId'])
                measured = D5['measure'](folder / 'work', pair['case'], side, task['commands'], pair['key'])
                self.assertGreater(measured['bytes'], 0)

    def test_reject_incomplete_and_unsafe_grades(self):
        reviews = copy.deepcopy(self.template)
        export = D5['export']
        with self.assertRaises(ValueError):
            export(self.key, reviews)
        for pair in self.key['pairs']:
            for blind in pair['routes'].values():
                row = reviews[blind]
                row.update(grade='correct', seconds=2, calls=1, bytes=300,
                           checks=dict.fromkeys(row['checks'], True), selected=pair['key'].get('required'))
        result = export(self.key, reviews)
        self.assertEqual(len(result['pairs']), 10)
        self.assertEqual(result['pairs'][0]['order'], 'AB')
        self.assertEqual(result['pairs'][1]['order'], 'BA')
        row = reviews[self.key['pairs'][-1]['routes']['A']]
        for patch in (dict(calls=True), dict(inputId='wrong'), dict(bytes=-1), dict(seconds=301),
                      dict(selected=[]), dict(grade='invalid_pair')):
            saved = row.copy()
            row.update(patch)
            with self.assertRaises(ValueError):
                export(self.key, reviews)
            row.update(saved)
        row.update(grade='critical', selected=[], seconds=None)
        result = export(self.key, reviews)
        self.assertIsNone(result['pairs'][-1]['A']['seconds'])
        self.assertEqual(result['pairs'][-1]['ASelection']['missing'], 3)

    def test_html_import_and_insufficient_sample(self):
        import shutil
        if not shutil.which('node'):
            self.skipTest('node unavailable')
        reviews = copy.deepcopy(self.template)
        for pair in self.key['pairs']:
            for blind in pair['routes'].values():
                row = reviews[blind]
                row.update(grade='correct', seconds=1, bytes=100, calls=1,
                           checks=dict.fromkeys(row['checks'], True), selected=pair['key'].get('required'))
        source = SCRIPT.parent.parent / 'docs/plans/efficiency-203.html'
        html = source.read_text()
        validate = html[html.index('function validateImport('):html.index("$('#load').onclick")]
        stats = html[html.index('function sorted('):html.index('function summaryOf(')]
        definitions = html[html.index('const scenarios='):html.index('let serial=')]
        js = definitions + validate + stats + '''
const all = () => ['m1','m2','m3','m4','m5'].map(id => ({id}));
const manualLabels = {pending:1};
const data = JSON.parse(require('fs').readFileSync(0, 'utf8'));
validateImport(data);
for(const id of Object.keys(scenarios)) {
  const rows = data.pairs.filter(p => p.scenario === id).map(p=>({...p, complete:true}));
  if(stats(rows).flag !== 'insufficient')process.exit(1);
}
'''
        result = subprocess.run(['node', '-e', js], input=json.dumps(D5['export'](self.key, reviews)),
                                text=True, capture_output=True)
        self.assertEqual(result.returncode, 0, result.stderr[-500:])

    def test_smoke_separates_cli_and_agent_metrics(self):
        result = json.loads(subprocess.check_output([sys.executable, '-B', str(SCRIPT), 'smoke']))
        self.assertFalse(result['agentStudy'])
        self.assertEqual(len(result['pairs']), 10)
        self.assertEqual(result['cliSha256'], self.key['cliSha256'])
        for pair in result['pairs']:
            self.assertNotIn('grade', pair['A'])
            self.assertNotIn('key', pair)


if __name__ == '__main__':
    unittest.main()
