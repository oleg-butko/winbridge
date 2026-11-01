"""Synthetic selection/identity audits, never Windows execution evidence."""
import importlib.util,json,unittest
from pathlib import Path
s=importlib.util.spec_from_file_location('guards',Path(__file__).with_name('update-startup-guards-proof.py'))
p=importlib.util.module_from_spec(s);s.loader.exec_module(p)
def fixture():
    source=dict(sourceCommit='a'*40,manifestSha256='b'*64)
    build=dict(version='0.2.0',buildId='fixture',sourceCommit=source['sourceCommit'],sourceManifestSha256=source['manifestSha256'],sourceDirty=False)
    args=[['build','-p','winbridge-update','--features','bundled-sqlite','--bin','winbridge-update','--locked','--offline'],['test','-p','winbridge-update','--features','bundled-sqlite','--lib','--locked','--offline','--','--exact',p.TEST,'--test-threads=1','--nocapture']]
    commands=[dict(executable='cargo',name=name,log=name+'.log',exitCode=0,arguments=arg)for name,arg in zip(('startup-guards-build','startup-guards'),args)]
    log='running 1 test\nWinBridge startup guard build '+json.dumps(build)+'\n'+f'test {p.TEST} ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored;\n'
    return {'report.json':json.dumps(dict(commands=commands)).encode(),'startup-guards-build.log':b'fixture','startup-guards.log':log.encode()},source
class Reader(unittest.TestCase):
    def test_exact_file_guards_never_claim_live_startup(self):
        files,source=fixture();r=p.audit(files,source,None)
        self.assertTrue(r['startupFileGuardsProved']);self.assertFalse(r['liveStartupProved']);self.assertFalse(r['physicalGrantCreated'])
    def test_wrong_build_skipped_failed_and_repeated_tests_fail_closed(self):
        files,source=fixture();raw=files['startup-guards.log']
        for bad in (raw+raw,raw.replace(b'1 passed',b'0 passed'),raw.replace(b'0 failed',b'1 failed'),raw.replace(b'"sourceDirty": false',b'"sourceDirty": true')):
            with self.assertRaises(ValueError):p.audit(dict(files,**{'startup-guards.log':bad}),source,None)
    def test_wrong_command_count_or_selection_cannot_skip_the_guard(self):
        files,_=fixture();commands=json.loads(files['report.json'])['commands']
        with self.assertRaises(ValueError):p.selections(commands[:1],files)
        commands[1]['arguments'].remove('--exact')
        with self.assertRaises(ValueError):p.selections(commands,files)
if __name__=='__main__':unittest.main()
