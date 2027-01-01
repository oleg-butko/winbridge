"""Exercise real runtime build scripts across two worktrees and one Cargo target."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
CARGO = shutil.which('cargo') or '/home/user1/.local/bin/cargo'


class RuntimeSourceTracking(unittest.TestCase):
    def test_standard_windows_build_enables_snapshot_reads_without_validation(self):
        # Standard builds the workspace with only the worker feature, unlike full.
        tree = subprocess.check_output([
            CARGO, 'tree', '--locked', '--offline', '--workspace', '--edges', 'normal',
            '--target', 'x86_64-pc-windows-msvc', '--features', 'winbridge-worker/bundled-sqlite',
            '--prefix', 'none', '--format', '{p} [{f}]',
        ], cwd=ROOT, text=True)
        for package in ('winbridge-worker-runtime', 'winbridge-update', 'winbridge-update-runtime'):
            rows = [line for line in tree.splitlines() if line.startswith(package + ' v')]
            self.assertTrue(rows, package)
            for row in rows:
                features = row.rsplit('[', 1)[1].split(']', 1)[0].split(',')
                self.assertIn('bundled-sqlite', features, row)
                self.assertNotIn('update-validation', features, row)

    def test_sdk_switches_recompile_both_external_runtime_trees(self):
        with tempfile.TemporaryDirectory(prefix='winbridge-runtime-tracking-') as directory:
            base = Path(directory)
            target = base/'target'
            roots = []
            for version in (26, 25):
                root = base/str(version)
                roots.append(root)
                (root/'cli/src').mkdir(parents=True)
                (root/'Cargo.toml').write_text(
                    '[workspace]\nmembers=["cli","crates/update-runtime","crates/worker-runtime"]\nresolver="2"\n')
                (root/'cli/Cargo.toml').write_text(
                    '[package]\nname="tracking-cli"\nversion="0.1.0"\nedition="2021"\n'
                    '[dependencies]\ntracking-update={path="../crates/update-runtime"}\n'
                    'tracking-worker={path="../crates/worker-runtime"}\n')
                (root/'cli/src/main.rs').write_text(
                    'fn main(){println!("{} {}",tracking_update::version(),tracking_worker::version());}')
                for role in ('update', 'worker'):
                    package = root/('crates/'+role+'-runtime')
                    package.mkdir(parents=True)
                    source = root/('apps/'+role+'/src')
                    source.mkdir(parents=True)
                    (source/'lib.rs').write_text('pub fn version()->u32{'+str(version)+'}')
                    (package/'Cargo.toml').write_text(
                        '[package]\nname="tracking-'+role+'"\nversion="0.1.0"\nedition="2021"\n'
                        '[lib]\npath="../../apps/'+role+'/src/lib.rs"\n')
                    shutil.copyfile(ROOT/('crates/'+role+'-runtime/build.rs'), package/'build.rs')
            # Every source tree exists before the first build. Newer cached
            # artifacts must not hide the older mtime of the other checkout.
            for index in (1, 0, 1, 0):
                root = roots[index]
                env = dict(os.environ, CARGO_INCREMENTAL='0', CARGO_TARGET_DIR=str(target),
                           WINBRIDGE_BUILD_WORKSPACE=str(root))
                result = subprocess.run([CARGO, 'build', '--workspace', '--offline'],
                    cwd=root, env=env, capture_output=True, text=True, timeout=60)
                self.assertEqual(result.returncode, 0, result.stderr)
                image = target/'debug'/('tracking-cli.exe' if os.name == 'nt' else 'tracking-cli')
                actual = subprocess.check_output([str(image)], text=True, timeout=10).strip()
                self.assertEqual(actual, root.name+' '+root.name)


if __name__ == '__main__':
    unittest.main()
