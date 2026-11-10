"""Explicit parent5 prefix audit. It never treats live-prefix data as cold custody."""
import copy
import importlib.util
from pathlib import Path

spec=importlib.util.spec_from_file_location('original_parent5_two',Path(__file__).with_name('update-two-generations-proof.py'))
two=importlib.util.module_from_spec(spec);spec.loader.exec_module(two)
need=two.need
KIND='original_session_parent5_native_proof'
ADMITTED_KIND='original_session_admitted_parent5_native_proof'
PRE_SQL_KIND='original_session_pre_sql_parent5_native_proof'
ADMITTED_PRE_SQL_KIND='original_session_admitted_pre_sql_parent5_native_proof'

def normalized(proof,*,expected_kind=KIND):
    need(expected_kind in (KIND,ADMITTED_KIND,PRE_SQL_KIND,ADMITTED_PRE_SQL_KIND)
         and proof['kind']==expected_kind,'Only the explicit original parent5 namespace may use the live prefix')
    case,=proof['cases'];raw=case['prefixBeforeMigration']
    need('runtimeReplacement'in raw and 'replacement'not in raw and 'beforeReplacement'not in raw,
         'Expected the actual pre-migration native layout, not a relabelled cold proof')
    result=copy.deepcopy(proof);first=copy.deepcopy(raw)
    first['replacement']=first.pop('runtimeReplacement')
    # Layout projection only: all values are original native records. No cold
    # view, exit observation, owner claim or physical custody is synthesized.
    first['beforeReplacement']={'shutdown':copy.deepcopy(raw['shutdown'])}
    result['cases']=[first]
    return result

def verify(*args):
    return _verify(*args,expected_kind=KIND)


def verify_admitted(*args):
    return _verify(*args,expected_kind=ADMITTED_KIND)


def _verify(proof,source,baseline,target,reservation,files,retirement,marker_sha,*,expected_kind):
    view=normalized(proof,expected_kind=expected_kind)
    need(view['secondTarget']==target and len({p['sourceCommit']for p in (source,baseline,target)})==3
         and len({p['manifestSha256']for p in (source,baseline,target)})==3,'Three distinct clean source pins required')
    first,=view['cases'];second=first['secondWorkflow'];k=two.k
    command1=k.verify_parent5_live_prefix(view,source,baseline,reservation,generation=k.Generation.FIRST,kind=expected_kind)
    command2=k.verify_parent5_live_prefix(view,source,target,reservation,generation=k.Generation.SECOND,kind=expected_kind)
    need(command1!=command2,'Two generations reused finalization')
    need([part['activationKeeper']['selection']['selected']['ownerEpoch']for part in (first,second)]==[2,5],
         'The prefix did not produce a genuine selected keeper5')
    sessions=[part['activationController']['record']['state']['receipt']['session']['sessionId']for part in (first,second)]
    need(len(set(sessions))==2,'Two workers reused a controller session')
    binding=first['activationKeeper']['first']['binding'];uid=second['activationKeeper']['first']['binding']['updateId']
    two.bootstrap.verify_creation(first,baseline,target,second['bootstrap'],before_key='beforeEffects',keeper_alive_key='originalKeeperAliveAtHandoff')
    report=second['bootstrap']['report'];session=report['phases'][0]['data'].get('originalSession')
    need(session is not None,'SDK25 original session probe missing from legacy setup')
    two.bootstrap.original_session.audit(session,report['worker'],report['generation'],report['context'],report['request'])
    helper=two.helper.verify(second,target,reservation,files)
    need('activationBootstrap'not in first and 'stopped'not in second['bootstrap']
         and 'remainingNativeAdmissionAndReaderChecks'not in second,'An incomplete legacy Stop cannot supply parent5')
    image=first['activationFinalization']['record']['state']['receipt']['compatibility']['identity']['image']
    pipeline=two.pipeline.verify(second,binding,image['sha256'],baseline,target,reservation,files)
    history=two.history.verify_parent5(first,second,baseline,target,files,producer=source)
    queue=two.queue.verify(second,binding,first['activationKeeper']['infoAfter']['build'],reservation['runtimeDirectory'],
        str(two.f.windows_path(reservation['runDirectory'])/'None'/'bootstrap-fixture'),files['None-main33-queue-runs.log'])
    sentinel=two.sentinel.verify_parent5(first,second,reservation,marker_sha,retirement,files)
    for part,scope,executor in ((first,None,source),(second,uid,target)):
        prefix='None-' if scope is None else 'None-generation-'+scope+'-'
        for name in ('activation-state-before_release.json','activation-state-after_release.json','activation-writer-before-send.json'):
            two.pipeline.read_json(files,prefix+name)
        two.f.service.verify_native_barriers(files,part['activationWriter'],executor,scope=scope)
    refusal=two.pipeline.read_json(files,'main33-production-refusal-proof.json')
    production=two.verify_production_refusal(refusal,source,target,two.f.windows_path(reservation['runDirectory']).parent,{binding['updateId'],uid})
    return dict(kind='original_parent5_prefix_audit',selectedEpochs=[2,5],finalOwnerPreserved=True,
        pipeline=pipeline,history=history,queue=queue,sentinel=sentinel,helper=helper,production=production,
        finalizationCommandIds=[command1,command2],coldFinalizationClaimed=False,fullMain33=False,publicInstallEnabled=False)

