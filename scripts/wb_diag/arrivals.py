"""Optional named results, bound to an immutable base projection in the same transaction."""
import re

from .common import digest, encode, parse, require


SCHEMA = """
CREATE TABLE IF NOT EXISTS test_arrivals (
    run TEXT PRIMARY KEY, checksum TEXT NOT NULL, data BLOB NOT NULL
) WITHOUT ROWID
"""


def pack(view):
    # Keep the base event order and bytes identical to the original index.
    names = set()
    results = []
    base = []
    for event in view.events:
        if 'test' in event:
            key = event['command'], event['test']
            require(key not in names, 'duplicate-test-result')
            names.add(key)
            results.append([event[k] for k in ('command', 'result', 'test', 'status', 'atMs')])
            if event['status'] != 'failed':
                continue
        base.append(event)
    view.events = base
    return encode(dict(phases=sorted(view.arrival_phases), results=results)).encode()


def checksum(base_checksum, data):
    return digest(b'test-arrivals-v1\0' + base_checksum.encode() + data)


def store(conn, run, base_checksum, data):
    expected = checksum(base_checksum, data)
    prior = conn.execute('SELECT checksum,data FROM test_arrivals WHERE run=?', (run,)).fetchone()
    if prior:
        require(prior == (expected, data), 'index-conflict')
        return False
    conn.execute('INSERT INTO test_arrivals VALUES (?,?,?)', (run, expected, data))
    return True


def available(conn):
    row = conn.execute("SELECT 1 FROM sqlite_master WHERE type='table' AND name='test_arrivals'").fetchone()
    return row is not None


def attach(conn, view, base_checksum):
    if not available(conn):
        return
    row = conn.execute('SELECT checksum,data FROM test_arrivals WHERE run=?',
                       (view.scope['runDirectory'],)).fetchone()
    if not row:
        return
    expected, data = row
    require(checksum(base_checksum, data) == expected, 'index-corrupt')
    extra = parse(data)
    phases = set(extra['phases'])
    commands = {e['command']: e['phase'] for e in view.events if e['actor'] == 'runner' and 'command' in e}
    require(phases.issubset(commands.values()) and len(extra['results']) <= 10000, 'index-corrupt')
    # Only test-specific readers use this projection. Keep incomplete-arrivals markers.
    view.events = [e for e in view.events if 'test' not in e]
    for command, position, name, status, at in extra['results']:
        require(type(command) is int and commands.get(command) in phases and
                type(position) is int and 0 <= position < 10000 and status in ('ok', 'failed', 'ignored')
                and re.fullmatch('[a-zA-Z0-9_:]{1,320}', name)
                and (at is None or type(at) is int), 'index-corrupt')
        view.events.append(dict(actor='libtest', phase=commands[command], command=command,
                                level='error' if status == 'failed' else 'info',
                                test=name, result=position, status=status, atMs=at))
    view.arrival_phases = phases
    view.scope.update(testDetailsSha256=expected, commandsWithArrivals=len(phases),
                      incompleteArrivals=sum(e.get('status') == 'incomplete-arrivals' for e in view.events))
