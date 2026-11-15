"""Main33 admission boundaries; completed Main32 never supplies a second cycle."""
import importlib.util
import copy
from pathlib import Path
import unittest


def load(name, file):
    spec = importlib.util.spec_from_file_location(name, Path(__file__).with_name(file))
    module = importlib.util.module_from_spec(spec); spec.loader.exec_module(module)
    return module


p = load('two_generations_reader', 'update-two-generations-proof.py')
base = load('main32_fixture', 'test-update-activation-bootstrap-proof.py')
fixtures = load('main33_fixture', 'update-native-test-fixtures.py')


class Admission(unittest.TestCase):
    def test_compiler_mirror_requires_its_role_target_manifest_and_complete_verification(self):
        values = list(fixtures.two_generations())
        second = values[0]['cases'][0]['secondWorkflow']
        report, raw = second['helperPreparation'], values[5]
        root = r'K:\_proj-26\winbridge\cache\validation-v1'
        report['compilerCacheDirectory'] = root
        report['compilerSourceMirror'] = dict(source=root+r'\workspaces\runtime\source',
            sourceManifestSha256=values[3]['manifestSha256'], sourceVerifiedBefore=True,
            sourceVerifiedAfter=True, copiedFiles=1, reusedFiles=100)
        report['command']['workingDirectory'] = report['compilerSourceMirror']['source']
        report['command']['arguments'][-1] = root+r'\targets\runtime'
        command = {key:report['command'][key] for key in ('executable','arguments','workingDirectory','timeoutMs')}
        digest = p.f.hashlib.sha256(p.f.json.dumps(command,ensure_ascii=False,separators=(',',':')).encode()).hexdigest()
        report['commandSha256'] = report['cleanup']['commandSha256'] = digest
        for name in p.helper.FILES[1:4]:
            receipt = p.pipeline.read_json(raw, name)
            receipt['commandSha256'] = digest
            if 'command' in receipt:
                receipt['command'] = report['command']
            raw[name] = fixtures.encoded(receipt)
        def publish():
            raw[p.helper.FILES[0]] = fixtures.encoded(report)
        publish()
        p.helper.verify(second,values[3],values[4],raw)
        for key, bad in (('sourceVerifiedAfter',False),('sourceVerifiedBefore',False),
                         ('sourceManifestSha256','0'*64),('copiedFiles',True),('reusedFiles',-1),
                         ('source',root+r'\workspaces\tests\source')):
            previous = report['compilerSourceMirror'][key]
            report['compilerSourceMirror'][key] = bad
            publish()
            with self.subTest(key=key), self.assertRaises(ValueError):
                p.helper.verify(second,values[3],values[4],raw)
            report['compilerSourceMirror'][key] = previous

    def test_archive_plan_binds_the_actual_retirement_bytes_and_completion(self):
        values = fixtures.two_generations(); files = dict(values[5]); retirement = values[6]
        files['main33-runtime-retirement.json'] = fixtures.encoded(retirement)
        names = ['winbridge-worker.exe','winbridge-fixture.exe','winbridge-desktop.exe','winbridge-update.exe',
            'winbridge-worker.local.json','winbridge-update.local.json','winbridge-installed-set.json','update','update-state','winbridge-activation-runtime.json']
        plan = dict(schemaVersion=1,kind='winbridge_test_runtime_archive',binding=values[4],markerSha256=values[7],
            archiveDirectory=r'K:\fixture\archive',runtimeIdentity='1:2:3',entries=[dict(name=n) for n in names],
            retirementProofSha256=p.f.hashlib.sha256(files['main33-runtime-retirement.json']).hexdigest())
        files['main33-runtime-archive-plan.json'] = fixtures.encoded(plan)
        digest = p.f.hashlib.sha256(files['main33-runtime-archive-plan.json']).hexdigest()
        report = dict(runtimeArchive=dict(directory=plan['archiveDirectory'],planSha256=digest,entries=10),
                      activationReservation=values[4],activationMarkerSha256=values[7])
        complete = dict(schemaVersion=1,passed=True,oldPathsNotRewritten=True,planSha256=digest,entries=10)
        files['main33-runtime-archive-complete.json'] = fixtures.encoded(complete)
        self.assertEqual(p.verify_archive(report,files),retirement)
        for key,value in (('passed',False),('entries',True),('planSha256','0'*64),('oldPathsNotRewritten',False)):
            bad = dict(files,**{'main33-runtime-archive-complete.json':fixtures.encoded(dict(complete,**{key:value}))})
            with self.subTest(key=key), self.assertRaises(ValueError):
                p.verify_archive(report,bad)
        for key,value in (('binding',{}),('retirementProofSha256','0'*64),('entries',plan['entries'][:-1]),('runtimeIdentity','unknown')):
            changed = dict(plan,**{key:value}); bad = dict(files,**{'main33-runtime-archive-plan.json':fixtures.encoded(changed)})
            sha = p.f.hashlib.sha256(bad['main33-runtime-archive-plan.json']).hexdigest()
            claimed = copy.deepcopy(report); claimed['runtimeArchive']['planSha256'] = sha
            bad['main33-runtime-archive-complete.json'] = fixtures.encoded(dict(complete,planSha256=sha))
            with self.subTest(key=key), self.assertRaises(ValueError):
                p.verify_archive(claimed,bad)

    def test_both_resident_generations_need_real_controller_activity(self):
        values = fixtures.two_generations(); proof = values[0]; first = proof['cases'][0]
        rows = []
        for case in (first,first['secondWorkflow']):
            for key in ('first','second'):
                frame = case['activationResident'][key]['activationResident']['observation']['result']['frame']
                rows.append(dict(event='worker_connected',sessionId=frame['sessionId'],generation=frame['providerGeneration']))
        p.verify_resident_activity(rows,proof)
        for generation in {row['generation'] for row in rows}:
            with self.assertRaises(ValueError):
                p.verify_resident_activity([row for row in rows if row['generation'] != generation],proof)
        with self.assertRaisesRegex(ValueError,'must not reuse a controller session'):
            p.verify(*fixtures.two_generations(reuse_session=True))

    def test_entire_coherent_graph_without_mocks_and_all_corruption_audits(self):
        values = list(fixtures.two_generations())
        # Real ready manifests also include optional build diagnostics. An audit
        # must require its 54 factual inputs, not every unrelated log file.
        values[5]['optional-build-diagnostics.log'] = b'optional diagnostic\n'
        result = p.audit(*values)
        self.assertTrue(result['fullMain33'])
        self.assertEqual(result['negativeAudits'],102)
        self.assertEqual(len(set(result['finalizationCommandIds'])),2)
        self.assertTrue(result['production']['legacyFallbackRefused'])
        self.assertFalse(result['production']['productionAdmissionPassed'])
        self.assertFalse(result['installedRuntimeApplied'])

    def test_duplicate_barrier_fields_and_coherently_rebound_shutdown_refused(self):
        values = list(fixtures.two_generations())
        name = 'None-activation-state-before_release.json'
        values[5][name] = b'{"schemaVersion":1,'+values[5][name][1:]
        with self.assertRaises(ValueError):
            p.verify(*values)
        # Rebind all marker copies consistently to A or B. Both are wrong:
        # these barriers belong to the fresh C coordinator, with baseline B.
        for pin_index in (1,2):
            values = list(fixtures.two_generations())
            scope=values[0]['cases'][0]['secondWorkflow']['root']['updateId']
            for name in ('activation-state-before_release.json','activation-state-after_release.json','activation-writer-before-send.json'):
                path='None-generation-'+scope+'-'+name
                marker=p.pipeline.read_json(values[5],path)
                marker['build'].update(sourceCommit=values[pin_index]['sourceCommit'],sourceManifestSha256=values[pin_index]['manifestSha256'])
                values[5][path]=fixtures.encoded(marker)
            with self.subTest(pin_index=pin_index),self.assertRaises(ValueError):
                p.verify(*values)
        values = list(fixtures.two_generations()); second = values[0]['cases'][0]['secondWorkflow']
        second['beforeReplacement']['root']['request']['source'] = values[2]
        with self.assertRaises(ValueError):
            p.verify(*values)

    def test_coherent_helper_failures_cannot_be_hidden_by_rebinding_reports(self):
        for failure in ('old_helper','unknown_exit','occupied_job','readers_pending','command_scope','output_changed'):
            values = list(fixtures.two_generations()); second=values[0]['cases'][0]['secondWorkflow']
            report=second['helperPreparation']; raw=values[5]
            if failure=='old_helper':
                for build in (report['descriptor']['build'],second['bootstrap']['reservation']['intent']['updaterBuild']):
                    build.update(sourceCommit=values[2]['sourceCommit'],sourceManifestSha256=values[2]['manifestSha256'])
            if failure in ('unknown_exit','occupied_job','readers_pending'):
                key={'unknown_exit':'processExited','occupied_job':'jobEmpty','readers_pending':'readersJoined'}[failure]
                report['cleanup'][key]=False
                raw['None-helper-preparation-exited.json']=fixtures.encoded(report['cleanup'])
            if failure=='command_scope':
                started=p.pipeline.read_json(raw,'None-helper-preparation-started.json')
                report['command']['workingDirectory']=values[4]['runtimeDirectory']
                started['command']=report['command']
                digest=p.f.hashlib.sha256(p.f.json.dumps(report['command'],ensure_ascii=False,separators=(',',':')).encode()).hexdigest()
                for name in ('None-helper-preparation-spawned.json','None-helper-preparation-exited.json'):
                    value=p.pipeline.read_json(raw,name);value['commandSha256']=digest;raw[name]=fixtures.encoded(value)
                report['commandSha256']=started['commandSha256']=report['cleanup']['commandSha256']=digest
                raw['None-helper-preparation-started.json']=fixtures.encoded(started)
            if failure=='output_changed': raw['None-helper-build-stderr.bin']=b'changed compiler output'
            raw['None-helper-preparation.json']=fixtures.encoded(report)
            with self.subTest(failure=failure),self.assertRaises(ValueError):
                p.verify(*values)

    def test_separate_support_ledger_passes_all_existing_policy_audits(self):
        values = fixtures.two_generations()
        negative = p.pipeline.read_json(values[5],'main33-production-refusal-proof.json')
        count = p.support.audit(negative,values[1],values[3],p.f.windows_path(values[4]['runDirectory']).parent,
                               expected_schema=25,production=True,worker_schema=19)
        self.assertEqual(count,38)

    def test_separate_refusal_requires_original_job_root_exit_and_readers(self):
        worker = dict(processId=10, birth='1000', sessionId=1, hostId='fixture-host')
        name = 'WinBridge-support-main-validation-11111111-1111-4111-8111-111111111111'
        value = dict(beforeCleanup=dict(worker=dict(process=worker), before=dict(update=dict(updateId='22222222-2222-4222-8222-222222222222'))),
                     ownedFixtureJob=p.sentinel.identity(worker, name), ownedJobEmpty=True, originalMainExited=True, readersFinished=True)
        p.verify_production_refusal_cleanup(value, {'33333333-3333-4333-8333-333333333333'})
        for key, bad in (('ownedJobEmpty', False), ('originalMainExited', 1), ('readersFinished', False),
                         ('ownedFixtureJob', dict(value['ownedFixtureJob'], creationTime=1001)),
                         ('ownedFixtureJob', dict(value['ownedFixtureJob'], jobName='foreign'))):
            edited = copy.deepcopy(value); edited[key] = bad
            with self.subTest(key=key), self.assertRaises(ValueError):
                p.verify_production_refusal_cleanup(edited, set())
        with self.assertRaises(ValueError):
            p.verify_production_refusal_cleanup(value, {'22222222-2222-4222-8222-222222222222'})

    def test_three_pins_and_both_completed_prefixes_are_required(self):
        proof, source, target, reservation = base.fixture()
        c = dict(sourceCommit='6'*40, manifestSha256='7'*64)
        with self.assertRaises(KeyError):
            p.verify(proof, source, target, c, reservation, {}, {}, 'a'*64)
        proof['secondTarget'] = c
        with self.assertRaises(ValueError):
            p.verify(proof, source, target, c, reservation, {}, {}, 'a'*64)
        proof['kind'] = p.KIND
        # Even a correctly scoped first prefix cannot replace the absent W2.
        with self.assertRaises(KeyError):
            p.verify(proof, source, target, c, reservation, {}, {}, 'a'*64)
        for pin in (source, target):
            proof['secondTarget'] = pin
            with self.assertRaises(ValueError):
                p.verify(proof, source, target, pin, reservation, {}, {}, 'a'*64)

    def test_exact_single_execution_of_both_declared_scenarios(self):
        for selected in (p.TEST, p.REFUSAL_TEST):
            args = ['test','-p','winbridge-worker','--features','bundled-sqlite,update-validation',
                '--test','update_shutdown','--locked','--offline','--','--exact',selected,'--ignored','--test-threads=1','--nocapture']
            log = 'running 1 test\ntest '+selected+' ... progress\nok\ntest result: ok. 1 passed; 0 failed; 0 ignored;\n'
            p.verify_selection(dict(arguments=args), log, selected)
            for bad in (log+log, log.replace('running 1 test', 'running 2 tests'),
                        log.replace(selected, p.bootstrap.TEST), log.replace('1 passed', '0 passed'), log.replace('0 ignored', '1 ignored')):
                with self.assertRaises(ValueError):
                    p.verify_selection(dict(arguments=args), bad, selected)
            for bad in (args+['--skip',selected], args[:-1], [x.replace(selected,p.bootstrap.TEST) for x in args]):
                with self.assertRaises(ValueError):
                    p.verify_selection(dict(arguments=bad), log, selected)

    def test_schema26_keeps_the_whole_graph_and_rejects_the_other_profile(self):
        values = fixtures.two_generations(updater_schema=26)
        result = p.audit(*values, profile='worker19-updater26')
        self.assertTrue(result['fullMain33'])
        self.assertEqual(result['profile'], 'worker19-updater26')
        with self.assertRaises(ValueError):
            p.verify(*values, profile='worker19-updater25')
        with self.assertRaises(ValueError):
            p.verify(*fixtures.two_generations(), profile='worker19-updater26')

    def test_schema27_desktop_profile_requires_its_original_gui_evidence(self):
        self.assertEqual(p.profile_schemas('worker19-updater27-desktop'), (19,27))
        with self.assertRaises((KeyError, ValueError)):
            p.verify(*fixtures.two_generations(updater_schema=27), profile='worker19-updater27-desktop')
        with self.assertRaises(ValueError):
            p.profile_schemas('worker19-updater27')

    def test_desktop_proof_binds_original_exit_saved_file_and_shutdown_order(self):
        # Synthetic report data only; it cannot create native GUI/file custody.
        values = fixtures.two_generations(updater_schema=27)
        proof, source, reservation, files = values[0], values[1], values[4], values[5]
        first = proof['cases'][0]
        keeper = first['activationKeeper']['first']['binding']
        process = dict(processId=789, birth='100', hostId='a'*64, sessionId=1)
        worker = dict(processId=456, birth='90', hostId='a'*64, sessionId=1)
        desktop = dict(process=process, descriptor=dict(role='desktop', build=dict(sourceCommit=source['sourceCommit'], sourceManifestSha256=source['manifestSha256'])), runtimeDirectory=reservation['runtimeDirectory'])
        state = dict(path=str(p.f.windows_path(reservation['runtimeDirectory'])/'winbridge-desktop-state.local.json'),
                     fileIdentity='1:2:3', bytes=128, sha256='b'*64, querySupported=False)
        binding = dict(updateId=keeper['updateId'], launchId=keeper['launchId'], supervisor=keeper['coordinator'],
                       worker=dict(process=worker), ownerId='owner', ownerEpoch=2, desktop=desktop)
        receipt = dict(desktop=desktop, stateFile=state, savedAtMs=1000)
        intent = dict(binding=binding)
        saved = dict(phase='saved', driverActive=False, outbox=dict(intent=intent,delivery=dict(state='saved',receipt=receipt)))
        exited = dict(phase='exited', driverActive=False, exitCustodyHeld=True,
                      outbox=dict(intent=intent,delivery=dict(state='exited',receipt=receipt,physical=dict(process=process,exactProcessExited=True,observedAtMs=1100))))
        gui = dict(schemaVersion=1,kind='main33_original_desktop_exit',passed=True,background=True,automaticReopen=False,
                   ownedGuiJobEmpty=True,saved=saved,exited=exited,stateFile=state,launchLeaseIdentity='1:2:4',
                   runtimeDirectory=reservation['runtimeDirectory'],originalGui=dict(processId=789,creationTime=100,hostId='a'*64,sessionId=1))
        first['beforeReplacement']['shutdown']['delivery']['receipt'].update(
            process=worker,updaterOwnerId='owner',updaterEpoch=2,acceptedAtMs=1200)
        def verify(value):
            proof['desktop'] = value
            files['None-desktop-cutover.json'] = fixtures.encoded(value)
            return p.verify_desktop(proof,source,reservation,files)
        verify(gui)
        for path,value in [('ownedGuiJobEmpty',False),('automaticReopen',True),
                           ('originalGui/processId',999),('stateFile/path',r'K:\foreign\state.json'),
                           ('exited/outbox/delivery/physical/exactProcessExited',False),
                           ('exited/outbox/delivery/physical/observedAtMs',1300)]:
            bad=copy.deepcopy(gui);node=bad
            parts=path.split('/')
            for key in parts[:-1]:node=node[key]
            node[parts[-1]]=value
            with self.subTest(path=path),self.assertRaises(ValueError):verify(bad)

    def test_no_inferred_or_legacy_profile(self):
        self.assertEqual(p.profile_schemas(p.PROFILE), (19,25))
        self.assertEqual(p.profile_schemas('worker19-updater26'), (19,26))
        for profile in (True, None, 'auto', 'worker19-updater24'):
            with self.assertRaises(ValueError):
                p.profile_schemas(profile)



