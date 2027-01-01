"""Exercise deletion only under disposable roots."""
from contextlib import redirect_stdout, redirect_stderr
import fcntl
import io
import json
import os
from pathlib import Path
import tempfile
import time
import unittest
from unittest.mock import patch

import agent_tmp as tmp


class Scratch(unittest.TestCase):
    def setUp(self):
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.enterContext(patch.object(tmp, 'ROOT', self.root))
        self.clock = self.enterContext(patch.object(tmp.time, 'time_ns', return_value=time.time_ns() + 10**10))

    def cli(self, *args, agent='203'):
        with redirect_stdout(io.StringIO()) as out, redirect_stderr(io.StringIO()) as err:
            tmp.main(['--agent', agent, *args])
        self.err = err.getvalue()
        return Path(out.getvalue().strip()) if args[0] == 'new' else json.loads(out.getvalue())

    def released(self, agent='203'):
        work = self.cli('new', agent=agent)
        (work / 'nested').mkdir()
        (work / 'nested/out').write_text('test')
        self.cli('release', work.parent.name, agent=agent)
        return work

    def apply(self):
        return self.cli('sweep', '--apply')['counts']

    def test_deadline_and_scope(self):
        self.assertEqual(self.cli('sweep')['counts'], {})
        self.assertFalse(list(self.root.iterdir()))
        work = self.released()
        other = self.released('205')
        held = self.cli('new')
        self.clock.return_value += tmp.WEEK - 1
        self.assertEqual(self.apply(), {'waiting': 1, 'held': 1})
        self.clock.return_value += 1
        self.assertEqual(self.cli('sweep')['counts'], {'eligible': 1, 'review-held': 1})
        self.assertTrue(work.exists())
        self.assertEqual(self.apply(), {'deleted': 1, 'review-held': 1})
        self.assertFalse(work.parent.exists())
        self.assertTrue(held.exists() and other.exists())

    def test_changed_hold_and_resubmit(self):
        work = self.released()
        name = work.parent.name
        (work / 'nested/out').write_text('longer')
        self.clock.return_value += tmp.WEEK
        self.assertEqual(self.apply(), {'changed': 1})
        with self.assertRaises(ValueError):
            self.cli('release', name)
        self.cli('hold', name)
        self.assertEqual(self.apply(), {'held': 1})
        self.cli('release', name)
        self.assertEqual(self.apply(), {'waiting': 1})
        self.clock.return_value += tmp.WEEK
        new = self.cli('new', '--sweep')
        self.assertEqual(json.loads(self.err)['counts'], {'deleted': 1})
        self.assertTrue(new.exists())
        self.assertFalse(work.exists())

    def test_hold_cancels_and_protected_release_fails(self):
        work = self.released()
        self.cli('hold', work.parent.name)
        self.assertEqual(self.apply(), {'held': 1})
        (work / '.keep').touch()
        with self.assertRaises(tmp.Refused):
            self.cli('release', work.parent.name)
        self.clock.return_value += tmp.WEEK
        report = self.cli('sweep', '--apply')
        self.assertEqual(report['sample'], [[work.parent.name, 'review-held']])
        self.assertTrue(work.exists())

    def test_protection(self):
        outside = self.root / 'important'
        outside.write_text('safe')
        work = self.released()
        self.clock.return_value += tmp.WEEK
        for name in ('.git', '.keep', 'tasks.sqlite-wal', 'CONFIG.JSON', 'worker.local.json', '.env.local', 'data.db'):
            p = work / 'nested' / name
            p.touch()
            self.assertEqual(self.apply(), {'protected': 1})
            p.unlink()
        link = work / 'nested/link'
        for create in (lambda: link.symlink_to(self.root), lambda: link.hardlink_to(outside),
                       lambda: os.mkfifo(link)):
            create()
            self.assertEqual(self.apply(), {'link-or-special': 1})
            link.unlink()
        self.assertEqual(outside.read_text(), 'safe')
        self.assertTrue(work.exists())

    def test_metadata_and_lock(self):
        work = self.released()
        base = work.parent.parent
        self.clock.return_value += tmp.WEEK
        (base / 'unmanaged').mkdir()
        with tmp.directory(None, base) as fd:
            fcntl.flock(fd, fcntl.LOCK_EX)
            with self.assertRaises(BlockingIOError):
                self.apply()
        (work.parent / tmp.RECORD).write_text('{')
        self.assertEqual(self.apply(), {'unknown': 1, 'error': 1})
        self.assertTrue(work.exists())

    def test_invalid_inputs_and_parent_symlink(self):
        for agent, args in [('..', ('new',)), ('203', ('release', '../x'))]:
            with self.assertRaises(SystemExit):
                self.cli(*args, agent=agent)
        (self.root / '.winbridge').symlink_to(self.root)
        with self.assertRaises(OSError):
            self.cli('new')
        self.assertFalse((self.root / tmp.PREFIX[-1]).exists())

    def test_replacement_and_mount(self):
        work = self.released()
        self.clock.return_value += tmp.WEEK
        original = tmp.mount
        with patch.object(tmp, 'mount', lambda fd: -1 if os.readlink(f'/proc/self/fd/{fd}').endswith('/nested')
                   else original(fd)):
            self.assertEqual(self.apply(), {'mount': 1})
        work.rename(work.parent / 'old')
        work.mkdir()
        self.assertEqual(self.apply(), {'unexpected-entry': 1})
        self.assertTrue((work.parent / 'old/nested/out').exists())


if __name__ == '__main__':
    unittest.main()
