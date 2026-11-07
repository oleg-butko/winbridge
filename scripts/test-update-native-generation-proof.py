"""Synthetic reader tests, never Windows process or two-workflow evidence."""
import copy
import importlib.util
from pathlib import Path
import unittest


def load(name, filename):
    spec = importlib.util.spec_from_file_location(name, Path(__file__).with_name(filename))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


k = load('generation_keeper', 'update-activation-keeper-proof.py')
base = load('generation_fixture', 'test-update-activation-keeper-proof.py')
bootstrap = load('creation_reader', 'update-activation-bootstrap-proof.py')
bootstrap_fixture = load('creation_fixture', 'test-update-activation-bootstrap-proof.py')
g = k.f.generations


def fixture():
    proof, source, target, reservation = base.fixture(updater_schema=25)
    second = copy.deepcopy(proof['cases'][0])
    scope = second['activationLifetime']['record']['command']['binding']['updateId']
    for name, duplicate, prefix, key, marker in (
        ('activationFinalization', 'duplicate', 'ACTIVE', 'main30-active-once', 'main30-active-count.txt'),
        ('activationKeeper', 'duplicateTask', 'KEEPER', 'main31-keeper-active-once', 'main31-keeper-count.txt'),
    ):
        view = second[name]
        for task in (view['task'], view['accepted']['response']['task'], view[duplicate]['response']['task']):
            task['submission']['command']['arguments'] = ['/d', '/c', 'echo '+prefix+'>>'+g.effect_file(scope, marker)]
            task['submission']['idempotencyKey'] = g.effect_key(scope, key)
    proof['cases'][0]['secondWorkflow'] = second
    proof['secondTarget'] = target
    proof['target'] = dict(sourceCommit='1'*40, manifestSha256='2'*64)
    return proof, source, target, reservation


class GenerationReader(unittest.TestCase):
    def test_creation_keeps_loaded_baseline_separate_from_requested_source_without_stop(self):
        proof, _, baseline, _ = bootstrap_fixture.fixture()
        case = proof['cases'][0]
        b = case.pop('activationBootstrap')
        requested = dict(sourceCommit='6'*40, manifestSha256='7'*64)
        b['beforeEffects'] = b.pop('beforeStop')
        b['originalKeeperAliveAtHandoff'] = b.pop('originalKeeperAlive')
        for key in ('after', 'stopped', 'actualChildExited', 'secondUpdaterWorkflowProved'):
            del b[key]
        # W1 remains from the loaded baseline; its fresh helper is from C.
        b['reservation']['intent']['updaterBuild'].update(
            sourceCommit=requested['sourceCommit'],
            sourceManifestSha256=requested['manifestSha256'])
        b['request']['source'] = requested
        b['report']['request'] = copy.deepcopy(b['request'])
        b['reservation']['intent']['update']['request'] = copy.deepcopy(b['request'])
        b['beforeEffects'][1]['request'] = copy.deepcopy(b['request'])
        def check(value):
            return bootstrap.verify_creation(case, baseline, requested, value,
                before_key='beforeEffects', keeper_alive_key='originalKeeperAliveAtHandoff')
        check(b)
        faults = [('reservation/intent/updaterBuild/sourceCommit', baseline['sourceCommit']),
                  ('reservation/intent/updaterBuild/sourceManifestSha256', baseline['manifestSha256']),
                  ('report/build/sourceCommit', requested['sourceCommit']),
                  ('report/request/source', baseline), ('originalKeeperAliveAtHandoff', False),
                  ('beforeEffects/1/phase', 'committed'), ('beforeEffects/1/revision', False),
                  ('report/phases/6/data/updatedAtMs', b['report']['phases'][3]['data']['expiresAtMs']),
                  ('outsideOriginalJob', False), ('insideFixtureGuardian', False)]
        for path, value in faults:
            bad = copy.deepcopy(b)
            parts = path.split('/')
            node = bad
            for part in parts[:-1]:
                node = node[int(part)] if isinstance(node, list) else node[part]
            node[int(parts[-1]) if isinstance(node, list) else parts[-1]] = value
            with self.assertRaises(ValueError, msg=path):
                check(bad)

    def test_second_prefix_requires_explicit_mode_own_target_and_scoped_effects(self):
        values = fixture()
        k.verify(*values, updater_schema=25, generation=k.Generation.SECOND)
        with self.assertRaises(ValueError):
            k.verify(*values, updater_schema=25)
        for mode in ('second', True, None, object()):
            with self.assertRaises(ValueError):
                k.verify(*values, updater_schema=25, generation=mode)

    def test_scoped_marker_and_key_cannot_fall_back_to_first_generation(self):
        for name, duplicate, prefix, key, marker in (
            ('activationFinalization', 'duplicate', 'ACTIVE', 'main30-active-once', 'main30-active-count.txt'),
            ('activationKeeper', 'duplicateTask', 'KEEPER', 'main31-keeper-active-once', 'main31-keeper-count.txt'),
        ):
            for fault in ('filename', 'key', 'foreign-key'):
                proof, source, target, reservation = fixture()
                view = proof['cases'][0]['secondWorkflow'][name]
                for task in (view['task'], view['accepted']['response']['task'], view[duplicate]['response']['task']):
                    if fault == 'filename':
                        task['submission']['command']['arguments'] = ['/d', '/c', 'echo '+prefix+'>>'+marker]
                    else:
                        task['submission']['idempotencyKey'] = key if fault == 'key' else key+'-11111111-1111-4111-8111-111111111111'
                with self.assertRaises(ValueError, msg=name+'/'+fault):
                    k.verify(proof, source, target, reservation, updater_schema=25, generation=k.Generation.SECOND)

    def test_canonical_scope_target_and_single_component_marker(self):
        for scope in ('../other', 'other', True, '', 'AAAAAAAA-AAAA-4AAA-8AAA-AAAAAAAAAAAA'):
            proof, source, target, reservation = fixture()
            proof['cases'][0]['secondWorkflow']['activationLifetime']['record']['command']['binding']['updateId'] = scope
            with self.assertRaises(ValueError):
                k.verify(proof, source, target, reservation, updater_schema=25, generation=k.Generation.SECOND)
        proof, source, target, reservation = fixture()
        proof['secondTarget'] = proof['target']
        with self.assertRaises(ValueError):
            k.verify(proof, source, target, reservation, updater_schema=25, generation=k.Generation.SECOND)
        for name in ('../count.txt', 'dir/count.txt', 'dir\\count.txt', '.hidden', 'name.'):
            with self.assertRaises(ValueError):
                g.effect_file(None, name)
        self.assertEqual(g.effect_file(None, 'main30-active-count.txt'), 'main30-active-count.txt')


if __name__ == '__main__':
    unittest.main()
