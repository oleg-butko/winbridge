"""Genuine SDK25 snapshot before the diagnostic owner change. Data, not custody."""
import hashlib
import importlib.util
from pathlib import Path
import sqlite3

spec=importlib.util.spec_from_file_location('prefix_trace',Path(__file__).with_name('update-native-trace-proof.py'))
traces=importlib.util.module_from_spec(spec);spec.loader.exec_module(traces)
need=traces.need

def verify(case,producer,files):
    keeper=case['activationKeeper'];binding=keeper['first']['binding'];launch=binding['launchId']
    name='main33-parent-prefix-'+launch
    p=traces.read_json(files,name+'.json')
    need(p==keeper['parentPrefix'],'Parent prefix differs from the actual keeper result')
    need(type(p.get('schemaVersion')) is int and p['schemaVersion']==1 and p.get('kind')=='genuine_sdk25_parent_prefix'
         and type(p.get('compiledUpdaterSchema')) is int and p['compiledUpdaterSchema']==25,'Actual SDK25 producer required')
    build=p['producerBuild']
    need(build['sourceDirty'] is False and build['sourceCommit']==producer['sourceCommit']
         and build['sourceManifestSha256']==producer['manifestSha256'],'Parent export uses another producer')
    need(p['launchId']==launch and p['updateId']==binding['updateId']
         and p['selectionSha256']==binding['selectionSha256'],'Parent snapshot changed original selected role')
    selected=keeper['selection']['selected']
    need(p['info']==keeper['before'] and type(p['info']['schemaVersion']) is int and p['info']['schemaVersion']==25
         and type(p['info']['ownerEpoch']) is int and p['info']['ownerEpoch']==selected['ownerEpoch']
         and p['ownerId']==selected['ownerId'] and p['info']['activeUpdateId'] is None,'Parent snapshot is from a diagnostic/cold owner')
    need(all(p[k] is True for k in ('readOnlySource','fullHistoryVerified','sourceUnchanged'))
         and p['newOwnerClaimed'] is False and p['sourceSha256Before']==p['sourceSha256After'],'Snapshot changed source or claimed an owner')
    for key in ('sourceFileIdentity','snapshotFileIdentity','copyLockIdentity'):
        need(type(p[key]) is str and 0<len(p[key])<=512,'Snapshot lost physical identity: '+key)
    for key in ('sourceBytes','snapshotBytes'):
        need(type(p[key]) is int and 0<p[key]<=64*1024*1024,'Unbounded snapshot: '+key)
    for key in ('sourceSha256Before','sourceSha256After','snapshotSha256'):
        v=p[key];need(type(v) is str and len(v)==64 and all(c in '0123456789abcdef' for c in v),'Invalid snapshot hash: '+key)
    raw=files[name+'.sqlite']
    need(type(raw) is bytes and len(raw)==p['snapshotBytes'] and hashlib.sha256(raw).hexdigest()==p['snapshotSha256']
         and raw[:16]==b'SQLite format 3\0','Missing or changed complete SQLite snapshot')
    # Only verified, CLOSED destination bytes are loaded into disposable memory.
    # Never open a source/shared/runtime database from the report reader.
    db=sqlite3.connect(':memory:')
    try:
        db.deserialize(raw)
        db.execute('PRAGMA trusted_schema=OFF');db.execute('PRAGMA query_only=ON')
        need(db.execute('PRAGMA quick_check').fetchone()[0]=='ok','Snapshot integrity failed')
        need(db.execute('PRAGMA user_version').fetchone()[0]==25 and db.execute('PRAGMA application_id').fetchone()[0]==1463965008,'Snapshot is not actual WinBridge schema25')
        owner=db.execute('SELECT installation,scope,epoch,owner FROM installation WHERE singleton=1').fetchone()
        need(owner==(p['info']['installationId'],p['info']['scopeSha256'],p['info']['ownerEpoch'],p['ownerId']),'Snapshot owner/install differs from the selected live prefix')
        row=db.execute('SELECT selection FROM keeper_selections WHERE launch_id=?',(launch,)).fetchone()
        need(row is not None and traces.parse_json(row[0].encode())==keeper['selection'],'Snapshot lost exact immutable keeper selection')
    except sqlite3.DatabaseError as e:
        raise ValueError('Invalid closed SQLite parent snapshot') from e
    finally:
        db.close()
    return dict(launchId=launch,ownerEpoch=p['info']['ownerEpoch'],schema=25,snapshotSha256=p['snapshotSha256'],
                snapshotBytes=len(raw),completeSqliteVerified=True,nativeSourceUnchanged=True,liveAuthorityRestored=False)
