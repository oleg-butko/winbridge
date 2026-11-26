import pathlib,contextlib,sqlite3,importlib.util,json,datetime,shutil,sys
P=pathlib.Path;stage=P(__file__).resolve().parent;root=P('K:/_proj-26/winbridge');runtime=root/'runtime'
s=importlib.util.spec_from_file_location('m',stage/'files.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
plan=m.load(stage/'plan.json')
def verify_control():
 with contextlib.closing(m.ro(runtime/'update-state/updates.sqlite')) as c:
  c.execute('BEGIN');assert c.execute('select count(*) from updates where active=1').fetchone()[0]==0
  for key,phase in [(plan['updateId'],'committed'),(plan['failedUpdateId'],'failed_before_cutover')]:assert json.loads(c.execute('select record from updates where id=?',(key,)).fetchone()[0])['phase']==phase
  assert json.loads(c.execute('select record from supervisor_launches where update_id=?',(plan['failedUpdateId'],)).fetchone()[0])['phase']=='stopped'
if sys.argv[1]=='backup':
 verify_control()
 with contextlib.closing(m.ro(runtime/'state/journal.sqlite')) as c:
  assert c.execute('select incarnation,epoch from journal_authority').fetchall()==[tuple(v) for v in plan['authority']]
  assert c.execute('select count(*) from tasks').fetchone()[0]==plan['tasks']
  assert c.execute("select count(*) from tasks where json_extract(record,'$.status') in ('accepted','queued','running','cancel_requested')").fetchone()[0]==0
  assert c.execute("select count(*) from resource_leases where state!='released'").fetchone()[0]==0
  assert c.execute('select count(*) from worker_update_leases where active=1').fetchone()[0]==0
 archive=root/'.winbridge/updater/archives'/('cold-c2-after-385-204-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S%fZ'));archive.mkdir()
 m.save(stage/'archive-location.json',dict(archive=str(archive)))
 m.backup(runtime/'state/journal.sqlite',archive/'worker-before.sqlite');m.backup(runtime/'update-state/updates.sqlite',archive/'updater-before.sqlite')
 guard=runtime/'state/worker-update-guard.json'
 assert m.load(guard)['spec']['updateId']==plan['updateId'];shutil.copyfile(guard,archive/'worker-update-guard.json')
 m.save(archive/'preflight.json',plan);print(json.dumps(dict(backedUp=True,archive=str(archive),tasks=plan['tasks'],outputs=plan['outputs'])))
elif sys.argv[1]=='verify':
 verify_control();archive=P(m.load(stage/'archive-location.json')['archive'])
 with contextlib.closing(m.ro(archive/'worker-before.sqlite')) as old,contextlib.closing(m.ro(runtime/'state/journal.sqlite')) as new:
  new.execute('BEGIN');counts={}
  for table,keys in [('tasks',['id']),('output',['task','sequence'])]:
   cols=[r[1] for r in new.execute('pragma table_info('+table+')')];indices=[cols.index(k) for k in keys]
   rows={tuple(r[i] for i in indices):r for r in new.execute('select * from '+table)};before=old.execute('select * from '+table).fetchall()
   for r in before:assert rows.get(tuple(r[i] for i in indices))==r,(table,tuple(r[i] for i in indices))
   counts[table]=len(before)
  assert counts['tasks']==plan['tasks'] and counts['output']==plan['outputs']
  authority=new.execute('select incarnation,epoch from journal_authority').fetchone();assert authority[0]==plan['authority'][0][0] and authority[1]==plan['authority'][0][1]+1
  assert not (runtime/'state/worker-update-guard.json').exists(),'Completed guard not archived by native startup'
 v=dict(passed=True,originalRowsUnchanged=True,counts=counts,authority=authority,archive=str(archive),noDatabaseRestore=True,completedGuardArchived=True)
 m.save(stage/'verified-data.json',v);print(json.dumps(v))
else:raise RuntimeError('Unknown action')
