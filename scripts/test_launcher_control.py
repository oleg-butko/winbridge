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
