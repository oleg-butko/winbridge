"""Data-only headless proof checks. These fixtures do not prove Windows execution."""
import copy
import importlib.util
import json
from pathlib import Path, PureWindowsPath
import unittest

spec = importlib.util.spec_from_file_location('headless', Path(__file__).with_name('update-two-generations-proof.py'))
p = importlib.util.module_from_spec(spec); spec.loader.exec_module(p)


def encoded(value):
    return json.dumps(value, separators=(',', ':')).encode()


def fixture():
    uid = lambda n: '00000000-0000-4000-8000-'+str(n).zfill(12)
    runtime = PureWindowsPath('K:/_proj-26/winbridge/runtime-test-204')
    worker = dict(processId=111,birth='1000',hostId='a'*64,sessionId=1)
    supervisor = dict(worker,processId=112,birth='2000')
    source = dict(sourceCommit='b'*40,manifestSha256='c'*64)
    original = dict(path=str(runtime/'winbridge-desktop.exe'),bytes=100,sha256='d'*64,fileIdentity='1:2:3',querySupported=True)
    state = dict(path=str(runtime/'winbridge-desktop-state.local.json'),bytes=80,sha256='e'*64,fileIdentity='1:2:4',querySupported=False)
    request = dict(source=dict(sourceCommit='f'*40))
    root = dict(updateId=uid(1),revision=10,phase='candidate_verified',request=request)
    prepared = dict(desktopSupervisorVersion=1,launchId=uid(2),requestId=uid(3),phase='headless',driverActive=False,exitCustodyHeld=False,outbox=None,error=None)
    h = dict(schemaVersion=1,kind='main33_original_headless_preparation',passed=True,automaticReopen=False,
        noGuiSaveOrExit=True,rootBefore=root,rootAfter=copy.deepcopy(root),worker=dict(process=worker,build=source.copy()),
        supervisor=supervisor,launchId=uid(2),ownerId=uid(4),ownerEpoch=2,prepared=prepared,
        duplicate=copy.deepcopy(prepared),registrationError=33,rejectedGuiStart='Original headless disposition already selected',
        runtimeDirectory=str(runtime),stateFile=state,launchLeaseIdentity='1:2:5',blockedLaunches=[])
    h['worker']['build'] = dict(sourceCommit=source['sourceCommit'],sourceManifestSha256=source['manifestSha256'])
    h['rejectedGuiReply'] = dict(desktopSupervisorVersion=1, launchId=uid(2),requestId=uid(99),
        phase='indeterminate',outbox=None,driverActive=False,exitCustodyHeld=False,error=h['rejectedGuiStart'])
    h['afterRejectedGuiStart'] = copy.deepcopy(prepared)
    files = {}
    for n,(name,args) in enumerate((('headless-blocked-foreground',[]),('headless-blocked-background',['--background']))):
        identity = dict(processId=211+n,creationTime=3100+n,hostId='a'*64,sessionId=1,jobName='WinBridge-desktop-fixture-111-'+uid(10+n))
        stderr = 'WinBridge interface could not register its runtime: lock occupied; stopped before opening state or UI.'
        h['blockedLaunches'].append(dict(name=name,arguments=args,identity=identity.copy(),exitCode=3,ownedJobEmpty=True,stderr=stderr))
        record = dict(identity=identity,pid=identity['processId'],jobName=identity['jobName'],image=original.copy(),
            command=dict(executable=str(runtime/'winbridge-desktop.exe'),workingDirectory=str(runtime),arguments=args,timeoutMs=120000))
        files['None-'+name+'-process.json'] = encoded(record)
        files['None-'+name+'-stderr.log'] = stderr.encode()
    case = dict(activationKeeper=dict(first=dict(binding=dict(updateId=uid(1),launchId=uid(2),coordinator=supervisor))),
        beforeReplacement=dict(shutdown=dict(delivery=dict(receipt=dict(process=worker.copy(),updaterOwnerId=uid(4),updaterEpoch=2)))),
        activationFinalization=dict(updaterAfter=[None,dict(request=copy.deepcopy(request))]),
        replacement=dict(record=dict(batch=dict(files=[None,None,dict(spec=dict(old=original))]))))
    proof = dict(headless=h,cases=[case])
    files['None-headless-cutover.json'] = encoded(h)
    return proof,source,dict(runtimeDirectory=str(runtime)),files


