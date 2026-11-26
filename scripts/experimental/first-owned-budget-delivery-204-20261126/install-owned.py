"""Reviewed one-off first delivery: preserve BOTH current journals and all config."""
import contextlib,datetime,importlib.util,json,sys
from pathlib import Path
s=importlib.util.spec_from_file_location('files',Path(__file__).with_name('install-production-fixed-files.py'));m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
root=Path('K:/_proj-26/winbridge');runtime=root/'runtime';stage=Path(__file__).resolve().parent
plan_path=stage/'production-preflight.json'
m.require(m.sha(plan_path)==sys.argv[1],'Reviewed preflight changed');plan=m.load(plan_path)
m.require(plan['sourceCommit']=='164d2b890f643a86dd4335d69588de11159a6423','Wrong candidate')
m.require(plan['oldSourceManifestSha256']=='59e60ad5dd41916038628ff47eeb07cf1ac26fe45957d841e446263d4306c86d','Wrong previous source')
m.require(m.load(stage/'worker-stopped.json')['sameHandleExited'] is True,'Worker exit proof missing')
m.require(not (stage/'files-install-intent.json').exists(),'Already attempted; inspect same archive, no replay')
for name,digest in {'winbridge-worker.local.json':'df72ab306cecff04e4634a219b8f5ef76be82d53bab6177e860b676f413017b4','winbridge-update.local.json':'102c607929dbe6ba043001a7510239ea3a654901c38a44fd5f6ed5f2f83bd65a'}.items():m.require(m.sha(runtime/name)==digest,'Config changed')
m.require(not (runtime/'state/worker-update-guard.json').exists(),'Guard present')
with contextlib.closing(m.ro(runtime/'state/journal.sqlite')) as c:
 m.require(c.execute('pragma quick_check').fetchall()==[('ok',)],'Worker DB integrity')
 m.require(c.execute('pragma user_version').fetchone()[0]==19,'Worker schema')
 m.require(c.execute('select incarnation,epoch from journal_authority').fetchone()==('48f843d5-a748-457f-bd7b-a4cb9da56a94',17),'Worker authority changed')
 m.require(c.execute("select count(*) from tasks where json_extract(record,'$.status') in ('accepted','queued','running','cancel_requested')").fetchone()[0]==0,'Unfinished tasks')
 m.require(c.execute("select count(*) from resource_leases where state!='released'").fetchone()[0]==0,'Active execution lease')
 m.require(c.execute('select count(*) from worker_update_leases where active=1').fetchone()[0]==0,'Active update lease')
 task_count=c.execute('select count(*) from tasks').fetchone()[0];m.require(task_count>=643,'Current tasks missing')
with contextlib.closing(m.ro(runtime/'update-state/updates.sqlite')) as c:
 m.require(c.execute('pragma quick_check').fetchall()==[('ok',)],'Updater DB integrity')
 m.require(c.execute('pragma user_version').fetchone()[0]==27 and c.execute('select count(*) from updates where active=1').fetchone()[0]==0,'Updater not idle')
 m.require(c.execute('select count(*) from updates').fetchone()[0]==2,'Updater history changed')
archive=root/'.winbridge/updater/archives'/('first-owned-budget-delivery-204-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S%fZ'))
m.save(stage/'files-install-intent.json',{'archive':str(archive),'firstDelivery':True,'automaticReplay':False})
result=m.replace_files(root,plan,archive)
result.update(originalTaskCount=task_count,workerDatabaseRestored=False,updaterDatabaseRestored=False)
m.save(stage/'files-installed.json',result);print(json.dumps(result))