def audit(*args):
    return _audit(*args,expected_kind=KIND)


def audit_admitted(*args):
    return _audit(*args,expected_kind=ADMITTED_KIND)

def audit_pre_sql(*args, admitted):
    return _audit(*args,expected_kind=ADMITTED_PRE_SQL_KIND if admitted else PRE_SQL_KIND)


def _audit(*args,expected_kind):
    result=_verify(*args,expected_kind=expected_kind);proof=args[0]
    changes=[
        ('activationKeeper/first/workerAlive',False),('activationKeeper/first/writerClosed',False),
        ('activationKeeper/actualNewOwnerAcquired',False),('activationFinalization/releaseCommandCount',2),
        ('secondWorkflow/activationKeeper/actualNewOwnerAcquired',True),
        ('secondWorkflow/activationKeeper/ownerProbe/newOwnerClaimed',True),
        ('secondWorkflow/activationKeeper/ownerProbe/metadataIsAuthority',True),
        ('secondWorkflow/activationKeeper/ownerProbe/after/ownerEpoch',6),
        ('secondWorkflow/activationKeeper/ownerProbe/ownerIdAfter','foreign-owner'),
        ('secondWorkflow/activationKeeper/ownerProbe/lockIdentity',''),
        ('secondWorkflow/activationKeeper/first/originalCustodyHeld',False),
        ('secondWorkflow/activationKeeper/second/workerAlive',False),
        ('secondWorkflow/activationFinalization/releaseCommandCount',2),
        ('secondWorkflow/activationFinalization/taskEffect','ACTIVE\nACTIVE\n'),
        ('secondWorkflow/activationWriter/oldCachedAuthorityRefused',False),
        ('secondWorkflow/activationWriter/actualProcessInJob',False),
        ('secondWorkflow/previousKeeperExit/readersFinished',False),
        ('secondWorkflow/previousWorkerExited',False),('secondWorkflow/oldAuthorityRefused',False),
        ('secondWorkflow/workerAuthorityAfter/epoch',0),('secondWorkflow/secondUpdaterWorkflowProved',False),
        ('secondWorkflow/bootstrap/originalKeeperAliveAtHandoff',False),
        ('secondWorkflow/previousRetirement/beforeSecondWorkerCreated',False),
        ('secondWorkflow/sentinelRetirement/readersFinished',False),
        ('secondWorkflow/sentinelRetirement/survived/ownJobMembership',False),
    ]
    for path,value in changes:
        bad=copy.deepcopy(proof);node=bad['cases'][0]['prefixBeforeMigration'];parts=path.split('/')
        for key in parts[:-1]:node=node[key]
        need(two.f.canonical(node[parts[-1]])!=two.f.canonical(value),'No-op prefix audit: '+path)
        node[parts[-1]]=value
        try:_verify(bad,*args[1:],expected_kind=expected_kind)
        except (ValueError,KeyError,TypeError,IndexError):pass
        else:raise ValueError('Parent5 prefix accepted mutation '+path)
    result['negativeAudits']=len(changes)
    return result
