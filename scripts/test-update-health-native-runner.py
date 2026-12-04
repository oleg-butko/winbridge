#!/usr/bin/env python3
"""Archive admission must reject mutations before remote extraction/execution."""
import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
import zipfile

spec=importlib.util.spec_from_file_location('health',Path(__file__).with_name('validate-update-health-actor-native.py'))
health=importlib.util.module_from_spec(spec);spec.loader.exec_module(health)

class ArchiveTests(unittest.TestCase):
    def package(self,root,mutation=''):
        path=root/'source.zip';content=b'fn main(){}'
        manifest={'schemaVersion':1,'dirty':False,'includesBuiltUi':True,'sourceCommit':'a'*40,'files':[{'path':'src/main.rs','bytes':len(content),'sha256':hashlib.sha256(content).hexdigest()}]}
        if mutation=='dirty':manifest['dirty']=True
        if mutation=='no-ui':manifest['includesBuiltUi']=False
        with zipfile.ZipFile(path,'w') as z:
            z.writestr('winbridge/winbridge-source-manifest.json',json.dumps(manifest))
            z.writestr('winbridge/src/main.rs',b'corrupt' if mutation=='hash' else content)
            if mutation=='extra':z.writestr('winbridge/unlisted',b'unsafe')
            if mutation=='traversal':z.writestr('winbridge/../escape.ps1',b'unsafe')
            if mutation=='case':z.writestr('WINBRIDGE/src/main.rs',content)
            if mutation=='symlink':
                e=zipfile.ZipInfo('winbridge/link');e.create_system=3;e.external_attr=(0o120777<<16);z.writestr(e,b'../../outside')
        return path
    def test_clean_package_keeps_exact_source_archive_and_manifest_hashes(self):
        with tempfile.TemporaryDirectory() as d:
            p=self.package(Path(d));pin=health.archive_pin(p)
            self.assertEqual(pin['archiveSha256'],hashlib.sha256(p.read_bytes()).hexdigest());self.assertEqual(pin['sourceCommit'],'a'*40)
    def test_mutated_or_unsafe_zip_never_reaches_remote_execution(self):
        for kind in ['dirty','hash','extra','traversal','case','symlink']:
            with self.subTest(kind=kind),tempfile.TemporaryDirectory() as d:
                with self.assertRaises((ValueError,KeyError)):
                    health.archive_pin(self.package(Path(d),kind))
    def test_no_ui_archive_is_accepted_only_by_explicit_development_admission(self):
        with tempfile.TemporaryDirectory() as d:
            p=self.package(Path(d),'no-ui')
            with self.assertRaises(ValueError):health.archive_pin(p)
            self.assertEqual(health.archive_pin(p,require_built_ui=False)['sourceCommit'],'a'*40)
            bad=self.package(Path(d),'hash')
            with self.assertRaises(ValueError):health.archive_pin(bad,require_built_ui=False)

    def test_focused_native_verifier_admits_no_ui_then_checks_saved_run(self):
        spec=importlib.util.spec_from_file_location('focused_verifier',Path(__file__).with_name('verify-update-lifetime-spike-native.py'))
        verifier=importlib.util.module_from_spec(spec);spec.loader.exec_module(verifier)
        with tempfile.TemporaryDirectory() as d:
            root=Path(d);archive=self.package(root,'no-ui');meta=root/'run-info.json'
            meta.write_text(json.dumps(dict(keeperExit=True,source=health.archive_pin(archive,require_built_ui=False),run='invalid')))
            with self.assertRaisesRegex(ValueError,'Saved source/run changed'):
                verifier.verify(meta,archive,keeper_exit=True)

    def test_symlink_source_is_not_admitted_as_immutable_publication(self):
        with tempfile.TemporaryDirectory() as d:
            p=self.package(Path(d));link=Path(d)/'linked.zip';link.symlink_to(p)
            with self.assertRaises(ValueError):health.archive_pin(link)

