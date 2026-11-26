import contextlib,sqlite3,pathlib,json,sys,collections
archive=pathlib.Path(sys.argv[1]);root=pathlib.Path('K:/_proj-26/winbridge/runtime')
def ro(p):return sqlite3.connect(p.resolve().as_uri()+'?mode=ro',uri=True)
with contextlib.closing(ro(archive/'journal.sqlite')) as old,contextlib.closing(ro(root/'state/journal.sqlite')) as new:
 new.execute('BEGIN');counts={}
 for table,keys in [('tasks',['id']),('output',['task','sequence'])]:
  cols=[x[1] for x in new.execute('pragma table_info('+table+')')];indices=[cols.index(k) for k in keys]
  current={tuple(row[i] for i in indices):row for row in new.execute('select * from '+table)}
  before=old.execute('select * from '+table).fetchall()
  for row in before:assert current.get(tuple(row[i] for i in indices))==row,(table,tuple(row[i] for i in indices))
  counts[table]=len(before)
 assert counts['tasks']>=612
 counts['currentTasks']=new.execute('select count(*) from tasks').fetchone()[0]
 counts['workerAuthority']=new.execute('select incarnation,epoch from journal_authority').fetchall()
with contextlib.closing(ro(archive/'updates.sqlite')) as old,contextlib.closing(ro(root/'update-state/updates.sqlite')) as new:
 new.execute('BEGIN')
 for (table,) in old.execute("select name from sqlite_master where type='table' and name not like 'sqlite_%'"):
  assert collections.Counter(old.execute('select * from "'+table+'"').fetchall())==collections.Counter(new.execute('select * from "'+table+'"').fetchall()),('updater table changed',table)
print(json.dumps(dict(passed=True,originalTasks=counts['tasks'],originalOutputRows=counts['output'],currentTaskCount=counts['currentTasks'],workerAuthority=counts['workerAuthority'],updaterAllRowsUnchanged=True)))
