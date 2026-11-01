"""Synthetic frozen-profile reader checks; not Windows measurements."""
import copy
import importlib.util
import json
from pathlib import Path, PureWindowsPath
import unittest

def load(name, file):
    s = importlib.util.spec_from_file_location(name, Path(__file__).with_name(file))
    m = importlib.util.module_from_spec(s); s.loader.exec_module(m); return m

v = load('hash_profile_reader', 'verify-profile-runtime-hashes.py')
f = load('hash_profile_fixture', 'test-runtime-revalidation-proof.py')

def fixture():
    component, source, ref, target = f.fixture()
    pilot = dict(sourceCommit=source['sourceCommit'], sourceManifestSha256=source['manifestSha256'], binaries=[dict(variant=x, file=f'tests-{x}.exe', bytes=10, sha256=x.lower()*64) for x in 'AB'], builds=[dict(variant=x, phase='setup', sourceIdentity={'WINBRIDGE_BUILD_ID':'benchmark-fixture'}) for x in 'AB'])
    raw = f.raw(pilot); directory = 'K:/owned/profile'
    files = {k: component[k] for k in ('reference.json', 'archive-plan.json', 'runtime-manifest.json')}
    files['pilot-report.json'] = raw
    report = dict(schemaVersion=1, kind='update_profile_runtime_hashes', platform='windows', passed=True, error=None, sourceCommit=source['sourceCommit'], sourceManifestSha256=source['manifestSha256'], pilotReportSha256=v.sha(raw), referenceSha256=v.sha(files['reference.json']), runtimeApplied=False, installedRuntimeApplied=False, windowsOpened=False, networkStarted=False, binaryPins=[], commands=[])
    for binary in pilot['binaries']:
        report['binaryPins'].append(dict(variant=binary['variant'], path=str(PureWindowsPath(directory)/binary['file']), bytes=binary['bytes'], beforeSha256=binary['sha256'], afterSha256=binary['sha256']))
    for stage, i, variant in v.ORDER:
        name = f'{stage}-{i}-{variant}'; proof = json.loads(component['runtime-revalidation-proof.json'])
        for sample in proof['samples']:
            sample['elapsedNs'] *= 10 if variant == 'A' else 5
        files[name+'.json'] = f.raw(proof); files[name+'.log'] = component['runtime-revalidation.log']
        report['commands'].append(dict(name=name, variant=variant, executable=str(PureWindowsPath(directory)/f'tests-{variant}.exe'), arguments=v.ARGS, exitCode=0, log=name+'.log', proof=name+'.json', elapsedMs=1))
    files['report.json'] = f.raw(report)
    return files, source, ref, target, raw, directory

class Reader(unittest.TestCase):
    def test_only_the_verified_pilot_format_allows_finite_fractional_times(self):
        args = list(fixture()); pilot = json.loads(args[4]); pilot['libtestMs'] = 123.45
        raw = f.raw(pilot); args[4] = raw; files = dict(args[0]); files['pilot-report.json'] = raw
        report = json.loads(files['report.json']); report['pilotReportSha256'] = v.sha(raw); files['report.json'] = f.raw(report); args[0] = files
        self.assertTrue(v.validate(*args)['passed'])
        for malformed in (b'{"time":NaN}', b'{"time":1e9999}', b'{"time":1.0,"time":2.0}'):
            with self.assertRaises(ValueError): v.decode_pilot(malformed)
        proof = json.loads(files['sample-0-A.json']); proof['samples'][0]['elapsedNs'] = 10.0
        with self.assertRaises(ValueError): v.validate(dict(files, **{'sample-0-A.json':f.raw(proof)}), *args[1:])

    def test_ten_complete_frozen_invocations_are_only_component_evidence(self):
        result = v.validate(*fixture())
        self.assertEqual(result['decision'], 'promising_component_only')
        self.assertEqual(result['medianGain'], .5)
        self.assertFalse(result['liveAdmissionProved'])
        self.assertFalse(result['bootstrapCreationProved'])

    def test_wrong_image_policy_or_selection_cannot_be_relabelled(self):
        args = fixture(); files = args[0]
        changes = [('passed',1), ('networkStarted',True), ('pilotReportSha256','0'*64)]
        for key, value in changes:
            report = json.loads(files['report.json']); report[key] = value
            with self.assertRaises(ValueError): v.validate(dict(files, **{'report.json':f.raw(report)}), *args[1:])
        for edit in ('path','hash','bool_exit','argv','duplicate'):
            report = json.loads(files['report.json'])
            if edit == 'path': report['binaryPins'][0]['path'] = 'K:/elsewhere/tests-A.exe'
            if edit == 'hash': report['binaryPins'][0]['afterSha256'] = '0'*64
            if edit == 'bool_exit': report['commands'][0]['exitCode'] = False
            if edit == 'argv': report['commands'][0]['arguments'] = ['another_test']
            if edit == 'duplicate': report['commands'][1] = copy.deepcopy(report['commands'][0])
            with self.assertRaises(ValueError): v.validate(dict(files, **{'report.json':f.raw(report)}), *args[1:])

    def test_every_invocation_needs_all_hashes_and_the_original_build(self):
        args = fixture(); files = args[0]
        for invocation in ('warmup-0-A', 'sample-7-B'):
            for edit in ('count','build','skipped'):
                damaged = dict(files)
                if edit == 'skipped': damaged[invocation+'.log'] = b'test result: ok. 0 passed; 0 failed; 1 ignored;'
                else:
                    proof = json.loads(files[invocation+'.json'])
                    if edit == 'count': proof['samples'][0]['processHashCallsDelta'] = 5
                    else: proof['benchmarkBuild']['buildId'] = 'another-build'
                    damaged[invocation+'.json'] = f.raw(proof)
                with self.assertRaises(ValueError): v.validate(damaged, *args[1:])

if __name__ == '__main__': unittest.main()
