"""One-off CE -> fixed migration. Caller holds both production OS locks after exact graceful exit.
No journal rows, configuration, roots or user data are rewritten.
"""
import contextlib,datetime,hashlib,json,os,shutil,sqlite3,sys,uuid
from pathlib import Path

def require(value,message):
 if not value:raise RuntimeError(message)
def sha(path):
 h=hashlib.sha256()
 with path.open('rb') as f:
  for b in iter(lambda:f.read(1024*1024),b''):h.update(b)
 return h.hexdigest()
def load(p):return json.loads(p.read_text(encoding='utf-8-sig'))
def save(p,v):
 with p.open('x',encoding='utf-8') as f:json.dump(v,f,indent=2,ensure_ascii=False);f.flush();os.fsync(f.fileno())
def ro(p):return sqlite3.connect(p.resolve().as_uri()+'?mode=ro',uri=True)
def backup(source,destination):
 require(not destination.exists(),'Archive DB already exists')
 with contextlib.closing(ro(source)) as src,contextlib.closing(sqlite3.connect(destination)) as dst:
  src.backup(dst)
  require(dst.execute('pragma quick_check').fetchall()==[('ok',)],'Consistent backup integrity failed')
  dst.execute('pragma journal_mode=DELETE')
def safe(root,name):
 require(name and ':' not in name and '\\' not in name and not Path(name).is_absolute() and '..' not in Path(name).parts,'Unsafe source entry')
 p=root/name
 for v in [p,*p.parents]:
  if v==root.parent:break
  require(not v.is_symlink() and not (getattr(v.stat(follow_symlinks=False),'st_file_attributes',0)&1024 if v.exists() else False),'Reparse path refused')
 return p
def check_source(root,manifest_sha):
 require(sha(root/'winbridge-source-manifest.json')==manifest_sha,'Source manifest changed')
 m=load(root/'winbridge-source-manifest.json')
 for v in m['files']:require(sha(safe(root,v['path']))==v['sha256'],'Source entry changed: '+v['path'])
 return m
def db_files(runtime):
 return {str(p.relative_to(runtime)):sha(p) for rel in ('state/journal.sqlite','update-state/updates.sqlite') for p in (runtime/rel,Path(str(runtime/rel)+'-wal')) if p.exists()}
def copy_source(source,destination,manifest):
 destination.mkdir(parents=True,exist_ok=True)
 for item in manifest['files']:
  p=safe(destination,item['path']);p.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(source/item['path'],p)
 shutil.copyfile(source/'winbridge-source-manifest.json',destination/'winbridge-source-manifest.json')
def replace_files(root,plan,archive):
 runtime=root/'runtime';current=root/'src';incoming=Path(plan['sourceDirectory']);candidate=Path(plan['candidateDirectory'])/'payload'
 old=check_source(current,plan['oldSourceManifestSha256']);new=check_source(incoming,plan['sourceManifestSha256'])
 old_names={x['path'] for x in old['files']};new_names={x['path'] for x in new['files']}
 for item in new['files']:require(item['path'] in old_names or not safe(current,item['path']).exists(),'Unowned source collision: '+item['path'])
 for name,digest in plan['previousFiles'].items():require(sha(runtime/name)==digest,'Old runtime changed: '+name)
 for item in plan['artifacts']:require(sha(candidate/item['name'])==item['sha256'] and (candidate/item['name']).stat().st_size==item['bytes'],'Candidate changed')
 archive.mkdir(parents=True,exist_ok=False)
 for name in ('state/journal.sqlite','update-state/updates.sqlite'):backup(runtime/name,archive/Path(name).name)
 copy_source(current,archive/'source',old)
 (archive/'runtime').mkdir()
 for name in plan['previousFiles']:shutil.copyfile(runtime/name,archive/'runtime'/name)
 save(archive/'preflight.json',plan)
 before=db_files(runtime)
 save(archive/'data-before.json',before)
 # First installation mutation: backups and exact manifest-owned preimages exist.
 for name in old_names-new_names:safe(current,name).unlink()
 copy_source(incoming,current,new)
 for item in plan['artifacts']:
  target=runtime/item['name'];shutil.copyfile(candidate/item['name'],target)
  require(sha(target)==item['sha256'],'Installed image mismatch')
 installed={'schemaVersion':1,'kind':'winbridge_installed_set','setId':str(uuid.uuid4()),'installationId':plan['installationId'],'scopeSha256':plan['scopeSha256'],'artifacts':plan['artifacts']}
 pending=runtime/('fixed-set-'+uuid.uuid4().hex+'.json');save(pending,installed);os.replace(pending,runtime/'winbridge-installed-set.json')
 check_source(current,plan['sourceManifestSha256'])
 require(db_files(runtime)==before,'Journal bytes changed unexpectedly; do not publish launch signal')
 return {'verified':True,'installationId':plan['installationId'],'scopeSha256':plan['scopeSha256'],'sourceCommit':plan['sourceCommit'],'sourceManifestSha256':plan['sourceManifestSha256'],'workerSha256':next(x['sha256'] for x in plan['artifacts'] if x['name']=='winbridge-worker.exe'),'archive':str(archive),'journalFilesUnchanged':True,'automaticReplay':False}
