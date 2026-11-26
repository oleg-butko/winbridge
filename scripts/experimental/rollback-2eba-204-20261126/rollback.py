"""One-off offline rollback2eba; current worker DB is NEVER replaced."""
import contextlib,datetime,hashlib,importlib.util,json,os,pathlib,shutil,sqlite3,time
P=pathlib.Path;stage=P(__file__).resolve().parent
s=importlib.util.spec_from_file_location('m',stage/'files.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
UPDATE='2eba67a5-57aa-47bb-86f2-abb06a27d502';INC='48f843d5-a748-457f-bd7b-a4cb9da56a94'
def fingerprint(c):
 h=hashlib.sha256()
 for (table,) in c.execute("select name from sqlite_schema where type='table' order by name").fetchall():
  rows=c.execute('select * from "'+table.replace('"','""')+'"').fetchall()
  if table=='worker_update_leases':rows=[r for r in rows if r[0]!=UPDATE]
  for row in sorted(map(repr,rows)):h.update((table+':'+row+'\n').encode())
 return h.hexdigest()
def release(c,expected):
 c.execute('begin immediate')
 try:
  before=fingerprint(c)
  m.require(c.execute('select incarnation,epoch from journal_authority').fetchall()==[(INC,16)],'Worker authority changed')
  row=c.execute('select spec,revision,phase,active,record from worker_update_leases where id=?',(UPDATE,)).fetchone()
  m.require(row and json.loads(row[0])==expected and row[1:4]==(4,json.dumps('quiesced'),1),'Lease changed')
  record=json.loads(row[4]);m.require(record['spec']==expected and record['revision']==4 and record['phase']=='quiesced','Lease index/record changed')
  record.update(revision=5,phase='released',updatedAtMs=int(time.time()*1000),reason='Offline rollback2eba: previous files and settled updater restored; current tasks/output preserved')
  m.require(c.execute('update worker_update_leases set revision=5,phase=?,active=0,record=? where id=? and revision=4 and active=1',(json.dumps('released'),json.dumps(record,ensure_ascii=False),UPDATE)).rowcount==1,'Lease CAS failed')
  m.require(fingerprint(c)==before,'Unrelated worker data changed');c.commit()
 except BaseException:c.rollback();raise

def main():
 root=P('K:/_proj-26/winbridge');runtime=root/'runtime';plan=m.load(stage/'plan.json');old=runtime/'update'/UPDATE/'previous-runtime'
 m.require(not (stage/'apply-intent.json').exists(),'Already attempted; inspect same archive, no replay')
 m.require(m.load(stage/'supervisor-stopped.json')['sameHandleExited'],'Supervisor exit missing')
 for name,digest in plan['previousFiles'].items():m.require(m.sha(old/name)==digest,'Previous file changed')
 for name,digest in {'winbridge-worker.local.json':'df72ab306cecff04e4634a219b8f5ef76be82d53bab6177e860b676f413017b4','winbridge-update.local.json':'102c607929dbe6ba043001a7510239ea3a654901c38a44fd5f6ed5f2f83bd65a'}.items():m.require(m.sha(runtime/name)==digest,'Config changed')
 oldset=m.load(old/'winbridge-installed-set.json');m.require(oldset['installationId']=='ba610a3a-a384-42cb-913e-e5aac3a7f16c' and oldset['scopeSha256']=='2e9ea5f8c20b6a988f76968fb850bf323e390d7fd2800b10a7a2526177bf61f2','Previous set scope')
 m.require(all(x['descriptor']['build']['sourceCommit']=='9f8d10e6bf3990a4b99098512b46afdb60ba728d' for x in oldset['artifacts']),'Previous set source')
 current=root/'src';incoming=root/'.winbridge/updater/staging/production-budget-9f8d-204-20261126/winbridge'
 new=m.check_source(current,'ee220c8169c891c74aea9a05c748df56e087245f03dc48cb7cab78f2a1ae5534');previous=m.check_source(incoming,'59e60ad5dd41916038628ff47eeb07cf1ac26fe45957d841e446263d4306c86d')
 m.require(m.load(runtime/'state/worker-update-guard.json')['spec']==plan['lease']['spec'],'Guard changed')
 with contextlib.closing(m.ro(runtime/'state/journal.sqlite')) as c:
  m.require(c.execute('pragma quick_check').fetchall()==[('ok',)],'Worker DB integrity')
  m.require(c.execute("select count(*) from tasks where json_extract(record,'$.status') in ('accepted','queued','running','cancel_requested')").fetchone()[0]==0,'Unfinished tasks')
  m.require(c.execute("select count(*) from resource_leases where state!='released'").fetchone()[0]==0,'Active resource lease')
  m.require(c.execute('select count(*) from worker_update_leases where active=1').fetchone()[0]==1,'Another active update lease')
 with contextlib.closing(m.ro(runtime/'update-state/updates.sqlite')) as c:
  record=json.loads(c.execute('select record from updates where id=?',(UPDATE,)).fetchone()[0]);m.require(record['phase']=='verifying_local' and record['revision']==15,'Root changed')
  m.require(c.execute('select count(*) from activation_records where id=?',(UPDATE,)).fetchone()[0]==0,'Activation admitted; re-review current custody')
 with contextlib.closing(m.ro(stage/'restored-control.sqlite')) as c:
  m.require(c.execute('select installation,scope,epoch from installation').fetchall()==[('ba610a3a-a384-42cb-913e-e5aac3a7f16c','2e9ea5f8c20b6a988f76968fb850bf323e390d7fd2800b10a7a2526177bf61f2',4)],'Settled snapshot identity')
  roots=c.execute('select id,phase,active,record from updates').fetchall();m.require(len(roots)==2 and all(json.loads(x[1])=='committed' and x[2]==0 for x in roots),'Unsettled snapshot')
  known_roots={r[0] for r in roots};known_keys={json.loads(r[3])['request']['idempotencyKey'] for r in roots}
 archive=root/'.winbridge/updater/archives'/('rollback-2eba-204-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S%fZ'))
 m.save(stage/'apply-intent.json',dict(archive=str(archive),automaticReplay=False));archive.mkdir()
 m.backup(runtime/'state/journal.sqlite',archive/'journal.sqlite');m.backup(runtime/'update-state/updates.sqlite',archive/'updates.sqlite')
 m.copy_source(current,archive/'source',new);(archive/'runtime').mkdir()
 for name in plan['previousFiles']:shutil.copyfile(runtime/name,archive/'runtime'/name)
 shutil.copyfile(stage/'plan.json',archive/'plan.json')
 # Current data and full failed control are archived before first installation change.
 old_names={x['path'] for x in previous['files']};new_names={x['path'] for x in new['files']}
 for item in previous['files']:m.require(item['path'] in new_names or not m.safe(current,item['path']).exists(),'Unowned source collision')
 for name in new_names-old_names:m.safe(current,name).unlink()
 m.copy_source(incoming,current,previous)
 for name,digest in plan['previousFiles'].items():shutil.copyfile(old/name,runtime/name);m.require(m.sha(runtime/name)==digest,'Restored file differs')
 with contextlib.closing(sqlite3.connect(runtime/'update-state/updates.sqlite')) as c:m.require(c.execute('pragma wal_checkpoint(truncate)').fetchone()[0]==0,'Control checkpoint busy')
 for name in ('updates.sqlite','updates.sqlite-wal','updates.sqlite-shm'):
  p=runtime/'update-state'/name
  if p.exists():shutil.move(p,archive/('retired-'+name))
 shutil.copyfile(stage/'restored-control.sqlite',runtime/'update-state/updates.sqlite')
 with contextlib.closing(sqlite3.connect(runtime/'state/journal.sqlite')) as c:release(c,plan['lease']['spec'])
 shutil.move(runtime/'state/worker-update-guard.json',archive/'worker-update-guard.json')
 for parent,known,label in [(runtime/'update',known_roots,'update-files'),(runtime/'update-state/management',known_keys,'management')]:
  dest=archive/label;dest.mkdir()
  for p in list(parent.iterdir()):
   if p.is_dir() and p.name not in known:shutil.move(p,dest/p.name)
 m.check_source(current,'59e60ad5dd41916038628ff47eeb07cf1ac26fe45957d841e446263d4306c86d')
 result=dict(applied=True,archive=str(archive),workerDatabaseRestored=False,updaterControlSnapshotRestored=True,recentUpdaterHistoryArchived=True,failedAttemptNotCommitted=True)
 m.save(stage/'applied.json',result);print(json.dumps(result))
if __name__=='__main__':main()
