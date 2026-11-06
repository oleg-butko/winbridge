"""Actual stateless query/inspector only. No admission or future-schema grant."""
import copy
import hashlib
import importlib.util
from pathlib import Path
import re

s=importlib.util.spec_from_file_location('bootstrap_support_base',Path(__file__).with_name('update-lifetime-spike-proof.py'))
b=importlib.util.module_from_spec(s);s.loader.exec_module(b)
need,decode,integer=b.need,b.decode,b.integer
MODES=()
MODEL_TESTS=(
    'bootstrap_report_binds_exact_image_descriptor_process_and_nonzero_contracts',
    'future_bridge_claim_cannot_bypass_same_schema_or_required_contracts',
    'marker_absent_image_is_never_executed_and_wrong_role_is_refused',
    'support_json_rejects_unknown_duplicate_and_wrongly_typed_fields',
)
CLI_TESTS=('actual_bootstrap_query_never_loads_config_or_creates_state',
           'extra_query_arguments_fail_before_config_or_any_file_effect')
BUILD=['build','-p','winbridge-update','--features','bundled-sqlite','--bin','winbridge-update','--locked','--offline']
MODEL=['test','-p','winbridge-update','--features','bundled-sqlite','--lib','bootstrap_support::tests::','--locked','--offline','--','--test-threads=1','--nocapture']
CLI=['test','-p','winbridge-update','--features','bundled-sqlite','--test','bootstrap_support_cli','--locked','--offline','--','--test-threads=1','--nocapture']

def clean(raw):return re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]','',raw.decode('utf-8-sig'))

def selections(commands,files):
    need(len(commands)==3,'Exactly one bootstrap build/model/CLI invocation required')
    for c,(name,args,names) in zip(commands,[('bootstrap-support-build',BUILD,()),
            ('bootstrap-support-model',MODEL,tuple('bootstrap_support::tests::'+n for n in MODEL_TESTS)),
            ('bootstrap-support-cli',CLI,CLI_TESTS)]):
        need(c['name']==name and c['arguments']==args and c['executable']=='cargo'
             and c['log']==name+'.log' and type(c['exitCode']) is int and c['exitCode']==0,'Wrong bootstrap support selection')
        if names:
            log=clean(files[c['log']])
            actual=re.findall(r'^test ([A-Za-z0-9_:]+) \.\.\.',log,re.M)
            need(sorted(actual)==sorted(names) and re.findall(r'^running (\d+) tests?\s*$',log,re.M)==[str(len(names))]
                 and len(re.findall(r'^test result:',log,re.M))==1
                 and re.search(r'^test result: ok\. '+str(len(names))+r' passed; 0 failed; 0 ignored;',log,re.M),
                 'Missing/repeated/failed bootstrap support test')

