"""Preserve public wrapper selections and reject mixed native profiles."""
import importlib.util,itertools,unittest
from pathlib import Path
s=importlib.util.spec_from_file_location('profiles',Path(__file__).with_name('update-lifetime-native-profiles.py'));p=importlib.util.module_from_spec(s);s.loader.exec_module(p)
class Profiles(unittest.TestCase):
    def test_existing_wrapper_names_and_command_counts_are_frozen(self):
        for args,namespace,count in [({'bridge_closing':True},'bridge-closing',2),({'bridge_abort':True},'bridge-abort',1),({'bridge_entry':True},'bridge-entry',1),({'worker_authorization':True},'worker-authorization',1),({'keeper_creation':True},'keeper-creation',1),({'fresh_admission':True},'fresh-admission',3),({'session_configs':True},'session-configs',1),({},'lifetime-spike',2),({'bootstrap_support':True},'bootstrap-support',3),({'keeper_discovery':True},'keeper-discovery',1),({'bootstrap':True},'bootstrap-exclusion',3),({'keeper_probe':True},'keeper-probe',1),({'bootstrap_files':True},'bootstrap-files',2),({'keeper_launch':True},'keeper-launch-primitives',2),({'keeper_exit':True},'keeper-exit',2),({'bootstrap_sql':True},'bootstrap-sql',1),({'startup_guards':True},'startup-guards',2)]:
            selected=p.select(**args);self.assertEqual(selected['namespace'],namespace);self.assertEqual(selected['commands'],count)
            self.assertEqual(selected['verify'],'verify-update-'+namespace+'-native.py')
    def test_every_mixed_profile_is_rejected_before_rpc(self):
        for first,second in itertools.combinations(('bridge_closing','bridge_abort','bridge_entry','worker_authorization','keeper_creation','fresh_admission','session_configs','bootstrap_support','keeper_discovery','bootstrap','keeper_probe','bootstrap_files','keeper_launch','keeper_exit','bootstrap_sql','startup_guards'),2):
            with self.assertRaises(ValueError):p.select(**{first:True,second:True})
    def test_selected_metadata_cannot_change_later_calls(self):
        old=p.select();old['commands']=999;self.assertEqual(p.select()['commands'],2)
if __name__=='__main__':unittest.main()
