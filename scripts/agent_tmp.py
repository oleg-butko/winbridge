"""Opt-in scratch directories for cooperating agents on local Debian storage."""
import argparse
from collections import Counter
from contextlib import contextmanager
import fcntl
import hashlib
from itertools import islice
import json
import os
from pathlib import Path
import re
import secrets
import stat
import sys
import time

ROOT = Path(__file__).resolve().parents[1]
PREFIX = ('.winbridge', 'tmp-with-autoclean')
DAY = 86400 * 10**9
WEEK = 7 * DAY
# New policies must never silently shorten an existing release.
PROFILES = {'scratch': 7, 'inventory': 7, 'diagnostic': 14}
RECORD = '.job.json'
JOB = r'[0-9a-f]{24}'
PROTECTED = {'.git', '.keep', '.env', '.winbridge', 'config.json', 'state.json'}


class Refused(ValueError):
    """A known reason to leave a job alone."""


def require(ok, reason='invalid'):
    if not ok:
        raise Refused(reason)


def mount(fd):
    with open(f'/proc/self/fdinfo/{fd}') as info:
        for line in info:
            if line.startswith('mnt_id:'):
                return int(line.split()[1])
    raise Refused('mount-unknown')


@contextmanager
def directory(parent, name, private=False):
    fd = os.open(name, os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=parent)
    try:
        st = os.fstat(fd)
        require(st.st_uid == os.getuid(), 'foreign-owner')
        require(not private or not st.st_mode & 0o077, 'permissions')
        require(parent is None or mount(parent) == mount(fd), 'mount')
        yield fd
    finally:
        os.close(fd)


def inventory(job):
    """Hash names and metadata only. Keep a bounded-to-one-job removal plan."""
    digest = hashlib.sha256()
    plan = {}
    size = 0

    def visit(parent, name, path):
        nonlocal size
        key = name.lower()
        require(key not in PROTECTED and not key.startswith('.env.') and not key.endswith('.local.json')
                and not re.search(r'\.(sqlite3?|db)(-|$)', key), 'protected')
        st = os.stat(name, dir_fd=parent, follow_symlinks=False)
        require(st.st_uid == os.getuid(), 'foreign-owner')
        meta = (st.st_dev, st.st_ino, st.st_mode, st.st_size, st.st_mtime_ns, st.st_ctime_ns)
        digest.update(repr((path, meta)).encode('utf-8', 'surrogateescape'))
        if stat.S_ISDIR(st.st_mode):
            with directory(parent, name) as fd:
                require(os.path.samestat(st, os.fstat(fd)), 'changed')
                children = sorted(os.listdir(fd))
                plan[path] = st, children
                for child in children:
                    visit(fd, child, path + (child,))
        else:
            require(stat.S_ISREG(st.st_mode) and st.st_nlink == 1, 'link-or-special')
            fd = os.open(name, os.O_PATH | os.O_NOFOLLOW, dir_fd=parent)
            try:
                require(mount(parent) == mount(fd), 'mount')
                require(os.path.samestat(st, os.fstat(fd)), 'changed')
            finally:
                os.close(fd)
            size += st.st_blocks * 512
            plan[path] = st, None

    visit(job, 'work', ())
    require(plan[()][1] is not None, 'invalid-work')
    return digest.hexdigest(), size, plan


def remove(parent, name, plan, path=()):
    # Never recurse into anything that wasn't in the verified inventory.
    st, children = plan[path]
    current = os.stat(name, dir_fd=parent, follow_symlinks=False)
    require(os.path.samestat(st, current) and st.st_ctime_ns == current.st_ctime_ns, 'changed')
    if children is None:
        os.unlink(name, dir_fd=parent)
        return
    with directory(parent, name) as fd:
        require(os.path.samestat(st, os.fstat(fd)), 'changed')
        for child in children:
            remove(fd, child, plan, path + (child,))
    os.rmdir(name, dir_fd=parent)


def identity(agent, name, job):
    st = os.fstat(job)
    return ['scratch-v1', agent, name, st.st_dev, st.st_ino]


def purpose(value):
    require(isinstance(value, str) and value.strip() and value.isprintable()
            and len(value) <= 120, 'invalid-purpose')
    return value.strip()


def save(job, owner, profile, label, snapshot=None):
    tmp = '.new-' + secrets.token_hex(12)
    fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600, dir_fd=job)
    with os.fdopen(fd, 'w') as out:
        json.dump(dict(schema=2, owner=owner, profile=profile, purpose=purpose(label),
                       days=PROFILES[profile], updated=time.time_ns(), snapshot=snapshot), out)
        out.flush()
        os.fsync(out.fileno())
    os.replace(tmp, RECORD, src_dir_fd=job, dst_dir_fd=job)