def verify(t,source,updater_schema):
    need(set(t)=={'schemaVersion','createdQueryPid','queryExitCode','query','inspection','cwdEntries','imageEntries'},'Unknown query trace fields')
    integer(t['schemaVersion'],1,1);integer(t['queryExitCode'],0,0)
    integer(t['createdQueryPid'],2**32-1,1);integer(t['cwdEntries'],0,0);integer(t['imageEntries'],1,1)
    inspection=t['inspection']
    need(set(inspection)=={'schemaVersion','kind','image','support','readOnly','cleanupVerified','journalBound'}
         and type(inspection['schemaVersion'])is int and inspection['schemaVersion']==1
         and inspection['kind']=='updater_bootstrap_support_inspection'
         and inspection['readOnly']is True and inspection['cleanupVerified']is True and inspection['journalBound']is False,
         'Inspector is not readonly/clean or acquired a journal grant')
    stamps=[]
    for q in (t['query'],inspection['support']):
        need(set(q)=={'schemaVersion','kind','queryContract','descriptor','process','buildFlavor','updaterJournalSchema',
                     'keeperLaunchContract','sameSchemaBootstrapContract','futureSchemaBridgeContract'},'Unknown support fields')
        for key,expected in [('schemaVersion',1),('queryContract',1),('updaterJournalSchema',updater_schema),
                             ('keeperLaunchContract',2),('sameSchemaBootstrapContract',1)]:integer(q[key],expected,expected)
        need(q['kind']=='winbridge_updater_bootstrap_support' and q['buildFlavor']=='standard'
             and q['futureSchemaBridgeContract']is None,'Wrong bootstrap contracts/flavor or future claim')
        d=q['descriptor'];build=d['build']
        need(set(d)=={'schemaVersion','kind','queryContract','role','targetOs','targetArch','build'}
             and type(d['schemaVersion'])is int and d['schemaVersion']==1
             and type(d['queryContract'])is int and d['queryContract']==1
             and d['kind']=='winbridge_artifact' and d['role']=='updater' and d['targetOs']=='windows' and d['targetArch']=='x86_64',
             'Foreign descriptor')
        need(set(build)=={'version','buildId','sourceCommit','sourceManifestSha256','sourceDirty'}
             and build['sourceDirty']is False and build['sourceCommit']==source['sourceCommit']
             and build['sourceManifestSha256']==source['manifestSha256']
             and all(type(build[k])is str and 0<len(build[k])<=128 for k in ('version','buildId')),'Unpinned query build')
        stamps.append(b.process(q['process']))
    need(t['query']['descriptor']==inspection['support']['descriptor']
         and t['query']['process']['processId']==t['createdQueryPid']
         and stamps[0]!=stamps[1] and stamps[0][2:]==stamps[1][2:],'Query PID/build not bound or probe was reused')
    image=inspection['image']
    need(set(image)=={'path','sha256','bytes','fileIdentity','querySupported'}
         and type(image['path'])is str and image['path'].lower().endswith('winbridge-update.exe')
         and type(image['sha256'])is str and re.fullmatch('[0-9a-f]{64}',image['sha256'])
         and type(image['fileIdentity'])is str and bool(image['fileIdentity']) and image['querySupported']is True,'Invalid pinned query image')
    integer(image['bytes'],256*1024**2,1)

def audit(files,source,_base,*,updater_schema):
    need(set(files)=={'report.json','bootstrap-support-build.log','bootstrap-support-model.log','bootstrap-support-cli.log'},'Unexpected bootstrap query files')
    selections(decode(files['report.json'])['commands'],files)
    marker='WinBridge bootstrap support trace '
    rows=[line.split(marker,1)[1] for line in clean(files['bootstrap-support-cli.log']).splitlines() if marker in line]
    need(len(rows)==1,'Actual query trace missing/repeated')
    t=decode(rows[0]);verify(t,source,updater_schema)
    changes=[('schemaVersion',True),('createdQueryPid',0),('queryExitCode',True),('queryExitCode',1),('cwdEntries',1),('imageEntries',2),
             ('inspection/readOnly',False),('inspection/cleanupVerified',False),('inspection/journalBound',True),
             ('query/queryContract',2),('query/buildFlavor','validation'),('query/futureSchemaBridgeContract',1),
             ('query/updaterJournalSchema',updater_schema+1),('query/keeperLaunchContract',1),('query/sameSchemaBootstrapContract',None),
             ('query/descriptor/role','worker'),('query/descriptor/build/sourceDirty',True),('query/descriptor/build/sourceCommit','0'*40),
             ('query/process/birth','0'),('inspection/support/process/hostId','0'*64),('inspection/image/bytes',True),
             ('inspection/image/querySupported',False),('inspection/image/sha256','bad')]
    for path,value in changes:
        bad=copy.deepcopy(t);n=bad;parts=path.split('/')
        for part in parts[:-1]:n=n[part]
        need(type(n[parts[-1]])!=type(value) or n[parts[-1]]!=value,'No-op query mutation')
        n[parts[-1]]=value
        try:verify(bad,source,updater_schema)
        except (ValueError,KeyError,TypeError):continue
        raise ValueError('Bootstrap query accepted mutation '+path)
    return dict(passed=True,bootstrapQueryProved=True,futureSchemaBridgeProved=False,bootstrapAdmissionProved=False,
                compiledBuild=t['query']['descriptor']['build'],negativeAudits=len(changes),
                queryTraceSha256=hashlib.sha256(rows[0].encode()).hexdigest())