class ReceiptBytesTests(unittest.TestCase):
    def receipt(self):
        return dict(schemaVersion=1, updateId='u', intentSha256='h', parentRevision=2,
                    completedAtMs=3, directoryIdentity='d', files=[dict(path='K:\\é', bytes=7,
                    sha256='s', fileIdentity='i', querySupported=True)])

    def test_preimage_hash_uses_rust_field_order_and_utf8_after_json_key_reordering(self):
        receipt = self.receipt()
        receipt['files'][0] = dict(reversed(list(receipt['files'][0].items())))
        receipt = dict(reversed(list(receipt.items())))
        expected = '{"schemaVersion":1,"updateId":"u","intentSha256":"h","parentRevision":2,"completedAtMs":3,"directoryIdentity":"d","files":[{"path":"K:\\\\é","bytes":7,"sha256":"s","fileIdentity":"i","querySupported":true}]}'.encode()
        self.assertEqual(health.preimages_receipt_bytes(receipt), expected)

    def test_unknown_receipt_or_image_fields_are_never_silently_dropped_from_hash(self):
        for image in [False, True]:
            receipt = self.receipt()
            (receipt['files'][0] if image else receipt)['unknown'] = True
            with self.assertRaises(ValueError): health.preimages_receipt_bytes(receipt)

class BackupReasonTests(unittest.TestCase):
    def test_cleanup_stderr_controls_match_saved_reason_without_dropping_format_characters(self):
        self.assertEqual(health.backup_failure_reason('Artifact query failed; stderr=WinBridge: The file exists. (os error 80)\n'),
                         'Artifact query failed; stderr=WinBridge: The file exists. (os error 80)')
        self.assertEqual(health.backup_failure_reason('A\n\r\t\x7f\x85B\u200d🧪'), 'AB\u200d🧪')

    def test_reason_bound_counts_scalars_instead_of_utf8_bytes_or_utf16_units(self):
        self.assertEqual(health.backup_failure_reason('🧪'*901), '🧪'*900)

class RuntimeSchemaAdmissionTests(unittest.TestCase):
    def package(self, root, name, updater, worker=16):
        path = root/name
        with zipfile.ZipFile(path, 'w') as archive:
            archive.writestr('winbridge/apps/update/src/journal.rs', f'pub const UPDATE_SCHEMA_VERSION: u32 = {updater};\n')
            archive.writestr('winbridge/apps/worker/src/store.rs', f'pub const JOURNAL_SCHEMA_VERSION: u32 = {worker};\n')
        return path

    def test_runtime_modes_keep_explicit_matching_schemas(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            for schema in [14, 15]:
                producer = self.package(root, f'producer{schema}.zip', schema)
                target = self.package(root, f'target{schema}.zip', schema)
                health.require_runtime_schemas([producer, target], schema)
                with self.assertRaises(ValueError):
                    health.require_runtime_schemas([producer, target], 29-schema)

    def test_mixed_updater_or_worker_generations_never_reach_submission(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            producer = self.package(root, 'producer.zip', 15)
            for name, updater, worker in [('old-updater.zip', 14, 16), ('old-worker.zip', 15, 15)]:
                target = self.package(root, name, updater, worker)
                with self.assertRaises(ValueError):
                    health.require_runtime_schemas([producer, target], 15)

    def test_current_replacement_fault_profile_pins_both_archives(self):
        worker, updater = health.REPLACEMENT_FAULT_SCHEMAS['worker19-updater27']
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            producer = self.package(root, 'producer.zip', 27, 19)
            target = self.package(root, 'target.zip', 27, 19)
            health.require_runtime_schemas([producer, target], updater, expected_worker=worker)
            for index, (candidate_updater, candidate_worker) in enumerate(((26, 19), (27, 16))):
                wrong = self.package(root, f'wrong-{index}.zip', candidate_updater, candidate_worker)
                with self.assertRaises(ValueError):
                    health.require_runtime_schemas([producer, wrong], updater, expected_worker=worker)
                with self.assertRaises(ValueError):
                    health.require_runtime_schemas([wrong, target], updater, expected_worker=worker)

if __name__=='__main__':unittest.main()
