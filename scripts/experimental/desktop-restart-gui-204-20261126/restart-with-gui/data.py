import pathlib,contextlib,sqlite3,importlib.util,json,datetime,hashlib,sys
P=pathlib.Path;stage=P(__file__).resolve().parent;root=P('K:/_proj-26/winbridge');runtime=root/'runtime'
s=importlib.util.spec_from_file_location('m',stage/'install-production-fixed-files.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def forms():
 v=m.load(runtime/'winbridge-desktop-state.local.json');f={k:v.get(k, [] if k!='notificationPreferences' else {}) for k in ['drafts','deliveryDrafts','workflowProfiles','notificationPreferences']}
 assert not f['notificationPreferences'].get('soundEnabled',False),'Sound must remain off'
 return dict(sha256=hashlib.sha256(json.dumps(f,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()).hexdigest(),counts={k:len(f[k]) for k in ['drafts','deliveryDrafts','workflowProfiles']},soundEnabled=False)
if sys.argv[1]=='backup':
 with contextlib.closing(m.ro(runtime/'state/journal.sqlite')) as c:
  assert c.execute('select incarnation,epoch from journal_authority').fetchone()==('48f843d5-a748-457f-bd7b-a4cb9da56a94',21)
  assert c.execute("select count(*) from tasks where json_extract(record,'$.status') in ('accepted','queued','running','cancel_requested')").fetchone()[0]==0
  assert c.execute("select count(*) from resource_leases where state!='released'").fetchone()[0]==0
  assert c.execute('select count(*) from worker_update_leases where active=1').fetchone()[0]==0
 with contextlib.closing(m.ro(runtime/'update-state/updates.sqlite')) as c: assert c.execute('select count(*) from updates where active=1').fetchone()[0]==0
 archive=root/'.winbridge/updater/archives'/('restart-gui-binding-204-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S%fZ'));archive.mkdir()
 m.backup(runtime/'state/journal.sqlite',archive/'journal.sqlite');m.backup(runtime/'update-state/updates.sqlite',archive/'updates.sqlite')
 v=dict(archive=str(archive),forms=forms());m.save(stage/'before.json',v);print(json.dumps(v))
elif sys.argv[1]=='verify':
 before=m.load(stage/'before.json');assert forms()==before['forms'],'Desktop forms/preferences changed during worker restart'
 with contextlib.closing(m.ro(runtime/'state/journal.sqlite')) as c:assert c.execute('select incarnation,epoch from journal_authority').fetchone()==('48f843d5-a748-457f-bd7b-a4cb9da56a94',22)
 print(json.dumps(dict(passed=True,formsUnchanged=True,forms=before['forms'])))
else:raise RuntimeError('Unknown action')
