import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch
import uuid

s=importlib.util.spec_from_file_location('control',Path(__file__).with_name('launcher-control.py'))
m=importlib.util.module_from_spec(s);s.loader.exec_module(m)

class ControlTests(unittest.TestCase):
    def test_busy_observation_is_pending_then_reads_same_operation(self):
        calls=[]
        def invoke(command,*args):
            calls.append(command)
            if len(calls)==2:raise RuntimeError('Supervisor IPC connect timeout; request not sent')
            return self.reply
        with patch.object(self.client,'call',side_effect=invoke):
            result,terminal=self.client.process_response(self.path)
            self.assertFalse(terminal);self.assertEqual(result['phase'],'observation_pending')
            result,terminal=self.client.process_response(self.path)
        self.assertTrue(terminal);self.assertEqual(calls,['run-package','package-status','package-status'])

    def test_changed_package_remains_terminal(self):
        self.request['manifestSha256']='a'*64;m.publish(self.path,self.request)
        result,terminal=self.client.process_response(self.path)
        self.assertTrue(terminal);self.assertIn('error',result)

    def test_endpoint_uses_current_sid_and_rejects_unexpected_output(self):
        reply=subprocess.CompletedProcess([],0,stdout=b'"host,user","S-1-5-21-123-1001"\r\n')
        with patch.dict(m.os.environ,{'SystemRoot':'C:/Windows'}),patch.object(m.subprocess,'run',return_value=reply):
            self.assertEqual(m.launcher_endpoint('204'),r'\\.\pipe\WinBridge-S-1-5-21-123-1001-test-launcher-204')
            self.assertEqual(m.launcher_endpoint('203'),r'\\.\pipe\WinBridge-S-1-5-21-123-1001-test-launcher-203')
            reply.stdout=b'"user","bad\\pipe"'
            with self.assertRaises(ValueError):m.launcher_endpoint('203')

    def test_slot_203_refuses_204_package_and_observes_only_203(self):
        client=m.Client(self.shared,self.client.installation,self.client.launcher,14364,slot='203')
        request=dict(self.request,sessionId=client.session)
        path=client.channel/'requests'/self.path.name
        m.publish(path,request)
        self.assertNotEqual(client.channel,self.client.channel)
        self.assertNotEqual(client.local,self.client.local)
        with patch.object(client,'call') as call:
            with self.assertRaises(ValueError):client.process(path)
            call.assert_not_called()

        manifest_path=self.source/'package.json'
        manifest=json.loads(manifest_path.read_bytes())
        raw=json.dumps(dict(manifest,slot='203')).encode()
        manifest_path.write_bytes(raw)
        m.publish(path,dict(request,manifestSha256=hashlib.sha256(raw).hexdigest()))
        output=client.installation/'.winbridge/updater/test-launcher-203/operations'/self.op
        output.mkdir(parents=True)
        (output/'stdout.log').write_text('slot 203')
        launcher_reply=subprocess.CompletedProcess([],0,stdout=json.dumps(self.reply).encode())
        original_sha=m.sha
        with patch.object(m,'sha',side_effect=lambda p: m.LAUNCHER_SHA if p==client.launcher else original_sha(p)), \
             patch.object(m.subprocess,'run',return_value=launcher_reply) as call:
            self.assertEqual(client.process(path)['output']['stdout.log'],'slot 203')
            self.assertEqual([entry.args[0][1:4] for entry in call.call_args_list],
                             [['--slot','203','run-package'],['--slot','203','package-status']])

    def test_peer_image_path_must_match(self):
        m.verify_launcher_path(r'\\?\K:\WinBridge\launcher.exe',r'k:/winbridge/launcher.exe')
        with self.assertRaises(ValueError):m.verify_launcher_path(r'K:\other\launcher.exe',r'K:\WinBridge\launcher.exe')

    def test_pid_change_after_unknown_run_never_replays(self):
        self.client.auto_pid=True;self.client.endpoint='test pipe';calls=[]
        def invoke(argv,**kwargs):
            calls.append(argv)
            if argv[3]=='run-package':raise subprocess.TimeoutExpired('launcher',30)
            return subprocess.CompletedProcess(argv,0,stdout=json.dumps(self.reply).encode())
        original_sha=m.sha
        with patch.object(m,'sha',side_effect=lambda p: m.LAUNCHER_SHA if p==self.client.launcher else original_sha(p)), \
             patch.object(m,'discover_launcher',side_effect=[1234,5678]), \
             patch.object(m.subprocess,'run',side_effect=invoke):
            with self.assertRaises(subprocess.TimeoutExpired):self.client.process(self.path)
            self.client.process(self.path)
        self.assertEqual([(row[3],row[4]) for row in calls],[('run-package','1234'),('package-status','5678')])

    def test_changed_pid_ready_publication_retried(self):
        self.client.auto_pid=True;self.client.endpoint='test pipe';self.client.ready={'launcherPid':11748}
        with patch.object(m,'discover_launcher',return_value=1234), \
             patch.object(m,'publish',side_effect=[PermissionError('busy'),None]) as publish:
            self.client.refresh_launcher();self.assertTrue(self.client.ready_pending)
            self.client.refresh_launcher();self.assertFalse(self.client.ready_pending)
            self.assertEqual(publish.call_count,2)

    def test_publish_retries_windows_sharing_violation(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/'response.json';replace=m.os.replace
            calls=[]
            def busy_once(src,dst):
                calls.append(src)
                if len(calls)==1:raise PermissionError('sharing violation')
                replace(src,dst)
            with patch.object(m.os,'replace',side_effect=busy_once),patch.object(m.time,'sleep'):
                m.publish(p,{'phase':'exited'})
            self.assertEqual(json.loads(p.read_text()),{'phase':'exited'})
            self.assertEqual(list(Path(d).glob('*.tmp')),[])

    def test_failed_publication_preserves_previous_response(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/'response.json';p.write_text('{}')
            with patch.object(m.os,'replace',side_effect=PermissionError('busy')),patch.object(m.time,'sleep'):
                with self.assertRaises(PermissionError):m.publish(p,{'phase':'exited'})
            self.assertEqual(p.read_text(),'{}')
            self.assertEqual(list(Path(d).glob('*.tmp')),[])

    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.addCleanup(self.temp.cleanup)
        self.root=Path(self.temp.name);self.shared=self.root/'shared';self.shared.mkdir()
        self.client=m.Client(self.shared,self.root/'installation',self.root/'launcher.exe',11748)
        self.op=str(uuid.uuid4());self.rid=str(uuid.uuid4())
        self.source=self.shared/'package';self.source.mkdir();script=b'exit 0\n';(self.source/'run.ps1').write_bytes(script)
        manifest={'schemaVersion':1,'slot':'204','script':'run.ps1','arguments':[],
                  'files':[{'path':'run.ps1','sha256':hashlib.sha256(script).hexdigest()}]}
        raw=json.dumps(manifest).encode();(self.source/'package.json').write_bytes(raw)
        self.request={'schemaVersion':1,'sessionId':self.client.session,'requestId':self.rid,
            'kind':'run-package','operationId':self.op,'sourceDirectory':'package',
            'stageName':'control-test','manifestSha256':hashlib.sha256(raw).hexdigest()}
        self.path=self.client.channel/'requests'/(self.rid+'.json');m.publish(self.path,self.request)
        self.reply={'servicePackageVersion':1,'operation':{'operationId':self.op,'phase':'exited','exitCode':0}}

    def test_unknown_acceptance_is_never_reissued(self):
        calls=[]
        def call(*args):
            calls.append(args)
            if args[0]=='run-package':raise subprocess.TimeoutExpired('launcher',30)
            return self.reply
        with patch.object(self.client,'call',side_effect=call):
            with self.assertRaises(subprocess.TimeoutExpired):self.client.process(self.path)
            self.client.process(self.path)
        self.assertEqual(sum(row[0]=='run-package' for row in calls),1)

    def test_changed_intent_refused(self):
        with patch.object(self.client,'call',return_value=self.reply):self.client.process(self.path)
        self.request['manifestSha256']='a'*64;m.publish(self.path,self.request)
        with patch.object(self.client,'call') as call:
            with self.assertRaises(ValueError):self.client.process(self.path)
            call.assert_not_called()

    def test_paths_and_changed_package_never_reach_launcher(self):
        for key,value in [('sourceDirectory','../outside'),('stageName','../runtime'),('manifestSha256','a'*64)]:
            req=dict(self.request);req[key]=value;m.publish(self.path,req)
            with patch.object(self.client,'call') as call:
                with self.assertRaises(ValueError):self.client.process(self.path)
                call.assert_not_called()

    def test_links_refused(self):
        link=self.shared/'link';link.symlink_to(self.root/'missing')
        with self.assertRaises(ValueError):m.safe(link)

    def test_inspect_uses_only_fixed_output_scope_and_bounds_tail(self):
        out=self.client.installation/'.winbridge/updater/test-launcher-204/operations'/self.op;out.mkdir(parents=True)
        (out/'stderr.log').write_bytes(b'x'*70000)
        reply=dict(self.reply);reply['operation']=dict(self.reply['operation'],outputDirectory='/untrusted')
        with patch.object(self.client,'call',return_value=reply):result=self.client.inspect(self.op)
        self.assertEqual(len(result['output']['stderr.log']),65536)
        reply['operation']['operationId']=str(uuid.uuid4())
        with patch.object(self.client,'call',return_value=reply):
            with self.assertRaises(ValueError):self.client.inspect(self.op)

if __name__=='__main__':unittest.main()
