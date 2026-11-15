"""Readonly reader regressions; synthetic logs do not prove Windows execution."""
import importlib.util
import inspect
from pathlib import Path
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('peer_boundaries', Path(__file__).with_name('update-two-generations-proof.py'))
p = importlib.util.module_from_spec(spec); spec.loader.exec_module(p)
resident = p.f.resident


def sdk27_log():
    suite = p.SCHEMA27_PEERS
    return ('running 3 tests\n' + ''.join('test '+name+' ... ok\n' for name in suite['required'])
            + 'test '+suite['ignored'][0]+' ... ignored, Original owned local peer child only\n'
            + 'test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 10 filtered out; finished in 0.72s\n')


class PeerBoundaries(unittest.TestCase):
    def test_sdk27_requires_both_real_peer_cases_and_the_exact_fixture_helper(self):
        resident.verify_peer_suite(sdk27_log(), p.SCHEMA27_PEERS)

    def test_missing_renamed_skipped_duplicated_or_extra_cases_cannot_pass(self):
        log = sdk27_log(); case = p.SCHEMA27_PEERS['required'][0]; helper = p.SCHEMA27_PEERS['ignored'][0]
        for bad in (
            log.replace('test '+case+' ... ok\n', ''),
            log.replace(case, 'unrelated_case'),
            log.replace('test '+case+' ... ok', 'test '+case+' ... ignored').replace('2 passed; 0 failed; 1 ignored', '1 passed; 0 failed; 2 ignored'),
            log.replace('test '+helper+' ... ignored, Original owned local peer child only\n', ''),
            log+log,
            log.replace('2 passed', 'true passed'),
            log.replace('running 3 tests', 'running 4 tests').replace('2 passed', '3 passed')+'test unrelated_case ... ok\n',
            log.replace(case, p.SCHEMA27_PEERS['required'][1]),
            log.replace('1 ignored', '0 ignored'),
        ):
            with self.subTest(log=bad), self.assertRaises(ValueError):
                resident.verify_peer_suite(bad, p.SCHEMA27_PEERS)

    def test_legacy_defaults_remain_frozen_and_only_schema27_selects_the_new_suite(self):
        self.assertIs(inspect.signature(resident.verify_boundaries).parameters['peer_suite'].default, None)
        for module in (p.bootstrap, p.k, p.f):
            self.assertIs(inspect.signature(module.verify_boundaries).parameters['resident_peer_suite'].default, None)
        for profile, expected in ((p.PROFILE,None),('worker19-updater26',None),('worker19-updater27-desktop',p.SCHEMA27_PEERS)):
            with patch.object(p.bootstrap, 'verify_boundaries') as call, patch.object(p, 'verify_two_generation_boundaries'):
                p.verify_boundaries([], {}, profile=profile)
                self.assertEqual(call.call_args.kwargs['resident_peer_suite'], expected)


if __name__ == '__main__': unittest.main()
