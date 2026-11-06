"""Readonly native creation observation; synthetic Start history, no admission grant."""
import copy
import importlib.util
from pathlib import Path
import re

s=importlib.util.spec_from_file_location('creation_os',Path(__file__).with_name('update-lifetime-spike-proof.py'))
old=importlib.util.module_from_spec(s);s.loader.exec_module(old)
need,decode,integer,process=old.need,old.decode,old.integer,old.process
MODES=('keeper-creation',)
TEST='supervisor::keeper_launch::creation::tests::native::only_the_retained_created_child_can_attest_before_sql'
SCOPE='actual retained child/IPC peer/Jobs; synthetic role and Start, no mixed SDK workflow'

def selection(command,log):
    need(command['name']=='keeper-creation' and command['log']=='keeper-creation.log'
         and command['executable']=='cargo' and type(command['exitCode']) is int and command['exitCode']==0
         and command['arguments']==['test','-p','winbridge-update','--features','bundled-sqlite','--lib','--locked','--offline','--','--exact',TEST,'--ignored','--test-threads=1','--nocapture'],
         'Wrong native creation selection')
    summaries=re.findall(r'^test result: ([^\r\n]+)',log,re.M)
    need(len(summaries)==1 and summaries[0].startswith('ok. 1 passed; 0 failed; 0 ignored;')
         and len(re.findall(r'^test '+re.escape(TEST)+r' \.\.\.',log,re.M))==1
         and re.search(r'^running 1 test\s*$',log,re.M),'Native creation did not run exactly once')

def trace(log):
    values=re.findall(r'WINBRIDGE_CREATION_SERVER=(\{[^\r\n]+\})',log)
    need(len(values)==1,'Exactly one real creation server trace required')
    value=decode(values[0])
    need(set(value)=={'keeper','worker','created','rogue','bootstrap','command','ticketSha256'},'Unknown server trace fields')
    return value

def verify(p,source,expected):
    fields={'schemaVersion','kind','platform','passed','build','syntheticRoleHistory','actualBridgeStartProved','mixedSdkWorkflowProved',
            'keeper','worker','created','rogue','client','replies','workerExitCode','createdExited','rogueExited','originalJobEmpty','domainJobEmpty',
            'noUpdaterSql','windowsOpened','networkStarted','runtimeApplied','installedRuntimeApplied'}
    need(set(p)==fields,'Unknown/missing creation proof fields')
    integer(p['schemaVersion'],1,1);integer(p['workerExitCode'],0,0)
    need(p['kind']=='keeper_creation_native_unit_proof' and p['platform']=='windows','Wrong creation proof kind/platform')
    need(all(p[k] is True for k in ('passed','syntheticRoleHistory','createdExited','rogueExited','originalJobEmpty','domainJobEmpty','noUpdaterSql'))
         and all(p[k] is False for k in ('actualBridgeStartProved','mixedSdkWorkflowProved','windowsOpened','networkStarted','runtimeApplied','installedRuntimeApplied')),
         'Unsupported creation scope/effects or unknown owned exits')
    b=p['build']
    need(set(b)=={'version','buildId','sourceCommit','sourceManifestSha256','sourceDirty'}
         and all(type(b[k]) is str and 0<len(b[k])<=128 and not any(ord(c)<32 for c in b[k]) for k in ('version','buildId'))
         and b['sourceCommit']==source['sourceCommit'] and b['sourceManifestSha256']==source['manifestSha256']
         and b['sourceDirty'] is False,'Wrong native clean build')
    identities=[process(p[k]) for k in ('keeper','worker','created','rogue')]
    need(len({x[0] for x in identities})==4 and all(x[2:]==identities[0][2:] for x in identities)
         and all(int(x[1])>int(identities[0][1]) for x in identities[1:]),'Invalid actual creation peer identities')
    need(all(p[k]==expected[k] for k in ('keeper','worker','created','rogue')),'Proof detached from separately captured actual server identities')
    e=expected['bootstrap'];q=expected['command']
    need(e['worker']['process']==p['worker'] and e['keeper']['worker']==p['worker'] and e['keeper']['coordinator']==p['keeper'],
         'Original bootstrap worker/keeper differs from actual server')
    for name in ('preparedAtMs','startupDeadlineAtMs'):integer(e[name],minimum=1)
    need(e['startupDeadlineAtMs']-e['preparedAtMs']==20000,'Original startup budget changed')
    for value in (expected['ticketSha256'],q['envelopeSha256'],q['tokenSha256']):
        need(type(value) is str and re.fullmatch('[0-9a-f]{64}',value),'Invalid original digest')
    need(q==dict(action='attest',sessionId=e['sessionId'],launchId=e['launchId'],envelopeSha256=q['envelopeSha256'],tokenSha256=e['tokenSha256']),
         'Creation request changed original input correlation')
    evidence=dict(sessionId=e['sessionId'],launchId=e['launchId'],ticketSha256=expected['ticketSha256'],
                  envelopeSha256=q['envelopeSha256'],process=p['created'],expiresAtMs=e['startupDeadlineAtMs'],image=e['image'],
                  config=e['updaterConfig'],excludedJob=e['excludedJob'],predecessor=e['predecessor'])
    client=p['client']
    need(set(client)=={'evidence','actualProcess','originObjectCurrent','updaterJournalRead'}
         and client['evidence']==evidence and client['actualProcess']==p['created']
         and client['originObjectCurrent'] is True and client['updaterJournalRead'] is False,'Fresh-side original live object was not verified before SQL')
    rows=p['replies'];need(type(rows) is list and len(rows)==5,'Exactly five actual peer observations required')
    actual={}
    for row in rows:
        need(set(row)=={'peerPid','command','result'},'Unknown peer observation fields')
        integer(row['peerPid'],2**32-1,1)
        key=(row['peerPid'],row['command']['action'])
        need(key not in actual,'Duplicate actual peer observation');actual[key]=row
        need(row['command']==(dict(action='probe') if key[1]=='probe' else q),'Changed peer request')
    need(set(actual)=={(p['worker']['processId'],'probe'),*( (p[k]['processId'],'attest') for k in ('worker','keeper','created','rogue'))},
         'Missing/wrong actual authenticated peer observations')
    need(actual[(p['worker']['processId'],'probe')]['result']==dict(kind='available'),'Actual worker probe unavailable')
    need(actual[(p['created']['processId'],'attest')]['result']==dict(kind='attested',evidence=evidence),'Recorded created child did not receive exact attestation')
    for k in ('worker','keeper','rogue'):
        r=actual[(p[k]['processId'],'attest')]['result']
        need(set(r)=={'kind','message'} and r['kind']=='rejected' and type(r['message']) is str and 0<len(r['message'])<=4096,
             'Worker/keeper/unrecorded sibling must be refused')

