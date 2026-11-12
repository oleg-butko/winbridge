#!/usr/bin/env python3
"""Exercise the actual build script through Cargo commits in an owned worktree."""
import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import time
import tomllib
import uuid

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = 'crates/build-identity/build.rs'


def run(argv, cwd, env=None):
    return subprocess.check_output(argv, cwd=cwd, env=env, stderr=subprocess.STDOUT, text=True)


def commit(root, message):
    run(['git', 'add', '--all'], root)
    run(['git', '-c', 'user.name=Validation', '-c', 'user.email=validation@local',
         'commit', '--quiet', '-m', message], root)
    return run(['git', 'rev-parse', 'HEAD'], root).strip()


def exercise(directory, script, target, expect_stale):
    directory.mkdir()
    repo = directory/'repo'
    repo.mkdir()
    package = repo/'crates/build-identity'
    (package/'src').mkdir(parents=True)
    packages = tomllib.loads((ROOT/'Cargo.lock').read_text())['package']
    version = lambda name: next(p['version'] for p in packages if p['name'] == name)
    (repo/'Cargo.toml').write_text('[workspace]\nmembers=["crates/build-identity"]\nresolver="2"\n')
    (repo/'.gitignore').write_text('/target/\n')
    (package/'Cargo.toml').write_text(
        '[package]\nname="winbridge-identity-watch-probe"\nversion="0.0.0"\nedition="2021"\n'
        '[build-dependencies]\nserde_json="='+version('serde_json')+'"\nsha2="='+version('sha2')+'"\n')
    (package/'build.rs').write_bytes(script)
    source = '''fn main() {
    println!(r#"{{"commit":"{}","dirty":"{}","buildId":"{}"}}"#,
        env!("WINBRIDGE_SOURCE_COMMIT"), env!("WINBRIDGE_SOURCE_DIRTY"), env!("WINBRIDGE_BUILD_ID"));
}
'''
    (package/'src/main.rs').write_text(source)
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_INCREMENTAL='0')
    run(['cargo', 'generate-lockfile', '--offline'], repo, env)
    run(['git', 'init', '--quiet'], repo)
    first = commit(repo, 'Initial actual probe')
    worktree = directory/'worktree'
    run(['git', 'worktree', 'add', '--quiet', '-b', 'probe', str(worktree)], repo)
    env['WINBRIDGE_BUILD_WORKSPACE'] = str(worktree)

    def build(label):
        log = run(['cargo', 'build', '--locked', '--offline'], worktree, env)
        (directory/(label+'.log')).write_text(log)
        image = target/'debug'/('winbridge-identity-watch-probe'+('.exe' if os.name == 'nt' else ''))
        return json.loads(run([str(image)], worktree, env))

    initial = build('initial')
    assert initial['commit'] == first and initial['dirty'] == 'false', initial
    source_path = worktree/'crates/build-identity/src/main.rs'
    source_path.write_text(source+'// Dirty source, then commit these SAME bytes.\n')
    dirty = build('dirty')
    assert dirty['commit'] == first and dirty['dirty'] == 'true', dirty
    second = commit(worktree, 'Commit already compiled bytes')
    after = build('committed')
    stale = after == dirty
    assert stale == expect_stale, {'expectedStale': expect_stale, 'dirty': dirty, 'after': after}
    if not stale:
        assert after['commit'] == second and after['dirty'] == 'false', after
        assert after['buildId'] != dirty['buildId']
        (worktree/'docs').mkdir()
        (worktree/'docs/check.md').write_text('Documentation must preserve code identity.\n')
        commit(worktree, 'Docs only')
        assert build('docs-only') == after
        run(['git', 'pack-refs', '--all'], worktree)
        assert build('packed-refs') == after
    return dict(staleIdentityReproduced=stale, initial=initial, dirty=dirty, afterCommit=after,
                worktree=str(worktree), sameSourceBytesAtCommit=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--baseline-revision', help='Also reproduce the defect from this local Git commit')
    parser.add_argument('--output-directory', type=Path)
    args = parser.parse_args()
    before = shutil.disk_usage(ROOT).free
    if before < 6*1024**3:
        raise ValueError('Less than 6 GiB free; no Cargo builds started')
    output = (args.output_directory or ROOT/'.winbridge'/('identity-cargo-'+time.strftime('%Y%m%dT%H%M%SZ', time.gmtime())+'-'+uuid.uuid4().hex[:8])).resolve()
    output.mkdir(parents=True, exist_ok=False)
    target = Path(os.environ.get('CARGO_TARGET_DIR', str(ROOT/'target'))).resolve()
    result = dict(availableBytesBefore=before, passed=False, targetDirectory=str(target))
    try:
        if args.baseline_revision:
            if not re.fullmatch('[0-9a-f]{7,40}', args.baseline_revision):
                raise ValueError('Baseline must be a local hexadecimal Git commit')
            baseline = subprocess.check_output(['git', 'show', args.baseline_revision+':'+SCRIPT], cwd=ROOT)
            result['baseline'] = exercise(output/'baseline', baseline, target, True)
        result['fixed'] = exercise(output/'fixed', (ROOT/SCRIPT).read_bytes(), target, False)
        result['passed'] = True
    finally:
        result['availableBytesAfter'] = shutil.disk_usage(ROOT).free
        (output/'report.json').write_text(json.dumps(result, indent=2)+'\n')
    print(json.dumps(dict(report=str(output/'report.json'), **result)))


if __name__ == '__main__':
    main()
