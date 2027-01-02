"""Renew one disposable review in the local agent scratch namespace."""
from contextlib import ExitStack, contextmanager
import fcntl
import os
import re
import secrets
import stat

import agent_tmp as tmp

from . import plan_review
from .common import DiagnosticError, encode, parse, require

LABEL = 'plan-review-v1'
FILE = 'review.json'


@contextmanager
def locked(agent, name, *, creating=False):
    # Share the agent_tmp sweep lock only during reading or publication.
    with ExitStack() as stack:
        fd = stack.enter_context(tmp.directory(None, tmp.ROOT))
        for part in (*tmp.PREFIX, agent):
            fd = stack.enter_context(tmp.directory(fd, part, private=part != '.winbridge'))
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        job = stack.enter_context(tmp.directory(fd, name, private=True))
        owner = tmp.identity(agent, name, job)
        updated, snapshot, profile, purpose = tmp.read(job, owner)
        require(profile == 'scratch' and purpose == LABEL, 'wrong-review-session')
        work = stack.enter_context(tmp.directory(job, 'work', private=True))
        if creating:
            require(snapshot is None and not os.listdir(work), 'review-session-changed')
        else:
            require(snapshot is not None, 'review-session-held')
            require(os.listdir(work) == [FILE] and tmp.inventory(job)[0] == snapshot,
                    'review-session-changed')
        yield job, work, owner, (updated, snapshot)


def read(work):
    fd = os.open(FILE, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=work)
    with os.fdopen(fd, 'rb') as stream:
        info = os.fstat(fd)
        require(stat.S_ISREG(info.st_mode) and info.st_uid == os.getuid() and info.st_nlink == 1
                and not info.st_mode & 0o077 and info.st_size <= 32768, 'invalid-review-file')
        data = parse(stream.read(32769))
        plan_review.validate_review(data)
        return data


def publish(job, work, owner, raw):
    temp = '.pending-' + secrets.token_hex(12)
    fd = os.open(temp, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600, dir_fd=work)
    try:
        with os.fdopen(fd, 'wb') as out:
            out.write(raw)
            out.flush()
            os.fsync(out.fileno())
        os.replace(temp, FILE, src_dir_fd=work, dst_dir_fd=work)
    except OSError:
        os.unlink(temp, dir_fd=work)
        raise
    os.fsync(work)
    require(os.listdir(work) == [FILE], 'review-session-changed')
    tmp.save(job, owner, 'scratch', LABEL, tmp.inventory(job)[0])
    os.fsync(job)


@contextmanager
def session_io():
    try:
        yield
    except BlockingIOError:
        raise DiagnosticError('review-session-busy') from None
    except (tmp.Refused, OSError):
        raise DiagnosticError('review-session-unavailable') from None


def update(token, collect, full=False):
    match = re.fullmatch(r'([1-9][0-9]{0,2}):(new|follow|' + tmp.JOB + r'(?::[0-9a-f]{64})?)', token)
    require(match, 'invalid-review-session')
    agent, cursor = match.groups()
    name, _, expected = cursor.partition(':')
    creating = name in ('new', 'follow')
    follow = name == 'follow' or bool(expected)
    missed = False
    if not creating:
        with session_io():
            with locked(agent, name) as (_, work, _, prior):
                previous = read(work)
        missed = follow and plan_review.fingerprint(previous) != expected
    current = collect()
    plan_review.validate_review(current)
    raw = encode(current).encode()
    require(len(raw) <= 32768, 'review-too-large')
    result = current
    if not (creating or full or missed):
        # In follow mode the request and response tokens already carry both hashes.
        result = plan_review.delta(previous, current, include_hashes=not follow)
    elif missed:
        result = dict(current, resynced=True)
    suffix = ':' + plan_review.fingerprint(current) if follow else ''
    with session_io():
        if creating:
            name = tmp.allocate(agent, 'scratch', LABEL).parent.name
        with locked(agent, name, creating=creating) as (job, work, owner, stamp):
            if not creating:
                require(stamp == prior, 'review-session-changed')
            publish(job, work, owner, raw)
    return dict(result, session=f'{agent}:{name}{suffix}')
