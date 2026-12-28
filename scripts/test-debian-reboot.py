"""Offline continuity checks. No controllers or Windows processes required."""
from copy import deepcopy
from pathlib import Path
import runpy
import unittest

compare = runpy.run_path(str(Path(__file__).with_name('check-debian-reboot.py')))['compare']


class RebootTests(unittest.TestCase):
    def setUp(self):
        self.before = dict(bootId='boot1', launcher=dict(requestId='old', sessionId='control',
                                                      run=dict(id=27), trackedUpdates=['successor']))
        for role in ('working', 'test'):
            self.before[role] = dict(generation='original', sessionId='first', workerGeneration=role,
                                     taskId='fixture', context=dict(journalIncarnation='journal'))
        self.after = deepcopy(self.before)
        self.after['bootId'] = 'boot2'
        self.after['launcher']['requestId'] = 'fresh'
        for role in ('working', 'test'):
            self.after[role].update(generation='restarted', sessionId='second')

    def test_reconnect(self):
        compare(self.before, self.after)

    def test_controller_restart_only(self):
        self.after['bootId'] = self.before['bootId']
        with self.assertRaises(ValueError):
            compare(self.before, self.after)

    def test_both_connections_required(self):
        for role in ('working', 'test'):
            for field in self.before[role]:
                with self.subTest(role=role, field=field), self.assertRaises(ValueError):
                    changed = deepcopy(self.after)
                    changed[role][field] = (self.before[role][field] if field in ('generation', 'sessionId')
                                            else 'different')
                    compare(self.before, changed)

    def test_launcher_replay_or_replacement(self):
        for field in self.before['launcher']:
            with self.subTest(field=field), self.assertRaises(ValueError):
                changed = deepcopy(self.after)
                changed['launcher'][field] = 'old' if field == 'requestId' else 'different'
                compare(self.before, changed)

    def test_incomplete_baseline(self):
        del self.before['working']['context']
        with self.assertRaises(ValueError):
            compare(self.before, self.after)


if __name__ == '__main__':
    unittest.main()
