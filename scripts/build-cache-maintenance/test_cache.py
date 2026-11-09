import contextlib
import io
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import cache_common as cache


class CacheSafetyTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name) / "repo"
        self.root.mkdir()

    def make(self, name, contents="generated"):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(contents)
        return path

    def clean_idle(self):
        with patch.object(cache, "active_processes", return_value=[]), \
                patch.object(cache, "cleanup_lock", return_value=contextlib.nullcontext()), \
                contextlib.redirect_stdout(io.StringIO()):
            cache.clean(self.root)

    def test_only_build_directories_are_removed_and_repeat_is_empty(self):
        artifacts = [self.make("target/debug/test-bin"),
                     self.make("apps/desktop/src-tauri/target/debug/test-bin"),
                     self.make(".winbridge/netwatch-unix/run1/project/cache/debug/test-bin")]
        preserved = [self.make(".winbridge/netwatch-unix/run1/state/journal.sqlite"),
                     self.make(".winbridge/netwatch-unix/run1/report.json"),
                     self.make(".winbridge/netwatch-unix/run1/worker.local.json"),
                     self.make(".winbridge/controller-runtime-updates/run1/worker"),
                     self.make(".winbridge/research/actor-model/probe/Cargo.toml")]
        self.assertEqual(len(cache.candidates(self.root)), 3)
        self.clean_idle()
        self.assertTrue(all(not p.exists() for p in artifacts))
        self.assertTrue(all(p.read_text() == "generated" for p in preserved))
        self.assertEqual(cache.candidates(self.root), [])
        self.clean_idle()

    def test_symlink_cache_root_or_ancestor_is_refused(self):
        outside = self.root.parent / "outside"
        outside.mkdir()
        (outside / "keep").write_text("important")
        (self.root / "target").symlink_to(outside, target_is_directory=True)
        with self.assertRaisesRegex(RuntimeError, "Символическая"):
            self.clean_idle()
        self.assertEqual((outside / "keep").read_text(), "important")
        (self.root / "target").unlink()
        (outside / "src-tauri/target").mkdir(parents=True)
        (self.root / "apps").mkdir()
        (self.root / "apps/desktop").symlink_to(outside, target_is_directory=True)
        with self.assertRaisesRegex(RuntimeError, "Символическая"):
            cache.inspect(self.root, self.root / "apps/desktop/src-tauri/target")

    def test_interior_symlink_never_deletes_its_destination(self):
        outside = self.root.parent / "outside.txt"
        outside.write_text("important")
        self.make("target/debug/artifact")
        (self.root / "target/debug/link").symlink_to(outside)
        self.clean_idle()
        self.assertEqual(outside.read_text(), "important")

    def test_state_file_in_later_candidate_prevents_all_deletion(self):
        first = self.make("apps/desktop/src-tauri/target/debug/artifact")
        state = self.make("target/debug/worker.sqlite")
        with self.assertRaisesRegex(RuntimeError, "config/state"):
            self.clean_idle()
        self.assertTrue(first.exists())
        self.assertTrue(state.exists())

    def test_paths_outside_allowlist_are_refused(self):
        for name in [".winbridge/controller-session", "other/target",
                     "other/.winbridge/netwatch-unix/run/project/cache"]:
            directory = self.root / name
            directory.mkdir(parents=True)
            with self.assertRaisesRegex(RuntimeError, "вне списка"):
                cache.inspect(self.root, directory)

    def test_busy_process_prevents_deletion(self):
        artifact = self.make("target/debug/artifact")
        with patch.object(cache, "active_processes", return_value=["PID 123: cargo"]), \
                patch.object(cache, "cleanup_lock", return_value=contextlib.nullcontext()):
            with self.assertRaisesRegex(RuntimeError, "PID 123"):
                cache.clean(self.root)
        self.assertTrue(artifact.exists())

    def test_actual_process_cwd_is_detected(self):
        artifact = self.make("target/debug/artifact")
        with subprocess.Popen([sys.executable, "-c", "import time; time.sleep(30)"],
                              cwd=artifact.parent) as child:
            try:
                found = cache.active_processes([self.root / "target"])
                self.assertTrue(any(f"PID {child.pid}:" in item for item in found), found)
            finally:
                child.terminate()
                child.wait(timeout=5)

    def test_cli_help_or_unknown_arguments_never_clean(self):
        folder = self.root / "scripts/build-cache-maintenance"
        folder.mkdir(parents=True)
        for name in ["cache_common.py", "clean.py", "show.py"]:
            shutil.copyfile(Path(__file__).parent / name, folder / name)
        self.make("Cargo.toml", "[workspace]")
        self.make("AGENTS.md", "fixture")
        artifact = self.make("target/debug/artifact")
        for script in ["clean.py", "show.py"]:
            for argument, code in [("--help", 0), ("--arbitrary-path", 2)]:
                result = subprocess.run([sys.executable, str(folder / script), argument],
                                        capture_output=True, text=True)
                self.assertEqual(result.returncode, code, result.stderr)
                self.assertTrue(artifact.exists())


if __name__ == "__main__":
    unittest.main()
