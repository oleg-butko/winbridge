#!/usr/bin/env python3
"""CPU attribution across worker snapshots; no native execution claim."""
import copy
from pathlib import Path
import runpy
import unittest

diagnostics = runpy.run_path(str(Path(__file__).with_name('diagnose-worker-idle-native.py')))
compare = diagnostics['compare']
visibility = diagnostics['desktop_main_visibility']


class ThreadAttribution(unittest.TestCase):
    def samples(self):
        row = dict(pid=10, startedUtc='2026-11-26T00:00:00Z', path='worker.exe',
                   role='worker', desktopPid=None, utc='2026-11-26T00:01:00Z',
                   cpuMs=100, userMs=60, kernelMs=40,
                   threads=[dict(id=1, startedUtc='a', name='activation-receiver', cpuMs=10),
                            dict(id=2, startedUtc='b', name='old-thread', cpuMs=20)])
        first = dict(workerPid=10, processes=[row], skipped=[])
        last = copy.deepcopy(first)
        last['processes'][0].update(utc='2026-11-26T00:01:10Z', cpuMs=200, userMs=120, kernelMs=80,
            threads=[dict(id=1, startedUtc='a', name='activation-receiver', cpuMs=90),
                     dict(id=2, startedUtc='c', name='reused-tid', cpuMs=2000)])
        return first, last

    def test_reused_tid_does_not_receive_previous_thread_cpu(self):
        first, last = self.samples()
        result = compare(first, last)['processes'][0]
        self.assertEqual(result['hottestThreads'],
                         [dict(id=1, startedUtc='a', name='activation-receiver', cpuMs=80)])
        self.assertEqual(result['percentOfOneCore'], 1)

    def test_legacy_saved_snapshots_remain_readable(self):
        first, last = self.samples()
        for sample in (first, last):
            sample['processes'][0]['threads'] = sample['processes'][0]['threads'][:1]
            for thread in sample['processes'][0]['threads']:
                del thread['startedUtc']
                del thread['name']
        self.assertEqual(compare(first, last)['processes'][0]['hottestThreads'],
                         [dict(id=1, startedUtc=None, name=None, cpuMs=80)])


class MainWindowVisibility(unittest.TestCase):
    def window(self, title, visible):
        return dict(windowClass='Tauri Window', title=title, visible=visible)

    def test_visible_popup_does_not_hide_knowledge_of_hidden_main(self):
        popup = self.window('WinBridge — требуется внимание', True)
        main = self.window('WinBridge - журнал задач', False)
        self.assertIs(visibility([popup, main]), False)
        self.assertIs(visibility([dict(main, visible=True), dict(popup, visible=False)]), True)
        self.assertIsNone(visibility([main, dict(main)]))

    def test_unknown_and_single_test_windows(self):
        self.assertIsNone(visibility([]))
        self.assertIsNone(visibility([self.window('WinBridge — требуется внимание', True)]))
        self.assertIsNone(visibility([self.window('unknown', True), self.window('other', False)]))
        self.assertIs(visibility([self.window('WinBridge - TEST: idle CPU', True)]), True)


if __name__ == '__main__':
    unittest.main()
