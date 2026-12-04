#!/usr/bin/env python3
"""Windows client of the existing launcher; accepts reviewed packages via WinBridge HGFS.

No shell commands arrive through this channel. Requests inspect existing package
operations or copy a SHA-pinned service package and ask the native launcher to run it.
A saved intent is never issued again after interruption.
"""
import argparse
import csv
import hashlib
import json
import os
from pathlib import Path, PurePosixPath, PureWindowsPath
import re
import subprocess
import time
import uuid

LAUNCHER_SHA = '4cd3bec5e77be0cfb27efd4772fd4485e7e7e32f5cf20f50fdffb31116541e12'
SLOTS = ('203', '204', '205')


def launcher_endpoint(slot):
    whoami = Path(os.environ['SystemRoot'])/'System32/whoami.exe'
    result = subprocess.run([str(whoami), '/user', '/fo', 'csv', '/nh'],
                            capture_output=True, check=True, timeout=5,
                            creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
    rows = list(csv.reader(result.stdout.decode('utf-8', errors='replace').splitlines()))
    if len(rows) != 1 or len(rows[0]) != 2 or not re.fullmatch(r'S-1-[0-9]+(?:-[0-9]+)+', rows[0][1]):
        raise ValueError('Cannot identify current Windows user SID')
    return r'\\.\pipe\WinBridge-'+rows[0][1]+'-test-launcher-'+slot


def verify_launcher_path(actual, expected):
    normalize = lambda p: PureWindowsPath(str(p)).as_posix().casefold().removeprefix('//?/')
    if normalize(actual) != normalize(expected):
        raise ValueError('Pipe server is not the expected launcher executable')


def discover_launcher(endpoint, expected):
    """Read kernel pipe ownership, then verify the server image. Never sends Run."""
    import ctypes
    from ctypes import wintypes as w
    kernel = ctypes.WinDLL('kernel32', use_last_error=True)
    kernel.CreateFileW.argtypes = [w.LPCWSTR,w.DWORD,w.DWORD,w.LPVOID,w.DWORD,w.DWORD,w.HANDLE]
    kernel.CreateFileW.restype = w.HANDLE
    kernel.CloseHandle.argtypes = [w.HANDLE]
    kernel.GetNamedPipeServerProcessId.argtypes = [w.HANDLE,ctypes.POINTER(w.ULONG)]
    kernel.WaitNamedPipeW.argtypes = [w.LPCWSTR,w.DWORD]
    kernel.OpenProcess.argtypes = [w.DWORD,w.BOOL,w.DWORD]
    kernel.OpenProcess.restype = w.HANDLE
    kernel.QueryFullProcessImageNameW.argtypes = [w.HANDLE,w.DWORD,w.LPWSTR,ctypes.POINTER(w.DWORD)]
    until = time.monotonic()+10
    while True:
        # Identification-only impersonation level, matching the native client.
        pipe = kernel.CreateFileW(endpoint, 0xc0000000, 0, None, 3, 0x40110000, None)
        if pipe != ctypes.c_void_p(-1).value:
            break
        error = ctypes.get_last_error()
        if error not in (2,231) or time.monotonic() >= until:
            raise ctypes.WinError(error)
        if error == 231:
            if not kernel.WaitNamedPipeW(endpoint, 1000):
                time.sleep(0.1)
        else:
            time.sleep(0.1)
    try:
        pid = w.ULONG()
        if not kernel.GetNamedPipeServerProcessId(pipe, ctypes.byref(pid)):
            raise ctypes.WinError(ctypes.get_last_error())
        process = kernel.OpenProcess(0x1000, False, pid.value)
        if not process:
            raise ctypes.WinError(ctypes.get_last_error())
        try:
            image = ctypes.create_unicode_buffer(32768); size = w.DWORD(len(image))
            if not kernel.QueryFullProcessImageNameW(process, 0, image, ctypes.byref(size)):
                raise ctypes.WinError(ctypes.get_last_error())
            verify_launcher_path(image.value, expected)
            return pid.value
        finally:
            kernel.CloseHandle(process)
    finally:
        kernel.CloseHandle(pipe)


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


def copy_package(shared, staging, request, slot):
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
    if manifest['schemaVersion'] != 1 or manifest['slot'] != slot or not 1 <= len(manifest['files']) <= 64:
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
    def __init__(self, shared, installation, launcher, pid=None, *, slot='204'):
        if slot not in SLOTS:
            raise ValueError('Unsupported launcher slot')
        self.shared, self.installation = shared, installation
        self.launcher, self.pid = launcher, pid
        self.slot = slot
        self.auto_pid = pid is None
        self.endpoint = None
        self.ready = None
        self.ready_pending = False
        self.channel = safe(shared/f'launcher-control-{slot}')
        self.local = safe(installation/'.winbridge/updater'/f'launcher-control-{slot}')
        self.channel.mkdir(exist_ok=True)
        self.local.mkdir(parents=True, exist_ok=True)
        for name in ('requests','responses'):
            safe(self.channel/name).mkdir(exist_ok=True)
        self.session = str(uuid.uuid4())

    def refresh_launcher(self):
        if self.auto_pid:
            if self.endpoint is None:
                self.endpoint = launcher_endpoint(self.slot)
            pid = discover_launcher(self.endpoint, self.launcher)
            if pid != self.pid:
                self.pid = pid
                if self.ready is not None:
                    self.ready['launcherPid'] = pid
                    self.ready_pending = True
            if self.ready_pending:
                try:
                    publish(self.channel/'ready.json', self.ready)
                    self.ready_pending = False
                except OSError as error:
                    print('Ready publication delayed: '+str(error), flush=True)

    def call(self, command, *args):
        if sha(self.launcher) != LAUNCHER_SHA:
            raise ValueError('Launcher executable changed')
        self.refresh_launcher()
        result = subprocess.run([str(self.launcher), '--slot', self.slot, command, str(self.pid), *map(str,args)],
                                capture_output=True, timeout=100,
                                creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
        if result.returncode:
            raise RuntimeError(result.stderr.decode('utf-8', errors='replace')[-8192:])
        reply = json.loads(result.stdout.decode('utf-8-sig'))
        if reply.get('servicePackageVersion') != 1 or reply.get('error'):
            raise RuntimeError('Launcher refused request: '+str(reply.get('error')))
        return reply

    def inspect(self, operation):
        reply = self.call('package-status', operation)
        op = reply.get('operation') or {}
        if op.get('operationId') != operation:
            raise ValueError('Launcher returned another operation')
        directory = safe(self.installation/'.winbridge/updater'/f'test-launcher-{self.slot}'/'operations'/operation)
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
            manifest = copy_package(self.shared, self.installation/'.winbridge/updater/staging', request, self.slot)
            # Save BEFORE calling. An unknown return or a client restart never reissues Run.
            with intent.open('x', encoding='utf-8') as f:
                json.dump(dict(request=request, manifest=str(manifest)), f)
                f.flush(); os.fsync(f.fileno())
            response['acceptance'] = self.call('run-package', operation, manifest, request['manifestSha256'])
        elif request['kind'] not in ('inspect-package','run-package'):
            raise ValueError('Unknown request kind')
        elif request['kind'] == 'run-package':
            saved = json.loads(intent.read_text(encoding='utf-8'))
            if saved['request'] != request:
                raise ValueError('Existing intent changed; no replay')
        response.update(self.inspect(operation))
        return response

    def process_response(self, path):
        try:
            result = self.process(path)
            return result, result['reply']['operation']['phase'] == 'exited'
        except Exception as error:
            transient = (isinstance(error, subprocess.TimeoutExpired)
                         or isinstance(error, OSError) and getattr(error, 'winerror', None) in (2,109,121,231)
                         or isinstance(error, RuntimeError) and 'timeout' in str(error).casefold())
            request = json.loads(path.read_text(encoding='utf-8-sig'))
            pending = transient and (request.get('kind') == 'inspect-package'
                                     or (self.local/(path.stem+'.intent.json')).exists())
            result = dict(requestId=path.stem, sessionId=self.session,
                          operationId=request.get('operationId'), automaticReplay=False)
            result['observationError' if pending else 'error'] = str(error)
            if pending:
                result['phase'] = 'observation_pending'
            return result, not pending

    def serve(self):
        # One client per slot. The native launcher remains the execution authority.
        if sha(self.launcher) != LAUNCHER_SHA:
            raise ValueError('Launcher executable differs; client not started')
        with (self.local/'client.lock').open('a+b') as lock:
            import msvcrt
            lock.seek(0);lock.write(b'0');lock.flush();lock.seek(0)
            msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
            self.refresh_launcher()
            self.ready = dict(schemaVersion=1, sessionId=self.session, slot=self.slot,
                    processId=os.getpid(), launcherPid=self.pid, clientSha256=sha(Path(__file__)),
                    clientPath=str(Path(__file__).resolve()), startedAt=time.time())
            publish(self.channel/'ready.json', self.ready)
            print(f'WinBridge launcher control ready; slot {self.slot}; {self.channel}', flush=True)
            completed = set()
            delays = {}; retry_at = {}
            while True:
                for path in sorted((self.channel/'requests').glob('*.json')):
                    try:
                        if str(uuid.UUID(path.stem)) != path.stem:
                            continue
                    except ValueError:
                        continue
                    if path.stem in completed or time.monotonic() < retry_at.get(path.stem, 0):
                        continue
                    try:
                        request = json.loads(path.read_text(encoding='utf-8-sig'))
                        if request.get('sessionId') != self.session:
                            completed.add(path.stem)
                            continue
                        result, terminal = self.process_response(safe(path))
                    except Exception as error:
                        # Errors preserve intent. A retry of this file can only inspect.
                        result = dict(requestId=path.stem, sessionId=self.session, error=str(error), automaticReplay=False)
                        terminal = True
                    if result.get('phase') == 'observation_pending':
                        delay = delays.get(path.stem, 1)
                        retry_at[path.stem] = time.monotonic()+delay
                        delays[path.stem] = min(delay*2, 10)
                    else:
                        delays.pop(path.stem, None); retry_at.pop(path.stem, None)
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
    parser.add_argument('--slot', choices=SLOTS, default='204', help='Native launcher slot and matching private inbox')
    parser.add_argument('--launcher-pid', type=int, help='Pin a specific launcher PID; default: discover the selected slot')
    args = parser.parse_args()
    if os.name != 'nt':
        raise SystemExit('Run this client on Windows')
    root = Path('K:/_proj-26/winbridge')
    Client(Path('K:/VMs/shared/WinBridge'), root,
           root/'.winbridge/updater/test-launcher-204-service-main15/winbridge-test-launcher.exe',
           args.launcher_pid, slot=args.slot).serve()


if __name__ == '__main__':
    main()
