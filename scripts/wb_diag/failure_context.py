"""Bounded context around one indexed signal. No inferred causes or event reordering."""
from collections import Counter

from .common import require


def overlap(anchor, commands):
    if anchor['atMs'] is None:
        return dict(status='missing-anchor-time')
    end = anchor['atMs']
    start = end - anchor['elapsedMs']
    peers, unknown = [], 0
    for peer in commands:
        if peer is anchor:
            continue
        stop = peer['atMs']
        if stop is None:
            unknown += 1
            continue
        ms = min(end, stop) - max(start, stop - peer['elapsedMs'])
        if ms > 0:
            peers.append(dict(phase=peer['phase'], command=peer['command'], overlapMs=ms, exitCode=peer['exitCode']))
    return dict(startMs=start, endMs=end, overlaps=peers[:3], omitted=max(0, len(peers)-3), untimed=unknown)


def tests(view, signal, rows):
    if any(row.get('status') == 'incomplete-arrivals' for row in rows):
        return dict(coverage='incomplete-arrivals')
    tests = [row for row in rows if 'test' in row]
    if view.arrival_phases is None or signal['phase'] not in view.arrival_phases:
        return dict(coverage='failures-only', recordedFailures=len(tests))
    result = dict(coverage='indexed-arrivals', counts=dict(Counter(row['status'] for row in tests)))
    if 'test' in signal:
        # Position in libtest output is not an execution order for parallel tests.
        pos = signal['result']
        require(all(row['result'] == i for i, row in enumerate(tests)) and 0 <= pos < len(tests)
                and tests[pos] == signal, 'index-corrupt')
        result['adjacentResults'] = [
            {k: tests[i][k] for k in ('result', 'test', 'status', 'atMs')}
            for i in (pos-1, pos+1) if 0 <= i < len(tests)]
    return result


def describe(view, selected):
    signal = selected['signal']
    commands = [e for e in view.events if e['actor'] == 'runner' and 'command' in e]
    result = dict(commands=len(commands), failedCommands=sum(e['exitCode'] != 0 for e in commands))
    if 'command' not in signal:
        return dict(result, binding='report-only')
    rows = [e for e in view.events if e.get('command') == signal['command']]
    anchors = [e for e in rows if e['actor'] == 'runner']
    require(len(anchors) == 1 and all(e['phase'] == signal['phase'] for e in rows), 'index-corrupt')
    cargo = [e for e in rows if e['actor'] == 'cargo']
    result.update(binding='run-command-phase', interval=overlap(anchors[0], commands),
                  cargo=dict(levels=dict(Counter(e['level'] for e in cargo)),
                             untimed=sum(e['atMs'] is None for e in cargo)),
                  libtest=tests(view, signal, rows))
    if 'testDetailsSha256' in view.scope:
        result['testDetailsSha256'] = view.scope['testDetailsSha256']
    return result