def mutations(p):
    changes=[('schemaVersion',True),('workerExitCode',False),('workerExitCode',1),('kind','keeper_runtime_proof'),
             ('syntheticRoleHistory',False),('actualBridgeStartProved',True),('mixedSdkWorkflowProved',True),
             ('passed',False),('createdExited',False),('rogueExited',False),('originalJobEmpty',False),('domainJobEmpty',False),
             ('noUpdaterSql',False),('windowsOpened',True),('networkStarted',True),('runtimeApplied',True),('installedRuntimeApplied',True),
             ('build/sourceDirty',True),('build/sourceCommit','0'*40),('created/birth','0'),
             ('client/originObjectCurrent',False),('client/updaterJournalRead',True),('client/evidence/ticketSha256','0'*64),
             ('client/evidence/envelopeSha256','0'*64),('client/evidence/expiresAtMs',1),('client/actualProcess/processId',1)]
    for path,value in changes:
        bad=copy.deepcopy(p);parts=path.split('/');node=bad
        for part in parts[:-1]:node=node[part]
        need(node[parts[-1]]!=value or type(node[parts[-1]]) is not type(value),'No-op negative '+path)
        node[parts[-1]]=value;yield path,bad
    for name,rows in (('missing-peer',p['replies'][:-1]),('duplicate-peer',p['replies']+[p['replies'][0]])):
        bad=copy.deepcopy(p);bad['replies']=copy.deepcopy(rows);yield name,bad
    bad=copy.deepcopy(p)
    for row in bad['replies']:
        if row['peerPid']==p['rogue']['processId']:row['result']=dict(kind='available')
    yield 'same-parent-rogue-allowed',bad
    bad=copy.deepcopy(p);bad['created']['processId']+=10000
    bad['client']['actualProcess']=copy.deepcopy(bad['created']);bad['client']['evidence']['process']=copy.deepcopy(bad['created'])
    yield 'correlated-process-rebinding',bad

def audit(files,source,_base):
    need(set(files)=={'report.json','keeper-creation.log','keeper-creation-proof.json'},'Unexpected creation evidence files')
    expected=trace(files['keeper-creation.log'].decode('utf-8-sig'))
    p=decode(files['keeper-creation-proof.json']);verify(p,source,expected)
    count=0
    for name,bad in mutations(p):
        try:verify(bad,source,expected)
        except (ValueError,TypeError,KeyError):count+=1;continue
        raise ValueError('Native creation reader accepted '+name)
    return dict(passed=True,scope=SCOPE,negativeAudits=count,originalCreationObservationProved=True,
                productionBridgeStartProved=False,freshSdk26AdmissionProved=False,mixedSdkWorkflowProved=False)
