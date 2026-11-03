#!/usr/bin/env python3
"""Compare Cargo invalidation in an isolated Git fixture; never edit the checkout.

Setup uses the existing target's third-party dependencies and is reported separately.
Every measurement includes Cargo JSON and stderr, including individual fresh flags.
"""
import argparse
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import time
import zipfile

ROOT = Path(__file__).resolve().parents[1]


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--baseline', required=True)
    p.add_argument('--output-directory', required=True, type=Path)
    p.add_argument('--target-directory', required=True, type=Path)
    args = p.parse_args()
    out = args.output_directory.resolve()
    out.mkdir(parents=True, exist_ok=False)
    source = out / 'source'
    source.mkdir()
    env = dict(os.environ, CARGO_INCREMENTAL='0', CARGO_TARGET_DIR=str(args.target_directory.resolve()))
    storage = shutil.disk_usage(ROOT).free
    if storage < 6 * 1024**3:
        raise ValueError('Less than 6 GiB before build')
    spec = importlib.util.spec_from_file_location('source_export', ROOT / 'scripts/export-source.py')
    export = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(export)
    candidate_commit, candidate_dirty, candidate = export.capture_sources()
    candidate_digest = hashlib.sha256()
    for name, body in candidate:
        candidate_digest.update(name.encode() + b'\0' + body)

    def git(*argv):
        return subprocess.check_output(['git', '-C', str(source), *argv])

    def commit(message):
        git('add', '-A')
        git('-c', 'user.name=Validation', '-c', 'user.email=validation@local',
            'commit', '-qm', message)

    archive = subprocess.check_output(['git', '-C', str(ROOT), 'archive', '--format=zip', args.baseline])
    with zipfile.ZipFile(io.BytesIO(archive)) as z:
        for entry in z.infolist():
            if entry.is_dir():
                continue
            if entry.filename.startswith('/') or '..' in Path(entry.filename).parts:
                raise ValueError('Unsafe Git archive path')
            path = source / entry.filename
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(z.read(entry))
    git('init', '-q')
    commit('Baseline fixture')
    results = []

    def measure(phase, case):
        name = phase + '-' + case
        start = time.monotonic()
        with (out / (name + '.jsonl')).open('w') as stdout, (out / (name + '.log')).open('w') as stderr:
            proc = subprocess.run(['cargo', 'build', '-p', 'winbridge-controller', '--locked', '--offline',
                                   '--message-format=json'], cwd=source, env=env, stdout=stdout, stderr=stderr)
        records = [json.loads(s) for s in (out / (name + '.jsonl')).read_text().splitlines() if s.startswith('{')]
        artifacts = [r for r in records if r.get('reason') == 'compiler-artifact']
        rebuilt = [dict(package=r['package_id'], target=r['target']['name'], kind=r['target']['kind'])
                   for r in artifacts if not r['fresh']]
        row = dict(phase=phase, case=case, elapsedSeconds=round(time.monotonic()-start, 3),
                   exitCode=proc.returncode, freshArtifacts=sum(r['fresh'] for r in artifacts), rebuilt=rebuilt)
        results.append(row)
        (out / 'report.json').write_text(json.dumps(dict(
            platform=os.name, baseline=args.baseline, candidateCodeCommit=candidate_commit,
            candidateDirty=candidate_dirty, candidateInputsSha256=candidate_digest.hexdigest(),
            availableBytesBefore=storage, targetDirectory=env['CARGO_TARGET_DIR'], results=results), indent=2))
        print(json.dumps(row), flush=True)
        if proc.returncode:
            raise RuntimeError('Build failed: ' + str(out / (name + '.log')))
        if phase == 'candidate' and case.startswith('docs') and rebuilt:
            raise RuntimeError('Documentation invalidated Cargo artifacts')

    for phase in ('baseline', 'candidate'):
        if phase == 'candidate':
            # All paths being removed belong to this newly created fixture.
            for name in git('ls-files', '-z').decode().split('\0'):
                if name:
                    (source / name).unlink()
            for name, body in candidate:
                path = source / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(body)
            (source / 'README.md').write_text('Documentation fixture\n')
            commit('Candidate fixture')
        measure(phase, 'setup')
        measure(phase, 'unchanged')
        with (source / 'README.md').open('a') as f:
            f.write('Documentation-only change\n')
        measure(phase, 'docs-edit')
        commit('Documentation-only commit')
        measure(phase, 'docs-commit')
        # An unrelated module still changes executable provenance. It must not
        # rebuild protocol/core/transport or the large controller runtime.
        with (source / 'modules/runner/src/lib.rs').open('a') as f:
            f.write('\npub const BUILD_IDENTITY_BENCHMARK: u8 = 1;\n')
        measure(phase, 'other-code-edit')


if __name__ == '__main__':
    main()
