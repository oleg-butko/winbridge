import importlib.util,json,sqlite3,tempfile,unittest
from pathlib import Path
s=importlib.util.spec_from_file_location('installer',Path(__file__).with_name('install-production-fixed-files.py'));m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
class Files(unittest.TestCase):
 def setUp(self):
  self.tmp=tempfile.TemporaryDirectory();self.addCleanup(self.tmp.cleanup);self.root=Path(self.tmp.name);self.runtime=self.root/'runtime';self.runtime.mkdir();self.old=self.root/'src';self.new=self.root/'incoming';self.payload=self.root/'candidate/payload';self.payload.mkdir(parents=True)
  def source(root,entries):
   root.mkdir()
   for name,data in entries.items():(root/name).write_text(data)
   (root/'winbridge-source-manifest.json').write_text(json.dumps({'files':[{'path':n,'sha256':m.sha(root/n)} for n in entries]}))
   return m.sha(root/'winbridge-source-manifest.json')
  oldsha=source(self.old,{'same':'old','retired':'retired'});newsha=source(self.new,{'same':'new','added':'added'})
  (self.old/'user-note').write_text('preserve')
  previous={};artifacts=[]
  for name in ('winbridge-worker.exe','winbridge-fixture.exe','winbridge-desktop.exe','winbridge-update.exe','winbridge-installed-set.json'):
   (self.runtime/name).write_text('previous '+name);previous[name]=m.sha(self.runtime/name)
   if name.endswith('.exe'):
    (self.payload/name).write_text('incoming '+name);artifacts.append({'name':name,'bytes':(self.payload/name).stat().st_size,'sha256':m.sha(self.payload/name),'descriptor':{}})
  for rel in ('state/journal.sqlite','update-state/updates.sqlite'):
   p=self.runtime/rel;p.parent.mkdir()
   with m.contextlib.closing(sqlite3.connect(p)) as c:c.execute('create table saved(value blob)');c.execute('insert into saved values(?)',(b'real saved user data\x00',));c.commit()
  self.plan={'oldSourceManifestSha256':oldsha,'sourceManifestSha256':newsha,'sourceDirectory':str(self.new),'candidateDirectory':str(self.payload.parent),'previousFiles':previous,'artifacts':artifacts,'installationId':'original-installation','scopeSha256':'original-scope','sourceCommit':'fixed'};self.archive=self.root/'archive'
 def test_preserves_all_journal_bytes_unknown_files_and_restorable_preimages(self):
  before=m.db_files(self.runtime);result=m.replace_files(self.root,self.plan,self.archive)
  self.assertTrue(result['journalFilesUnchanged']);self.assertEqual(before,m.db_files(self.runtime));self.assertEqual((self.old/'user-note').read_text(),'preserve');self.assertFalse((self.old/'retired').exists());self.assertEqual((self.archive/'source/retired').read_text(),'retired')
  self.assertEqual(m.load(self.runtime/'winbridge-installed-set.json')['installationId'],'original-installation')
  for name,digest in self.plan['previousFiles'].items():self.assertEqual(m.sha(self.archive/'runtime'/name),digest)
  for name in ('journal.sqlite','updates.sqlite'):
   with m.contextlib.closing(sqlite3.connect(self.archive/name)) as c:self.assertEqual(c.execute('select value from saved').fetchone()[0],b'real saved user data\x00')
 def test_unowned_collision_refuses_before_changes(self):
  (self.old/'added').write_text('user content')
  with self.assertRaisesRegex(RuntimeError,'Unowned source collision'):m.replace_files(self.root,self.plan,self.archive)
  self.assertFalse(self.archive.exists());self.assertEqual((self.old/'same').read_text(),'old');self.assertEqual((self.old/'added').read_text(),'user content')
 def test_changed_candidate_refuses_before_changes(self):
  (self.payload/'winbridge-worker.exe').write_text('wrong candidate')
  with self.assertRaisesRegex(RuntimeError,'Candidate changed'):m.replace_files(self.root,self.plan,self.archive)
  self.assertFalse(self.archive.exists());self.assertEqual((self.old/'same').read_text(),'old')
if __name__=='__main__':unittest.main()