class Headless(unittest.TestCase):
    def test_original_headless_mode_binds_worker_gate_and_two_real_launch_records(self):
        values = fixture()
        self.assertEqual(p.profile_schemas('worker19-updater27-headless'),(19,27))
        self.assertEqual(p.verify_headless(*values),values[0]['headless'])
        for name in ('worker19-updater27','worker19-updater28-headless'):
            with self.assertRaises(ValueError): p.profile_schemas(name)

    def test_gui_receipts_foreign_scope_and_unrelated_launch_failures_are_refused(self):
        mutations = (
            lambda h: h.update(noGuiSaveOrExit=False),
            lambda h: h['prepared'].update(outbox={}),
            lambda h: h['prepared'].update(phase='exited'),
            lambda h: h['worker']['process'].update(birth='foreign'),
            lambda h: h['duplicate'].update(requestId='00000000-0000-4000-8000-000000000099'),
            lambda h: h.update(registrationError=True),
            lambda h: h['rejectedGuiReply'].update(error=None),
            lambda h: h['rejectedGuiReply'].update(outbox={}),
            lambda h: h['rejectedGuiReply'].update(requestId=h['prepared']['requestId']),
            lambda h: h['afterRejectedGuiStart'].update(phase='saved'),
            lambda h: h['stateFile'].update(path='K:/outside/state.json'),
            lambda h: h['blockedLaunches'][0].update(ownedJobEmpty=False),
            lambda h: h['blockedLaunches'][0].update(stderr='Unrelated crash'),
            lambda h: h['blockedLaunches'][0]['identity'].update(sessionId=True),
        )
        for index,mutate in enumerate(mutations):
            proof,source,reservation,files = fixture(); mutate(proof['headless'])
            files['None-headless-cutover.json'] = encoded(proof['headless'])
            with self.subTest(index=index), self.assertRaises(ValueError):
                p.verify_headless(proof,source,reservation,files)
        for key in ('None-headless-blocked-foreground-process.json','None-headless-blocked-background-stderr.log'):
            proof,source,reservation,files = fixture(); del files[key]
            with self.assertRaises(KeyError): p.verify_headless(proof,source,reservation,files)

    def test_headless_archive_does_not_require_GUI_logs_but_preserves_original_state_and_lease(self):
        proof,source,reservation,files = fixture()
        files['main33-runtime-retirement.json'] = encoded(dict(schemaVersion=1,dataOnly=True))
        names = ['winbridge-worker.exe','winbridge-fixture.exe','winbridge-desktop.exe','winbridge-update.exe',
            'winbridge-worker.local.json','winbridge-update.local.json','winbridge-desktop.local.json',
            'winbridge-installed-set.json','winbridge-desktop-state.local.json','update','update-state','winbridge-activation-runtime.json']
        state = proof['headless']['stateFile']; entries = [dict(name=n) for n in names]
        for entry in entries:
            if entry['name']=='winbridge-desktop-state.local.json':
                entry['snapshot']=[dict(path='',directory=False,identity=state['fileIdentity'],bytes=state['bytes'],sha256=state['sha256'])]
            if entry['name']=='update-state':
                entry['snapshot']=[dict(path='desktop-launch.lock',directory=False,identity=proof['headless']['launchLeaseIdentity'],bytes=0)]
        plan=dict(schemaVersion=1,kind='winbridge_test_runtime_archive',binding=reservation,markerSha256='f'*64,
            archiveDirectory='K:/fixture/archive',runtimeIdentity='1:2:9',entries=entries,
            retirementProofSha256=p.f.hashlib.sha256(files['main33-runtime-retirement.json']).hexdigest())
        files['main33-runtime-archive-plan.json']=encoded(plan)
        digest=p.f.hashlib.sha256(files['main33-runtime-archive-plan.json']).hexdigest()
        files['main33-runtime-archive-complete.json']=encoded(dict(schemaVersion=1,passed=True,oldPathsNotRewritten=True,planSha256=digest,entries=12))
        report=dict(runtimeArchive=dict(directory=plan['archiveDirectory'],planSha256=digest,entries=12),activationReservation=reservation,activationMarkerSha256='f'*64)
        p.verify_archive(report,files,profile='worker19-updater27-headless')
        with self.assertRaises((KeyError,ValueError)):
            p.verify_archive(report,files,profile='worker19-updater27-desktop')


if __name__=='__main__': unittest.main()
