"""Explicit fixed executable slots; this never grants firewall access or custody."""
from pathlib import PureWindowsPath


SLOTS = {
    'debian-204': PureWindowsPath('K:/_proj-26/winbridge/runtime-test-204'),
    'debian-205': PureWindowsPath('K:/_proj-26/winbridge/runtime-test-205'),
}


def select(slot_id, runtime, *, two_generations, profile, host, node_id):
    runtime = PureWindowsPath(runtime)
    if slot_id not in SLOTS or runtime != SLOTS[slot_id]:
        raise ValueError('Declared fixed network slot differs from its constant runtime path')
    if slot_id == 'debian-205' and not (
            two_generations and profile == 'worker19-updater26'
            and host == '192.168.44.205' and node_id == 'debian-205'):
        raise ValueError('debian-205 slot requires explicit schema26 Main33 on controller .205')
    return dict(schemaVersion=1, id=slot_id, runtimeDirectory=str(SLOTS[slot_id]),
                workerExecutable=str(SLOTS[slot_id]/'winbridge-worker.exe'),
                controllerHost=host, controllerNodeId=node_id, firewallAccessAssumed=False)


def verify(meta, before, reservation, request, *, two_generations, profile):
    runtime = PureWindowsPath(meta['testRuntimeDirectory'])
    declaration = meta.get('networkSlot')
    if declaration is None:
        # Frozen legacy receipts retain precisely the original .204 contract.
        if runtime != SLOTS['debian-204']:
            raise ValueError('Nonlegacy network slot requires its original explicit declaration')
        return
    from urllib.parse import urlsplit
    connection = before['controllerConnection']
    expected = select(declaration['id'], runtime, two_generations=two_generations,
                      profile=profile, host=urlsplit(connection['url']).hostname,
                      node_id=connection.get('controllerNodeId'))
    if (declaration != expected or type(declaration.get('schemaVersion')) is not int
            or declaration.get('firewallAccessAssumed') is not False
            or PureWindowsPath(reservation['runtimeDirectory']) != runtime):
        raise ValueError('Network slot declaration/actual reservation changed')
    command = request['request']['request']['command']
    import base64
    arguments = command['arguments']
    if len(arguments) >= 2 and arguments[-2] == '-EncodedCommand':
        script = base64.b64decode(arguments[-1], validate=True).decode('utf-16le')
    else:
        script = arguments[-1]
    marker = "-TestRuntimeDirectory '"+str(runtime).replace("'", "''")+"'"
    if script.count(marker) != 1:
        raise ValueError('Saved native command does not use its declared fixed slot')
    return declaration


def proof_runtime(reservation, declaration, *, kind, updater_schema):
    """Pass the explicit, previously verified slot through the full graph.

    Frozen direct readers retain .204. Only schema26 Main33 may select .205;
    this never accepts an arbitrary runtime path or infers firewall access.
    """
    runtime = PureWindowsPath(reservation['runtimeDirectory'])
    expected_runtime = SLOTS['debian-204']
    if declaration is not None:
        expected = select(declaration['id'], runtime,
                          two_generations=kind == 'activation_two_generations_main_native_proof',
                          profile='worker19-updater'+str(updater_schema),
                          host=declaration['controllerHost'], node_id=declaration['controllerNodeId'])
        if (declaration != expected or type(declaration.get('schemaVersion')) is not int
                or declaration.get('firewallAccessAssumed') is not False):
            raise ValueError('Finalization requires the exact verified network declaration')
        expected_runtime = SLOTS[declaration['id']]
    if runtime != expected_runtime:
        raise ValueError('Worker escaped explicitly declared stable network slot')
    return runtime