def read(job, owner):
    with os.scandir(job) as entries:
        require({item.name for item in islice(entries, 3)} == {'work', RECORD}, 'unexpected-entry')
    fd = os.open(RECORD, os.O_RDONLY | os.O_NONBLOCK | os.O_NOFOLLOW, dir_fd=job)
    with os.fdopen(fd, 'rb') as src:
        st = os.fstat(fd)
        require(stat.S_ISREG(st.st_mode) and st.st_uid == os.getuid()
                and st.st_nlink == 1 and mount(fd) == mount(job))
        data = json.loads(src.read(4097))
        require(st.st_size <= 4096)
        if isinstance(data, list):
            # A v1 release always uses its original seven-day policy.
            require(len(data) == 3 and data[0] == owner)
            _, updated, snapshot = data
            require((updated is None) == (snapshot is None))
            if updated is None:
                updated = st.st_ctime_ns
            profile, label = 'scratch', 'legacy'
        else:
            require(isinstance(data, dict) and data.get('schema') == 2 and data.get('owner') == owner)
            profile = data.get('profile')
            require(isinstance(profile, str) and profile in PROFILES
                    and data.get('days') == PROFILES[profile])
            label = purpose(data.get('purpose'))
            require('snapshot' in data)
            updated, snapshot = data.get('updated'), data['snapshot']
        require(type(updated) is int and updated > 0)
        require(snapshot is None or (type(snapshot) is str and re.fullmatch('[0-9a-f]{64}', snapshot)))
        return max(updated, st.st_ctime_ns), snapshot, profile, label


def job_state(job, agent, name):
    updated, snapshot, profile, label = read(job, identity(agent, name, job))
    days = PROFILES[profile] if snapshot else 7
    due = updated + days * DAY
    if snapshot is None:
        status = 'review-held' if time.time_ns() >= due else 'held'
    else:
        status = 'verify' if time.time_ns() >= due else 'waiting'
    return status, snapshot, dict(id=name, profile=profile, purpose=label, dueNs=due, status=status)


def inspect_job(base, agent, name, apply):
    if not re.fullmatch(JOB, name):
        return 'unknown', 0
    with directory(base, name, private=True) as job:
        status, snapshot, _ = job_state(job, agent, name)
        if status != 'verify':
            return status, 0
        actual, size, plan = inventory(job)
        require(actual == snapshot, 'changed')
        if not apply:
            return 'eligible', size
        require(os.path.samestat(os.fstat(job), os.stat(name, dir_fd=base, follow_symlinks=False)))
        remove(job, 'work', plan)
        os.unlink(RECORD, dir_fd=job)
        os.rmdir(name, dir_fd=base)
        return 'deleted', size


def sweep(base, agent, apply):
    counts = Counter()
    samples = []
    total = 0
    for name in sorted(os.listdir(base)) if base is not None else ():
        try:
            status, size = inspect_job(base, agent, name, apply)
            total += size
        except Refused as exc:
            status = str(exc)
        except (OSError, RecursionError, ValueError):
            status = 'error'
        counts[status] += 1
        if status not in ('waiting', 'deleted', 'held') and len(samples) < 12 and re.fullmatch(JOB, name):
            samples.append([name, status])
    return dict(agent=agent, apply=apply, counts=dict(counts), fileBytes=total, sample=samples)


def run(args, fd, parts):
    if parts:
        first, *rest = parts
        if args.action == 'new':
            try:
                os.mkdir(first, 0o700, dir_fd=fd)
            except FileExistsError:
                pass
        elif args.action == 'sweep' and first not in os.listdir(fd):
            return sweep(None, args.agent, args.apply)
        with directory(fd, first, private=first != '.winbridge') as child:
            return run(args, child, rest)

    fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
    if args.action == 'sweep':
        return sweep(fd, args.agent, args.apply)
    if args.action == 'new':
        if args.sweep:
            print(json.dumps(sweep(fd, args.agent, True)), file=sys.stderr)
        name = secrets.token_hex(12)
        os.mkdir(name, 0o700, dir_fd=fd)
        with directory(fd, name, private=True) as job:
            os.mkdir('work', 0o700, dir_fd=job)
            save(job, identity(args.agent, name, job), args.profile, args.purpose or args.profile)
        return str(ROOT.joinpath(*PREFIX, args.agent, name, 'work'))

    with directory(fd, args.id, private=True) as job:
        owner = identity(args.agent, args.id, job)
        _, previous, profile, label = read(job, owner)
        if args.action == 'release':
            require(previous is None, 'already-released')
            save(job, owner, profile, label, inventory(job)[0])
        else:
            save(job, owner, profile, label)
        return dict(agent=args.agent, id=args.id, state='held' if args.action == 'hold' else 'released')


def allocate(agent, profile, label):
    require(re.fullmatch('[1-9][0-9]{0,2}', agent) and profile in PROFILES, 'invalid-allocation')
    args = argparse.Namespace(action='new', agent=agent, profile=profile, purpose=purpose(label), sweep=False)
    with directory(None, ROOT) as root:
        return Path(run(args, root, (*PREFIX, agent)))


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--agent', required=True)
    actions = parser.add_subparsers(dest='action', required=True)
    new = actions.add_parser('new')
    new.add_argument('--profile', choices=PROFILES, default='scratch')
    new.add_argument('--purpose', type=purpose)
    new.add_argument('--sweep', action='store_true', help='apply due cleanup before allocation')
    for action in ('hold', 'release'):
        actions.add_parser(action).add_argument('id')
    actions.add_parser('sweep').add_argument('--apply', action='store_true', help='delete eligible released jobs')
    args = parser.parse_args(argv)
    if not re.fullmatch('[1-9][0-9]{0,2}', args.agent) or (hasattr(args, 'id') and not re.fullmatch(JOB, args.id)):
        parser.error('expected numeric agent and generated job id')
    with directory(None, ROOT) as root:
        result = run(args, root, (*PREFIX, args.agent))
    print(result if isinstance(result, str) else json.dumps(result))


if __name__ == '__main__':
    try:
        main()
    except (OSError, ValueError, RecursionError) as exc:
        sys.exit(f'agent_tmp: {exc}')
