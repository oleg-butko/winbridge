"""Side-by-side operator evidence. Never combine two attempts into one verdict."""
from dataclasses import dataclass
from pathlib import Path
import re

from .checkpoint import millis, project_state
from .common import MIB, digest, encode, identifier, local_path, parse, read_file, require


@dataclass(repr=False)
class Attempt:
    binding: tuple
    created: float
    key: str
    start_task: str | None
    row: dict


def sample(source):
    path = local_path(Path(source))
    require(path.name == 'state.json', 'checkpoint-required')
    raw = read_file(path, 32 * MIB)
    state = parse(raw)
    snap = project_state(state, digest(raw))
    prepared = state['prepared']
    before = prepared['before']
    worker = before['fencedRequests']['context']
    request = prepared['request']['request']
    expected = request['expected']
    key = request['idempotencyKey']
    require(isinstance(key, str) and key, 'missing-managed-key')
    require(worker['instanceId'] == before['instanceId'], 'worker-context-mismatch')
    installation = identifier(expected['installationId'])
    scope = expected['scopeSha256']
    require(installation and re.fullmatch('[0-9a-f]{64}', scope), 'missing-installation')
    binding = (installation, scope, before['nodeId'], worker['instanceId'], worker['journalIncarnation'],
               state['runnerContext']['instanceId'], state['runnerContext']['journalIncarnation'])
    require(all(isinstance(value, str) and value for value in binding), 'missing-context')
    start = next((t for t in state['tasks'] if t['action'] == 'Start'), {})
    issued = millis(start.get('issuedAt'))
    observed = snap.scope['observedAtMs']
    elapsed = None
    if issued is not None and observed is not None:
        require(millis(state['createdAt']) <= issued <= observed, 'invalid-observation-order')
        elapsed = observed - issued
    fields = ('phase', 'lastProbeVerdict', 'rootPhase', 'revision', 'cycleCompleted', 'startIntents',
              'unconfirmedStart', 'verifiedHistory', 'errorCode', 'originalCommit', 'targetCommit',
              'observedCommit', 'restoredCommit')
    row = {k: snap.summary[k] for k in fields if k in snap.summary}
    row.update(snapshot=snap.sha, updateId=snap.scope['updateId'], startToLastProbeMs=elapsed)
    return Attempt(binding, state['createdAt'], key, start.get('taskId'), row)


def compare(before, after):
    left, right = sample(before), sample(after)
    require(left.binding == right.binding, 'different-installation-or-context')
    require(left.key != right.key
            and (not left.start_task or left.start_task != right.start_task)
            and (not left.row['updateId'] or left.row['updateId'] != right.row['updateId']), 'same-attempt')
    require(left.created < right.created, 'invalid-attempt-order')
    result = dict(live=False, evidence='cached-operator', releaseValidated=False,
                  before=left.row, after=right.row)
    require(len(encode(result)) + 1 <= 2048, 'comparison-too-large')
    return result
