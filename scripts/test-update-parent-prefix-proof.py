"""Synthetic closed SQLite/metadata corruption tests; no native SDK25 claim."""
import hashlib
import importlib.util
import json
from pathlib import Path
import sqlite3
import unittest

s=importlib.util.spec_from_file_location('parent_proof',Path(__file__).with_name('update-parent-prefix-proof.py'))
p=importlib.util.module_from_spec(s);s.loader.exec_module(p)

def fixture():
    launch='11111111-1111-4111-8111-111111111111';update='22222222-2222-4222-8222-222222222222';owner='33333333-3333-4333-8333-333333333333'
    info=dict(schemaVersion=25,installationId='44444444-4444-4444-8444-444444444444',scopeSha256='b'*64,ownerEpoch=5,activeUpdateId=None,lastSequence=9)
    selected=dict(ownerId=owner,ownerEpoch=5);selection=dict(selected=selected)
    db=sqlite3.connect(':memory:');db.executescript('PRAGMA user_version=25;PRAGMA application_id=1463965008;CREATE TABLE installation(singleton INTEGER,installation TEXT,scope TEXT,epoch INTEGER,owner TEXT);CREATE TABLE keeper_selections(launch_id TEXT,selection TEXT CHECK(json_valid(selection)));')
    db.execute('INSERT INTO installation VALUES(1,?,?,?,?)',(info['installationId'],info['scopeSha256'],5,owner));db.execute('INSERT INTO keeper_selections VALUES(?,?)',(launch,json.dumps(selection)));db.commit();raw=db.serialize();db.close()
    producer=dict(sourceCommit='a'*40,manifestSha256='c'*64)
    prefix=dict(schemaVersion=1,kind='genuine_sdk25_parent_prefix',compiledUpdaterSchema=25,
        producerBuild=dict(sourceDirty=False,sourceCommit=producer['sourceCommit'],sourceManifestSha256=producer['manifestSha256']),
        launchId=launch,updateId=update,selectionSha256='d'*64,info=info,ownerId=owner,readOnlySource=True,fullHistoryVerified=True,sourceUnchanged=True,newOwnerClaimed=False,
        sourceSha256Before='e'*64,sourceSha256After='e'*64,sourceFileIdentity='source',snapshotFileIdentity='snapshot',copyLockIdentity='lock',
        sourceBytes=len(raw),snapshotBytes=len(raw),snapshotSha256=hashlib.sha256(raw).hexdigest())
    case=dict(activationKeeper=dict(first=dict(binding=dict(launchId=launch,updateId=update,selectionSha256='d'*64)),selection=selection,parentPrefix=prefix,before=info))
    stem='main33-parent-prefix-'+launch
    return case,producer,{stem+'.json':json.dumps(prefix).encode(),stem+'.sqlite':raw},stem

class ParentPrefix(unittest.TestCase):
    def test_complete_bytes_are_checked_without_restoring_live_authority(self):
        case,producer,files,_=fixture();r=p.verify(case,producer,files)
        self.assertEqual(r['ownerEpoch'],5);self.assertTrue(r['completeSqliteVerified']);self.assertFalse(r['liveAuthorityRestored'])

    def test_changed_metadata_and_required_artifacts_are_refused(self):
        for fault in range(14):
            case,producer,files,stem=fixture();prefix=case['activationKeeper']['parentPrefix']
            if fault==0:prefix['compiledUpdaterSchema']=26
            elif fault==1:prefix['compiledUpdaterSchema']=True
            elif fault==2:prefix['newOwnerClaimed']=True
            elif fault==3:prefix['sourceUnchanged']=False
            elif fault==4:prefix['sourceSha256After']='0'*64
            elif fault==5:prefix['producerBuild']['sourceCommit']='0'*40
            elif fault==6:prefix['ownerId']='different'
            elif fault==7:prefix['info']['ownerEpoch']=6
            elif fault==8:prefix['info']['ownerEpoch']=True
            elif fault==9:prefix['snapshotBytes']+=1
            elif fault==10:prefix['snapshotSha256']='0'*64
            elif fault==11:prefix['copyLockIdentity']=''
            elif fault==12:prefix['readOnlySource']=1
            else:prefix['fullHistoryVerified']=False
            files[stem+'.json']=json.dumps(prefix).encode()
            with self.subTest(fault=fault),self.assertRaises((ValueError,sqlite3.DatabaseError)):p.verify(case,producer,files)
        for suffix in ('.json','.sqlite'):
            case,producer,files,stem=fixture();del files[stem+suffix]
            with self.assertRaises(KeyError):p.verify(case,producer,files)

    def test_rehashed_cold_owner_foreign_selection_schema_and_malformed_sqlite_are_refused(self):
        for fault in range(4):
            case,producer,files,stem=fixture();db=sqlite3.connect(':memory:');db.deserialize(files[stem+'.sqlite'])
            if fault==0:db.execute('UPDATE installation SET epoch=6')
            elif fault==1:db.execute('UPDATE keeper_selections SET selection=?',('{}',))
            elif fault==2:db.execute('PRAGMA user_version=26')
            db.commit();raw=db.serialize();db.close()
            if fault==3:raw=b'not SQLite'
            prefix=case['activationKeeper']['parentPrefix'];prefix['snapshotBytes']=len(raw);prefix['snapshotSha256']=hashlib.sha256(raw).hexdigest()
            files[stem+'.json']=json.dumps(prefix).encode();files[stem+'.sqlite']=raw
            with self.subTest(fault=fault),self.assertRaises((ValueError,sqlite3.DatabaseError)):p.verify(case,producer,files)

if __name__=='__main__':unittest.main()