class DesktopFileObservation(unittest.TestCase):
    def fixture(self):
        old = dict(path=r'K:/runtime/update/displaced/winbridge-desktop.exe',fileIdentity='1:2:3',bytes=123,sha256='a'*64)
        new = dict(path=r'K:/runtime/winbridge-desktop.exe',fileIdentity='1:2:4',bytes=456,sha256='b'*64)
        metadata = [dict(path=x['path'],fileIdentity=x['fileIdentity'],bytes=x['bytes'],metadataOnly=True,dataReadDenied=True,nativeReadError=32) for x in (old,new)]
        command='12345678-1234-4234-9234-123456789abc'
        return dict(replacement=dict(actualRetainedFiles=[None,None,old,None,None],actualInstalledFiles=[None,None,new,None,None],desktopObservation=dict(schemaVersion=1,beforeRetirement=metadata,completedAfterFinalization=True,finalizationCommandId=command,observedAtMs=101)),activationFinalization=dict(first=dict(activationFinalization=dict(verificationPinsRetired=True)),record=dict(command=dict(commandId=command),state=dict(receipt=dict(compatibility=dict(observedAtMs=100))))))

    def test_metadata_is_distinct_from_actual_hashes_after_original_retirement(self):
        p.verify_desktop_file_observation(self.fixture())

    def test_foreign_metadata_early_reads_and_forged_completion_are_rejected(self):
        for kind in ('early','different-command','not-retired','incomplete','data-hash-claim','wrong-id','wrong-size','not-sharing-error'):
            case=self.fixture();ob=case['replacement']['desktopObservation'];meta=ob['beforeRetirement'][0]
            if kind=='early': ob['observedAtMs']=99
            elif kind=='different-command': ob['finalizationCommandId']='22345678-1234-4234-9234-123456789abc'
            elif kind=='not-retired': case['activationFinalization']['first']['activationFinalization']['verificationPinsRetired']=False
            elif kind=='incomplete': ob['completedAfterFinalization']=False
            elif kind=='data-hash-claim': meta['sha256']='a'*64
            elif kind=='wrong-id': meta['fileIdentity']='1:2:9'
            elif kind=='wrong-size': meta['bytes']=12
            elif kind=='not-sharing-error': meta['nativeReadError']=5
            with self.subTest(kind=kind),self.assertRaises(ValueError): p.verify_desktop_file_observation(case)

if __name__ == '__main__':
    unittest.main()
