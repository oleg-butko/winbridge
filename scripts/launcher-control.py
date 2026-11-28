#!/usr/bin/env python3
"""Windows client of the existing launcher; accepts reviewed packages via WinBridge HGFS.

No shell commands arrive through this channel. Requests inspect existing package
operations or copy a SHA-pinned service package and ask the native launcher to run it.
A saved intent is never issued again after interruption.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import subprocess
import time
import uuid

LAUNCHER_SHA = '4cd3bec5e77be0cfb27efd4772fd4485e7e7e32f5cf20f50fdffb31116541e12'


def safe(path):
    for p in (path, *path.parents):
        if p.is_symlink() or (p.exists() and getattr(p.stat(follow_symlinks=False), 'st_file_attributes', 0) & 0x400):
            raise ValueError('Linked path refused: '+str(p))
    return path


def relative(value):
    if not isinstance(value, str) or not value or any(
        not part or part in ('.','..') or part.endswith((' ','.')) or
        re.search(r'[\\:\x00-\x1f<>"|?*]', part) or
        re.fullmatch(r'(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])(?:\..*)?', part, re.I)
        for part in value.split('/')):
        raise ValueError('Unsafe relative path')
    if PurePosixPath(value).is_absolute():
        raise ValueError('Absolute path refused')
    return value


def sha(path):
    with safe(path).open('rb') as f:
        return hashlib.file_digest(f, 'sha256').hexdigest()


def publish(path, value):
    safe(path)
    tmp = path.with_name(path.name+'.'+uuid.uuid4().hex+'.tmp')
    with tmp.open('x', encoding='utf-8') as f:
        json.dump(value, f, ensure_ascii=False, indent=2)
        f.flush()
        os.fsync(f.fileno())
    try:
        # A reader on HGFS can briefly deny Windows rename/delete sharing.
        for attempt in range(20):
            try:
                os.replace(tmp, path)
                break
            except PermissionError:
                if attempt == 19:
                    raise
                time.sleep(0.1)
    finally:
        tmp.unlink(missing_ok=True)


def copy_package(shared, staging, request):
    source = safe(shared/relative(request['sourceDirectory']))
    name = request['stageName']
    if not re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_-]{0,127}', name):
        raise ValueError('Unsafe staging name')
    digest = request['manifestSha256']
    if not re.fullmatch('[a-f0-9]{64}', digest):
        raise ValueError('Invalid manifest SHA')
    manifest_path = safe(source/'package.json')
    raw = manifest_path.read_bytes()
    if hashlib.sha256(raw).hexdigest() != digest:
        raise ValueError('Manifest changed')
    manifest = json.loads(raw)
    if manifest['schemaVersion'] != 1 or manifest['slot'] != '204' or not 1 <= len(manifest['files']) <= 64:
        raise ValueError('Unsupported package contract')
    names = [relative(item['path']) for item in manifest['files']]
    if (len(names) != len({n.casefold() for n in names}) or
            'package.json' in {n.casefold() for n in names} or
            relative(manifest['script']) not in names):
        raise ValueError('Duplicate/invalid package entries')
    safe(staging).mkdir(parents=True, exist_ok=True)
    target = safe(staging/name)
    target.mkdir(exist_ok=False)
    for item in manifest['files']:
        src = safe(source/item['path'])
        data = src.read_bytes()
        if hashlib.sha256(data).hexdigest() != item['sha256']:
            raise ValueError('Package file changed: '+item['path'])
        dest = safe(target/item['path'])
        dest.parent.mkdir(parents=True, exist_ok=True)
        with dest.open('xb') as f:
            f.write(data)
        if sha(dest) != item['sha256']:
            raise ValueError('Staged file differs')
    with (target/'package.json').open('xb') as f:
        f.write(raw)
    return target/'package.json'


class Client:
    def __init__(self, shared, installation, launcher, pid):
        self.shared, self.installation = shared, installation
        self.launcher, self.pid = launcher, pid
        self.channel = safe(shared/'launcher-control-204')
        self.local = safe(installation/'.winbridge/updater/launcher-control-204')
        self.channel.mkdir(exist_ok=True)
        self.local.mkdir(parents=True, exist_ok=True)
        for name in ('requests','responses'):
            safe(self.channel/name).mkdir(exist_ok=True)
        self.session = str(uuid.uuid4())

    def call(self, *args):
        if sha(self.launcher) != LAUNCHER_SHA:
            raise ValueError('Launcher executable changed')
        result = subprocess.run([str(self.launcher), '--slot', '204', *map(str,args)],
                                capture_output=True, timeout=30)
        if result.returncode:
            raise RuntimeError(result.stderr.decode('utf-8', errors='replace')[-8192:])
        reply = json.loads(result.stdout.decode('utf-8-sig'))
        if reply.get('servicePackageVersion') != 1 or reply.get('error'):
            raise RuntimeError('Launcher refused request: '+str(reply.get('error')))
        return reply

    def inspect(self, operation):
        reply = self.call('package-status', self.pid, operation)
        op = reply.get('operation') or {}
        if op.get('operationId') != operation:
            raise ValueError('Launcher returned another operation')
        directory = safe(self.installation/'.winbridge/updater/test-launcher-204/operations'/operation)
        tails = {}
        for name in ('stdout.log','stderr.log'):
            path = safe(directory/name)
            if path.exists():
                with path.open('rb') as f:
                    f.seek(max(0,path.stat().st_size-65536))
                    tails[name] = f.read().decode('utf-8-sig', errors='replace')
        return dict(reply=reply, output=tails)

    def process(self, path):
        request = json.loads(path.read_text(encoding='utf-8-sig'))
        request_id = str(uuid.UUID(request['requestId']))
        if request_id != path.stem or request['sessionId'] != self.session or request['schemaVersion'] != 1:
            raise ValueError('Request/session differs')
        operation = str(uuid.UUID(request['operationId']))
        intent = safe(self.local/(request_id+'.intent.json'))
        response = dict(requestId=request_id, sessionId=self.session, operationId=operation)
        if request['kind'] == 'run-package' and not intent.exists():
            manifest = copy_package(self.shared, self.installation/'.winbridge/updater/staging', request)
            # Save BEFORE calling. An unknown return or a client restart never reissues Run.
            with intent.open('x', encoding='utf-8') as f:
                json.dump(dict(request=request, manifest=str(manifest)), f)
                f.flush(); os.fsync(f.fileno())
            response['acceptance'] = self.call('run-package', self.pid, operation, manifest, request['manifestSha256'])
        elif request['kind'] not in ('inspect-package','run-package'):
            raise ValueError('Unknown request kind')
        elif request['kind'] == 'run-package':
            saved = json.loads(intent.read_text(encoding='utf-8'))
            if saved['request'] != request:
                raise ValueError('Existing intent changed; no replay')
        response.update(self.inspect(operation))
        return response

    def serve(self):
        # One client per slot. The native launcher remains the execution authority.
        if sha(self.launcher) != LAUNCHER_SHA:
            raise ValueError('Launcher executable differs; client not started')
        with (self.local/'client.lock').open('a+b') as lock:
            import msvcrt
            lock.seek(0);lock.write(b'0');lock.flush();lock.seek(0)
            msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
            publish(self.channel/'ready.json', dict(schemaVersion=1, sessionId=self.session,
                    processId=os.getpid(), launcherPid=self.pid, clientSha256=sha(Path(__file__)), startedAt=time.time()))
            print('WinBridge launcher control ready; slot 204; '+str(self.channel), flush=True)
            completed = set()
            while True:
                for path in sorted((self.channel/'requests').glob('*.json')):
                    try:
                        if str(uuid.UUID(path.stem)) != path.stem:
                            continue
                    except ValueError:
                        continue
                    if path.stem in completed:
                        continue
                    try:
                        request = json.loads(path.read_text(encoding='utf-8-sig'))
                        if request.get('sessionId') != self.session:
                            continue
                        result = self.process(safe(path))
                        phase = result['reply']['operation']['phase']
                        terminal = phase == 'exited'
                    except Exception as error:
                        # Errors preserve intent. A retry of this file can only inspect.
                        result = dict(requestId=path.stem, sessionId=self.session, error=str(error), automaticReplay=False)
                        terminal = True
                    try:
                        publish(self.channel/'responses'/(path.stem+'.json'), result)
                    except OSError as error:
                        # Keep serving after a shared-folder outage. Saved intents
                        # ensure that subsequent iterations only observe an issued Run.
                        print('Response publication delayed: '+str(error), flush=True)
                        continue
                    if terminal:
                        completed.add(path.stem)
                time.sleep(1)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--launcher-pid', type=int, default=11748)
    args = parser.parse_args()
    if os.name != 'nt':
        raise SystemExit('Run this client on Windows')
    root = Path('K:/_proj-26/winbridge')
    Client(Path('K:/VMs/shared/WinBridge'), root,
           root/'.winbridge/updater/test-launcher-204-service-main15/winbridge-test-launcher.exe',
           args.launcher_pid).serve()


if __name__ == '__main__':
    main()