def main():
 root=Path(r'K:\_proj-26\winbridge');stage=root/'.winbridge/updater/staging/production-fixed-first-migration-204-20261125';prepared=root/'.winbridge/updater/staging/production-fixed-2de5-204-20261125'
 plan_path=prepared/'production-preflight.json';require(sha(plan_path)==sys.argv[1],'Reviewed production plan changed');plan=load(plan_path)
 require(load(stage/'worker-stopped.json')['sameHandleExited'] is True,'Original worker exit proof missing')
 require(not (stage/'files-install-intent.json').exists(),'Install already attempted; preserve same archive, no replay')
 runtime=root/'runtime'
 for name,digest in {'winbridge-worker.local.json':'df72ab306cecff04e4634a219b8f5ef76be82d53bab6177e860b676f413017b4','winbridge-update.local.json':'102c607929dbe6ba043001a7510239ea3a654901c38a44fd5f6ed5f2f83bd65a'}.items():require(sha(runtime/name)==digest,'Config changed')
 require(not (runtime/'state/worker-update-guard.json').exists(),'Production guard appeared')
 with contextlib.closing(ro(runtime/'state/journal.sqlite')) as c:
  require(c.execute('pragma quick_check').fetchall()==[('ok',)],'Worker DB integrity failed')
  require(c.execute('pragma user_version').fetchone()[0]==19,'Worker schema changed')
  require(c.execute('select incarnation from journal_authority').fetchone()[0]=='48f843d5-a748-457f-bd7b-a4cb9da56a94','Production journal changed')
  require(c.execute("select count(*) from tasks where json_extract(record,'$.status') in ('accepted','queued','running','cancel_requested')").fetchone()[0]==0,'Unfinished tasks; no file changes')
  require(c.execute("select count(*) from resource_leases where state!='released'").fetchone()[0]==0,'Active execution lease')
  require(c.execute('select count(*) from worker_update_leases where active=1').fetchone()[0]==0,'Active worker update lease')
 with contextlib.closing(ro(runtime/'update-state/updates.sqlite')) as c:
  require(c.execute('pragma user_version').fetchone()[0]==27 and c.execute('select count(*) from updates where active=1').fetchone()[0]==0,'Updater journal not idle')
 archive=root/'.winbridge/updater/archives'/('production-fixed-first-migration-204-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S%fZ'))
 save(stage/'files-install-intent.json',{'archive':str(archive),'manualFixedFilesMigration':True,'automaticReplay':False})
 result=replace_files(root,plan,archive);save(stage/'files-installed.json',result);print(json.dumps(result))
if __name__=='__main__':main()
