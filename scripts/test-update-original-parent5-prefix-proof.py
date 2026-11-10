"""Synthetic graph tests only; they do not claim native parent5 custody."""
import copy
import importlib.util
from pathlib import Path
import unittest

def load(name,file):
 s=importlib.util.spec_from_file_location(name,Path(__file__).with_name(file));m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
m=load('parent5','update-original-parent5-prefix-proof.py');fixtures=load('graphs','update-native-test-fixtures.py');sessions=load('session_graphs','test-update-original-session-proof.py')

def fixture():
 proof,source,baseline,target,reservation,files,retirement,marker=sessions.fixture()[0]
 first=proof['cases'][0];second=first['secondWorkflow'];keeper=second['activationKeeper']
 keeper['newOwner']=None;keeper['actualNewOwnerAcquired']=False
 keeper['ownerProbe']=dict(ownerIdBefore=keeper['selection']['selected']['ownerId'],ownerIdAfter=keeper['selection']['selected']['ownerId'],mode='preserved_original',before=copy.deepcopy(keeper['before']),after=copy.deepcopy(keeper['before']),
     lockIdentity='1:2:3',newOwnerClaimed=False,metadataIsAuthority=False)
 for part in (first,second):part.pop('afterOwnedExit');part.pop('ownedJobEmpty',None)
 first['runtimeReplacement']=first.pop('replacement');first['shutdown']=first.pop('beforeReplacement')['shutdown']
 retirement['scenario']='native-original-session-parent5'
 proof['kind']=m.KIND;proof['cases']=[dict(prefixBeforeMigration=first)]
 return proof,source,baseline,target,reservation,files,retirement,marker

class Prefix(unittest.TestCase):
 def test_complete_two_generation_graph_with_preserved_five_and_no_cold_view(self):
  result=m.audit(*fixture());self.assertEqual(result['selectedEpochs'],[2,5]);self.assertEqual(result['negativeAudits'],25)
  self.assertFalse(result['coldFinalizationClaimed']);self.assertFalse(result['fullMain33'])
 def test_admitted_namespace_is_explicit_and_never_changes_legacy_defaults(self):
  values=list(fixture());values[0]['kind']=m.ADMITTED_KIND
  result=m.audit_admitted(*values);self.assertEqual(result['negativeAudits'],25)
  self.assertEqual(result['selectedEpochs'],[2,5]);self.assertFalse(result['fullMain33'])
  with self.assertRaises(ValueError):m.verify(*values)
  values[0]['kind']=m.KIND
  with self.assertRaises(ValueError):m.verify_admitted(*values)
 def test_legacy_main33_keeps_diagnostic_owner_and_cold_requirements(self):
  values=fixtures.two_generations();m.two.verify(*values)
  proof,source,baseline,target,reservation,files,retirement,marker=fixture()
  with self.assertRaises((ValueError,KeyError)):m.two.verify(proof,source,baseline,target,reservation,files,retirement,marker)
  values=list(fixtures.two_generations());values[0]['cases'][0]['secondWorkflow']['activationKeeper']['newOwner']=None
  with self.assertRaises((ValueError,KeyError,TypeError)):m.two.verify(*values)
 def test_wrong_four_job_retirement_or_namespace_is_rejected(self):
  for fault in ('scenario','jobs','namespace'):
   values=list(fixture())
   if fault=='scenario':values[6]['scenario']='native-main-two-generations'
   elif fault=='jobs':values[6]['jobNames'].pop()
   else:values[0]['kind']=m.two.KIND
   with self.subTest(fault=fault),self.assertRaises((ValueError,KeyError)):m.verify(*values)

if __name__=='__main__':unittest.main()
