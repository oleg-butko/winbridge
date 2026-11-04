//! Explicit read-only native regression against a retained updater journal.
//! No export permit, worker startup, owner acquisition or backup creation.
use super::*;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Input {
    directory: PathBuf,
    update_id: String,
    database_sha256: String,
    wal_sha256: String,
    shm_sha256: String,
}

#[test]
#[ignore = "Explicit retained SQL graph; original processes must be confirmed exited"]
fn retained_export_graph_is_read_on_owner_stack_from_a_one_mib_caller() {
    let input: Input = serde_json::from_slice(
        &std::fs::read(std::env::var_os("WINBRIDGE_BACKUP_STACK_READONLY_INPUT").unwrap()).unwrap(),
    )
    .unwrap();
    let database = input.directory.join("updates.sqlite");
    let before = winbridge_update::artifact::inspect_image(&database).unwrap();
    assert_eq!(before.sha256, input.database_sha256);
    let wal =
        winbridge_update::artifact::inspect_image(&input.directory.join("updates.sqlite-wal"))
            .unwrap();
    let shm =
        winbridge_update::artifact::inspect_image(&input.directory.join("updates.sqlite-shm"))
            .unwrap();
    assert_eq!(wal.sha256, input.wal_sha256);
    assert_eq!(shm.sha256, input.shm_sha256);
    // This explicit fixture accepts only a retained, closed native snapshot.
    // Materialize its verified DB+WAL offline before opening SQLite, so archived
    // SHM read marks stay untouched. immutable=1 can omit uncheckpointed WAL.
    let materialized = tempfile::tempdir().unwrap();
    for name in ["updates.sqlite", "updates.sqlite-wal"] {
        let mut source = std::fs::File::open(input.directory.join(name)).unwrap();
        let mut destination = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(materialized.path().join(name))
            .unwrap();
        std::io::copy(&mut source, &mut destination).unwrap();
        destination.sync_all().unwrap();
    }
    // Read the private WAL snapshot and back up its consistent logical state.
    let source = rusqlite::Connection::open_with_flags(
        materialized.path().join("updates.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .unwrap();
    let copy = tempfile::tempdir().unwrap();
    let mut destination = rusqlite::Connection::open(copy.path().join("updates.sqlite")).unwrap();
    rusqlite::backup::Backup::new(&source, &mut destination)
        .unwrap()
        .run_to_completion(64, std::time::Duration::from_millis(10), None)
        .unwrap();
    drop(destination);
    drop(source);
    let copied_directory = copy.path().to_owned();
    println!(
        "BACKUP_STACK_BUILD {}",
        serde_json::to_string(&winbridge_build_identity::build_identity()).unwrap()
    );
    let result = std::thread::Builder::new()
        .name("one-mib-export-caller".into())
        .stack_size(1024 * 1024)
        .spawn(move || {
            on_export_stack(move || {
                let (info, record) = winbridge_update::journal::UpdateJournal::read_snapshot(
                    &copied_directory,
                    Some(&input.update_id),
                )
                .map_err(|e| e.to_string())?;
                let record = record.ok_or("Retained update missing")?;
                if record.update_id != input.update_id {
                    return Err("Retained update changed".into());
                }
                Ok((info.schema_version, record.revision))
            })
        })
        .unwrap()
        .join()
        .unwrap()
        .unwrap();
    assert_eq!(result.0, winbridge_update::journal::UPDATE_SCHEMA_VERSION);
    assert_eq!(
        winbridge_update::artifact::inspect_image(&database).unwrap(),
        before,
        "Read-only stack regression must not change the retained journal"
    );
    assert_eq!(
        winbridge_update::artifact::inspect_image(&input.directory.join("updates.sqlite-wal"))
            .unwrap(),
        wal
    );
    assert_eq!(
        winbridge_update::artifact::inspect_image(&input.directory.join("updates.sqlite-shm"))
            .unwrap(),
        shm
    );
    println!("BACKUP_STACK_READONLY schema={} revision={} callerStackBytes=1048576 ownerStackBytes=8388608 consistentCopy=true journalUnchanged=true runtimeApplied=false", result.0, result.1);
}
