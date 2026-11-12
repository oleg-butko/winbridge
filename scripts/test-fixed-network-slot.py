"""Fixed path declarations are not a firewall or execution authority."""
import base64
import copy
import importlib.util
from pathlib import Path
import unittest

s = importlib.util.spec_from_file_location('slots', Path(__file__).with_name('fixed-network-slot.py'))
slots = importlib.util.module_from_spec(s)
s.loader.exec_module(slots)


def selected(slot='debian-205', **changes):
    args = dict(two_generations=True, profile='worker19-updater26',
                host='192.168.44.205', node_id='debian-205')
    args.update(changes)
    return slots.select(slot, slots.SLOTS[slot], **args)


def fixture():
    declaration = selected()
    meta = dict(testRuntimeDirectory=declaration['runtimeDirectory'], networkSlot=declaration)
    before = dict(controllerConnection=dict(url='ws://192.168.44.205:1143', controllerNodeId='debian-205'))
    reservation = dict(runtimeDirectory=declaration['runtimeDirectory'])
    script = "& test.ps1 -TestRuntimeDirectory '"+declaration['runtimeDirectory']+"'"
    request = dict(request=dict(request=dict(command=dict(arguments=[
        '-NoProfile', '-NonInteractive', '-EncodedCommand', base64.b64encode(script.encode('utf-16le')).decode()]))))
    return meta, before, reservation, request


class SlotTests(unittest.TestCase):
    def test_finalization_keeps_legacy_default_and_requires_explicit_205_main33(self):
        kind = 'activation_two_generations_main_native_proof'
        reservation = dict(runtimeDirectory=str(slots.SLOTS['debian-205']))
        declaration = selected()
        self.assertEqual(slots.proof_runtime(reservation, declaration, kind=kind, updater_schema=26),
                         slots.SLOTS['debian-205'])
        for changes in (dict(declaration=None), dict(kind='activation_finalization_main_native_proof'),
                        dict(updater_schema=25), dict(updater_schema=True),
                        dict(reservation=dict(runtimeDirectory=str(slots.SLOTS['debian-204']))),
                        dict(declaration=dict(declaration, schemaVersion=True)),
                        dict(declaration=dict(declaration, firewallAccessAssumed=True))):
            args = dict(reservation=reservation, declaration=declaration, kind=kind, updater_schema=26)
            args.update(changes)
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                slots.proof_runtime(**args)
        self.assertEqual(slots.proof_runtime(dict(runtimeDirectory=str(slots.SLOTS['debian-204'])),
                                           None, kind='legacy', updater_schema=23), slots.SLOTS['debian-204'])

    def test_legacy_slot_is_unchanged_and_does_not_assume_firewall_access(self):
        value = selected('debian-204', profile='worker19-updater25', host='192.168.44.203', node_id='debian-203')
        self.assertEqual(value['workerExecutable'], r'K:\_proj-26\winbridge\runtime-test-204\winbridge-worker.exe')
        self.assertIs(value['firewallAccessAssumed'], False)
        slots.verify(dict(testRuntimeDirectory=value['runtimeDirectory']), {}, {}, {},
                     two_generations=True, profile='worker19-updater25')

    def test_205_requires_explicit_profile_host_node_and_exact_path(self):
        for changes in (dict(two_generations=False), dict(profile='worker19-updater25'),
                        dict(host='192.168.44.203'), dict(node_id='debian-203')):
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                selected(**changes)
        for path in (slots.SLOTS['debian-204'], r'K:\_proj-26\winbridge\arbitrary',
                     r'K:\_proj-26\winbridge\runtime-test-205\..\runtime-test-204'):
            with self.subTest(path=path), self.assertRaises(ValueError):
                slots.select('debian-205', path, two_generations=True,
                             profile='worker19-updater26', host='192.168.44.205', node_id='debian-205')
        with self.assertRaises(ValueError):
            slots.select('debian-204', slots.SLOTS['debian-205'], two_generations=True,
                         profile='worker19-updater26', host='192.168.44.205', node_id='debian-205')

    def test_saved_declaration_must_match_actual_reservation_and_command(self):
        meta, before, reservation, request = fixture()
        slots.verify(meta, before, reservation, request, two_generations=True, profile='worker19-updater26')
        for fault in range(7):
            a, b, c, d = copy.deepcopy((meta, before, reservation, request))
            if fault == 0: del a['networkSlot']
            elif fault == 1: a['networkSlot']['firewallAccessAssumed'] = True
            elif fault == 2: a['networkSlot']['schemaVersion'] = True
            elif fault == 3: b['controllerConnection']['url'] = 'ws://192.168.44.203:1143'
            elif fault == 4: c['runtimeDirectory'] = str(slots.SLOTS['debian-204'])
            elif fault == 5: d['request']['request']['command']['arguments'][-1] = 'invalid base64'
            else: d['request']['request']['command']['arguments'] = ['-Command', "& test.ps1 -TestRuntimeDirectory 'foreign'"]
            with self.subTest(fault=fault), self.assertRaises((ValueError, UnicodeError)):
                slots.verify(a, b, c, d, two_generations=True, profile='worker19-updater26')


if __name__ == '__main__':
    unittest.main()
