"""Actual Windows configuration sharing tests; no live session or SQL grant."""
import copy
import importlib.util
from pathlib import Path
import re
s=importlib.util.spec_from_file_location('session_config_base',Path(__file__).with_name('update-lifetime-spike-proof.py'))
b=importlib.util.module_from_spec(s);s.loader.exec_module(b)
need,decode,integer=b.need,b.decode,b.integer
MODES=()
TESTS=('configuration_pins_need_exact_distinct_bounded_files_and_never_open_sqlite',
       'original_session_pins_deny_windows_config_write_replace_and_release_explicitly',
       'session_config_hardlinks_are_refused_before_custody')
ARGS=['test','-p','winbridge-update','--features','bundled-sqlite','--lib','bootstrap::configs::tests::',
      '--locked','--offline','--','--test-threads=1','--nocapture']

def selections(commands,files):
    need(len(commands)==1,'Exactly one session-configs invocation required')
    c,=commands
    need(c['name']=='session-configs' and c['log']=='session-configs.log' and c['executable']=='cargo'
         and c['arguments']==ARGS and type(c['exitCode']) is int and c['exitCode']==0,'Wrong session-configs selection')
    log=re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]','',files[c['log']].decode('utf-8-sig'))
    need(sorted(re.findall(r'^test ([A-Za-z0-9_:]+) \.\.\.',log,re.M))==sorted('bootstrap::configs::tests::'+n for n in TESTS)
         and re.findall(r'^running (\d+) tests?\s*$',log,re.M)==['3']
         and len(re.findall(r'^test result:',log,re.M))==1
         and re.search(r'^test result: ok\. 3 passed; 0 failed; 0 ignored;',log,re.M),
         'Exact Windows config-sharing tests missing/repeated/failed')

def audit(files,_source,_base):
    need(set(files)=={'report.json','session-configs.log'},'Unexpected session config files')
    commands=decode(files['report.json'])['commands'];selections(commands,files)
    changes=[]
    for value in (False,1):
        c=copy.deepcopy(commands);c[0]['exitCode']=value;changes.append((c,files))
    c=copy.deepcopy(commands);c[0]['arguments'].append('--ignored');changes.append((c,files))
    changes.append((commands+commands,files))
    for raw in (files['session-configs.log']*2,files['session-configs.log'].replace(b'0 ignored',b'1 ignored')):
        changes.append((commands,dict(files,**{'session-configs.log':raw})))
    for c,f in changes:
        try:selections(c,f)
        except (ValueError,KeyError,TypeError):continue
        raise ValueError('Session config reader accepted corrupted selection')
    return dict(passed=True,configurationPinsProved=True,originalWorkerSessionProved=False,
                futureSchemaProved=False,negativeAudits=len(changes))
