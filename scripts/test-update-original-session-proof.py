"""Synthetic observer regressions; never a native session/migration proof."""
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
import zipfile

def load(name,file):
    s=importlib.util.spec_from_file_location(name,Path(__file__).with_name(file))
    m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m

p=load('session_reader','update-original-session-proof.py')
fixtures=load('session_fixture','update-native-test-fixtures.py')
main=load('session_main','update-two-generations-proof.py')
gate=load('session_gate','verify-update-service-main-native.py')

def fixture():
    values=fixtures.two_generations()
    r=values[0]['cases'][0]['secondWorkflow']['bootstrap']['report']
    proof=dict(schemaVersion=1,kind='original_updater_session_probe',worker=copy.deepcopy(r['worker']),
        generation=r['generation'],context=copy.deepcopy(r['context']),
        requestSha256=hashlib.sha256(json.dumps(r['request'],sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()).hexdigest(),
        excludedReaderSqliteCode=5,**{k:True for k in p.TRUE},**{k:False for k in p.FALSE})
    r['phases'][0]['data']['originalSession']=proof
    return values,proof,r

class SessionReader(unittest.TestCase):
    def test_exact_binding_and_negative_audits_integrate_with_main33(self):
        values,proof,r=fixture()
        result=p.audit(proof,r['worker'],r['generation'],r['context'],r['request'])
        self.assertEqual(result['negativeAudits'],15)
        checked=main.verify(*values,require_original_session=True)
        self.assertEqual(checked['originalSession'],result)
        self.assertFalse(result['futureSchemaProved'])

    def test_missing_proof_cannot_pass_a_source_that_requires_the_probe(self):
        values,_,r=fixture();del r['phases'][0]['data']['originalSession']
        main.verify(*values) # Frozen legacy source keeps its previous contract.
        with self.assertRaises(ValueError):main.verify(*values,require_original_session=True)
        _,proof,r=fixture()
        for key in list(proof):
            bad=copy.deepcopy(proof);del bad[key]
            with self.subTest(missing=key),self.assertRaises(ValueError):
                p.verify(bad,r['worker'],r['generation'],r['context'],r['request'])

    def test_required_probe_comes_from_the_pinned_worker_source(self):
        with tempfile.TemporaryDirectory() as tmp:
            archive=Path(tmp)/'source.zip'
            for code,required in [(b'legacy bootstrap',False),(b'kind:"original_updater_session_probe"',True)]:
                with zipfile.ZipFile(archive,'w') as z:z.writestr('winbridge/apps/worker/src/bootstrap_validation.rs',code)
                self.assertIs(gate.original_session_required(archive),required)

if __name__=='__main__':unittest.main()
