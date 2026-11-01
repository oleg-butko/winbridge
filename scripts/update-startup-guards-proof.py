"""Exact current-file validation only; never process/owner or live startup proof."""
import importlib.util,re
from pathlib import Path
s=importlib.util.spec_from_file_location('guards_base',Path(__file__).with_name('update-lifetime-spike-proof.py'))
b=importlib.util.module_from_spec(s);s.loader.exec_module(b)
need,decode,integer=b.need,b.decode,b.integer
MODES=()
TEST='supervisor::tests::coherent_startup_snapshot_keeps_current_file_checks_and_rejects_mixed_scope'
def clean(raw):return re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]','',raw.decode('utf-8-sig'))
def selections(commands,files):
    need(len(commands)==2,'Exactly updater build and one guard test required')
    required=[('startup-guards-build',['build','-p','winbridge-update','--features','bundled-sqlite','--bin','winbridge-update','--locked','--offline']),('startup-guards',['test','-p','winbridge-update','--features','bundled-sqlite','--lib','--locked','--offline','--','--exact',TEST,'--test-threads=1','--nocapture'])]
    for c,(name,args) in zip(commands,required):
        need(c['name']==name and c['executable']=='cargo' and c['arguments']==args and c['log']==name+'.log' and type(c['exitCode'])is int and c['exitCode']==0,'Wrong build/test selection')
    log=clean(files['startup-guards.log'])
    need(len(re.findall(r'^test '+re.escape(TEST)+r' \.\.\.',log,re.M))==1 and len(re.findall(r'^running 1 test\s*$',log,re.M))==1 and len(re.findall(r'^test result:',log,re.M))==1 and 'test result: ok. 1 passed; 0 failed; 0 ignored;' in log,'Guard test missing/failed/repeated')
def audit(files,source,_base):
    need(set(files)=={'report.json','startup-guards-build.log','startup-guards.log'},'Unexpected guard files')
    selections(decode(files['report.json'])['commands'],files)
    marker='WinBridge startup guard build '
    rows=[decode(line.split(marker,1)[1].encode())for line in clean(files['startup-guards.log']).splitlines()if marker in line]
    need(len(rows)==1,'Compiled test identity missing/repeated')
    build=rows[0]
    need(build['sourceDirty']is False and build['sourceCommit']==source['sourceCommit'] and build['sourceManifestSha256']==source['manifestSha256'],'Guard build identity differs')
    return dict(passed=True,compiledBuild=build,startupFileGuardsProved=True,liveStartupProved=False,physicalGrantCreated=False)
