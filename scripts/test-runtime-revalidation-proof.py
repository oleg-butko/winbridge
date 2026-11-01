"""Synthetic reader regressions. These are not Windows performance results."""
import copy, importlib.util, json, unittest
from pathlib import Path, PureWindowsPath
s=importlib.util.spec_from_file_location('runtime_reader',Path(__file__).with_name('verify-runtime-revalidation-native.py'))
p=importlib.util.module_from_spec(s);s.loader.exec_module(p)

def raw(value): return json.dumps(value).encode()

def fixture():
    source=dict(sourceCommit='a'*40,manifestSha256='b'*64,archiveSha256='c'*64)
    target=dict(sourceCommit='d'*40,manifestSha256='e'*64)
    archive='K:/owned/workflow-validation/old/runtime-archive-00000000-0000-4000-8000-000000000001'
    artifacts=[];images=[];entries=[]
    for index,(name,role) in enumerate(zip(p.NAMES,p.ROLES)):
        image=dict(path=str(PureWindowsPath(archive)/name),bytes=index+1,sha256=str(index+1)*64,fileIdentity=f'1:0:{index+1}',querySupported=True)
        images.append(image)
        build=dict(version='0.2.0',buildId='archived-fixture',sourceCommit=target['sourceCommit'],sourceManifestSha256=target['manifestSha256'],sourceDirty=False)
        artifacts.append(dict(name=name,bytes=image['bytes'],sha256=image['sha256'],descriptor=dict(schemaVersion=1,kind='winbridge_artifact',role=role,targetOs='windows',targetArch='x86_64',queryContract=1,build=build)))
        entries.append(dict(name=name,snapshot=[dict(path='',directory=False,identity=image['fileIdentity'],bytes=image['bytes'],sha256=image['sha256'])]))
    entries += [dict(name=f'meta-{i}',snapshot=[]) for i in range(6)]
    plan=dict(schemaVersion=1,kind='winbridge_test_runtime_archive',archiveDirectory=archive,entries=entries)
    manifest=dict(schemaVersion=1,kind='winbridge_installed_set',setId='fixture',installationId='fixture',scopeSha256='f'*64,artifacts=artifacts)
    ref=dict(schemaVersion=1,archivedRun='20261031-000000-12345678',sourceReportSha256='0'*64,archiveDirectory=archive,archivePlanSha256=p.sha(raw(plan)),manifestSha256=p.sha(raw(manifest)),targetSourceCommit=target['sourceCommit'])
    samples=[dict(round=r,mode=m,elapsedNs=20 if m=='serial' else 10,processHashCallsDelta=6,processHashBytesDelta=sum(i['bytes'] for i in images)+2*len(raw(manifest)),processHashNsDelta=30) for r,m in ((0,'serial'),(0,'parallel'),(1,'parallel'),(1,'serial'),(2,'serial'),(2,'parallel'))]
    proof=dict(schemaVersion=1,kind='runtime_revalidation_native_proof',platform='windows',benchmarkBuild=dict(version='0.2.0',buildId='benchmark-fixture',sourceCommit=source['sourceCommit'],sourceManifestSha256=source['manifestSha256'],sourceDirty=False),reference=ref,runtimeManifest=manifest,images=images,manifestBytes=len(raw(manifest)),samples=samples,allChecksPassed=True,processWideHashDurations=True,archiveUnchanged=True,runtimeApplied=False,installedRuntimeApplied=False,windowsOpened=False,networkStarted=False,liveAdmissionProved=False,bootstrapCreationProved=False)
    report=dict(schemaVersion=1,kind='runtime_revalidation_native_gate',platform='windows',passed=True,error=None,sourceCommit=source['sourceCommit'],sourceArchiveSha256=source['archiveSha256'],sourceManifestSha256=source['manifestSha256'],referenceSha256=p.sha(raw(ref)),runtimeApplied=False,installedRuntimeApplied=False,windowsOpened=False,networkStarted=False,commands=[dict(executable='cargo',arguments=p.ARGS,exitCode=0,log='runtime-revalidation.log')])
    files={'report.json':raw(report),'reference.json':raw(ref),'archive-plan.json':raw(plan),'runtime-manifest.json':raw(manifest),'runtime-revalidation-proof.json':raw(proof),'runtime-revalidation.log':f'running 1 test\ntest {p.TEST} ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored;\n'.encode()}
    return files,source,ref,target

class Reader(unittest.TestCase):
    def test_six_complete_comparable_samples_and_eleven_negative_audits(self):
        result=p.audit(*fixture());self.assertEqual(result['negativeAudits'],11);self.assertEqual(result['observedRatio'],2)
        self.assertFalse(result['liveAdmissionProved']);self.assertFalse(result['bootstrapCreationProved'])
    def test_never_confuses_benchmark_build_with_archived_runtime_build(self):
        files,source,ref,target=fixture();proof=json.loads(files['runtime-revalidation-proof.json'])
        proof['benchmarkBuild']=copy.deepcopy(proof['runtimeManifest']['artifacts'][0]['descriptor']['build'])
        files['runtime-revalidation-proof.json']=raw(proof)
        with self.assertRaises(ValueError):p.validate(files,source,ref,target)
    def test_skipped_or_repeated_test_missing_sample_and_bool_counters_are_refused(self):
        files,source,ref,target=fixture()
        for log in (files['runtime-revalidation.log']*2,files['runtime-revalidation.log'].replace(b'1 passed',b'0 passed')):
            with self.assertRaises(ValueError):p.validate(dict(files,**{'runtime-revalidation.log':log}),source,ref,target)
        for field,value in [('manifestBytes',True),('samples',[]),('schemaVersion',True)]:
            proof=json.loads(files['runtime-revalidation-proof.json']);proof[field]=value
            with self.assertRaises(ValueError):p.validate(dict(files,**{'runtime-revalidation-proof.json':raw(proof)}),source,ref,target)

    def test_component_proof_still_requires_pins_full_hashes_and_no_effects(self):
        files,source,ref,target=fixture()
        component={k:v for k,v in files.items() if k not in ('report.json','runtime-revalidation.log')}
        self.assertEqual(p.validate_proof(component,source,ref,target)['hashesPerSample'],6)
        for field in ('runtimeApplied','installedRuntimeApplied','windowsOpened','networkStarted','liveAdmissionProved','bootstrapCreationProved'):
            changed=json.loads(component['runtime-revalidation-proof.json']);changed[field]=True
            with self.assertRaises(ValueError):p.validate_proof(dict(component,**{'runtime-revalidation-proof.json':raw(changed)}),source,ref,target)
        with self.assertRaises(ValueError):p.validate_proof(dict(component,**{'archive-plan.json':b'{}'}),source,ref,target)
        with self.assertRaises(ValueError):p.validate_proof(dict(component,**{'runtime-manifest.json':b'{}'}),source,ref,target)
        with self.assertRaises(ValueError):p.validate(component,source,ref,target)

if __name__=='__main__':unittest.main()
