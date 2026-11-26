import contextlib,importlib.util,json,pathlib,sqlite3,tempfile,unittest
s=importlib.util.spec_from_file_location('r',pathlib.Path(__file__).with_name('rollback.py'));r=importlib.util.module_from_spec(s);s.loader.exec_module(r)
class Release(unittest.TestCase):
 def setUp(self):
  self.c=sqlite3.connect(':memory:');self.addCleanup(self.c.close)
  self.c.executescript('create table journal_authority(incarnation,epoch);create table worker_update_leases(id,spec,revision,phase,active,record);create table tasks(id,value);')
  self.spec={'updateId':r.UPDATE,'scope':'exact-original'}
  self.c.execute('insert into journal_authority values(?,16)',(r.INC,));self.c.execute('insert into tasks values(?,?)',('real-current-task',b'new output\x00preserved'))
  raw=dict(spec=self.spec,revision=4,phase='quiesced',acceptedAtMs=42,updatedAtMs=43,reason='original')
  self.c.execute('insert into worker_update_leases values(?,?,?,?,?,?)',(r.UPDATE,json.dumps(self.spec),4,json.dumps('quiesced'),1,json.dumps(raw)));self.c.commit()
 def test_exact_release_preserves_other_data_and_authority(self):
  before=r.fingerprint(self.c);r.release(self.c,self.spec);self.assertEqual(r.fingerprint(self.c),before);self.assertEqual(self.c.execute('select revision,active from worker_update_leases').fetchone(),(5,0))
 def test_wrong_lease_refuses_without_changes(self):
  before=self.c.execute('select * from worker_update_leases').fetchall()
  with self.assertRaisesRegex(RuntimeError,'Lease changed'):r.release(self.c,{'scope':'wrong'})
  self.assertEqual(self.c.execute('select * from worker_update_leases').fetchall(),before)
 def test_duplicate_release_refuses_and_closed_backup_can_move(self):
  r.release(self.c,self.spec)
  with self.assertRaisesRegex(RuntimeError,'Lease changed'):r.release(self.c,self.spec)
  with tempfile.TemporaryDirectory() as t:
   p=pathlib.Path(t)/'data.sqlite'
   with contextlib.closing(sqlite3.connect(p)) as c:self.c.backup(c)
   r.m.backup(p,pathlib.Path(t)/'copy.sqlite');p.rename(pathlib.Path(t)/'old.sqlite');(pathlib.Path(t)/'copy.sqlite').rename(p)
   with contextlib.closing(sqlite3.connect(p)) as c:self.assertEqual(c.execute('select value from tasks').fetchone()[0],b'new output\x00preserved')
if __name__=='__main__':unittest.main()
