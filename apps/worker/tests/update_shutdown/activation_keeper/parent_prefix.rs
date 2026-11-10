//! Feature-only genuine SDK25 prefix BEFORE the diagnostic next-owner claim.
//! The snapshot is data. It never reconstructs a live keeper/worker authority.
use super::*;
use fs2::FileExt;
use std::io::{Read, Seek, SeekFrom};
#[path = "../../support/fixture_export_policy.rs"]
mod export_policy;

fn digest(file: &mut fs::File) -> (u64, String) {
    let size = file.metadata().unwrap().len();
    assert!((1..=64 * 1024 * 1024).contains(&size));
    file.seek(SeekFrom::Start(0)).unwrap();
    let mut bytes = Vec::new();
    file.take(64 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .unwrap();
    assert_eq!(bytes.len() as u64, size);
    (size, winbridge_update::sha256(&bytes))
}
fn pin(path: &Path, write: bool) -> fs::File {
    winbridge_platform::require_safe_path(path).unwrap();
    let mut options = fs::OpenOptions::new();
    options.read(true).write(write);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(3);
    }
    let file = options.open(path).unwrap();
    winbridge_platform::require_single_link_handle(&file).unwrap();
    file
}
pub(super) fn capture(
    root: &FixtureLayout,
    directory: &Path,
    selection: &winbridge_update::journal::KeeperSelection,
) -> serde_json::Value {
    if !export_policy::enabled(std::env::var_os("WINBRIDGE_PARENT_PREFIX_EXPORT_V1").as_deref())
        .expect("Strict optional parent-prefix export flag")
    {
        return serde_json::Value::Null;
    }
    assert_eq!(
        winbridge_update::journal::UPDATE_SCHEMA_VERSION,
        25,
        "Use the actual SDK25 producer, never a changed modern schema constant"
    );
    let at = Instant::now();
    let lock_path = directory.join("owner.lock");
    let lock = pin(&lock_path, true);
    lock.try_lock_exclusive().expect(
        "Retired authority must leave the original lock available for a consistent fixture copy",
    );
    let lock_id = winbridge_platform::file_identity(&lock).unwrap();
    let path = directory.join("updates.sqlite");
    let mut file = pin(&path, false);
    let source_id = winbridge_platform::file_identity(&file).unwrap();
    let (source_bytes, source_sha) = digest(&mut file);
    let before = UpdateJournal::inspect(directory).unwrap();
    assert_eq!(before.schema_version, 25);
    assert_eq!(before.owner_epoch, selection.selected.owner_epoch.unwrap());
    assert!(before.active_update_id.is_none());
    let source = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let owner: String = source
        .query_row(
            "SELECT owner FROM installation WHERE singleton=1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(Some(&owner), selection.selected.owner_id.as_ref());
    let target = root.join(format!(
        "parent-prefix-{}",
        selection.selected.spec.launch_id
    ));
    winbridge_platform::require_safe_path(&target).unwrap();
    fs::create_dir(&target).unwrap();
    let snapshot_path = target.join("updates.sqlite");
    // SQLite produces a coherent, standalone destination. Never Copy-Item a
    // live source or omit WAL frames by pretending the source is immutable.
    source
        .execute("VACUUM INTO ?1", [snapshot_path.to_str().unwrap()])
        .unwrap();
    drop(source);
    let seen = UpdateJournal::inspect(&target).unwrap();
    assert_eq!(seen, before);
    let snapshot =
        Connection::open_with_flags(&snapshot_path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    assert_eq!(
        snapshot
            .query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    let actual_owner: String = snapshot
        .query_row(
            "SELECT owner FROM installation WHERE singleton=1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(actual_owner, owner);
    drop(snapshot);
    assert_eq!(
        UpdateJournal::inspect_keeper_selection(&target, &selection.selected.spec.launch_id)
            .unwrap()
            .as_ref(),
        Some(selection)
    );
    let after = UpdateJournal::inspect(directory).unwrap();
    assert_eq!(after, before);
    assert_eq!(digest(&mut file), (source_bytes, source_sha.clone()));
    assert_eq!(winbridge_platform::file_identity(&file).unwrap(), source_id);
    assert_eq!(
        winbridge_platform::file_identity(&pin(&lock_path, true)).unwrap(),
        lock_id
    );
    let mut snapshot_file = pin(&snapshot_path, true);
    snapshot_file.sync_all().unwrap();
    winbridge_platform::source_files::sync_parent(&snapshot_path).unwrap();
    let (bytes, sha) = digest(&mut snapshot_file);
    let snapshot_id = winbridge_platform::file_identity(&snapshot_file).unwrap();
    drop(snapshot_file);
    let report = json!({"schemaVersion":1,"kind":"genuine_sdk25_parent_prefix","producerBuild":winbridge_update::build_identity(),
        "compiledUpdaterSchema":winbridge_update::journal::UPDATE_SCHEMA_VERSION,"sourceDirectory":directory,"snapshotDirectory":target,
        "sourceFileIdentity":source_id,"sourceBytes":source_bytes,"sourceSha256Before":source_sha,"sourceSha256After":source_sha,
        "snapshotFileIdentity":snapshot_id,"snapshotSha256":sha,"snapshotBytes":bytes,"ownerId":owner,"info":seen,
        "launchId":selection.selected.spec.launch_id,"updateId":selection.selected.spec.update_id,"selectionSha256":selection.sha256().unwrap(),
        "copyLockIdentity":lock_id,"readOnlySource":true,"fullHistoryVerified":true,"sourceUnchanged":true,
        "newOwnerClaimed":false,"elapsedMs":at.elapsed().as_millis()});
    write(&target.join("snapshot.json"), &report);
    drop(file);
    drop(lock);
    report
}
