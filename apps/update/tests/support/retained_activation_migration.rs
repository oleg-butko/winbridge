//! Shared fixed-profile native migrations over actual retained activation data.
#![cfg(windows)]
use rusqlite::{Connection, OpenFlags, OptionalExtension};
use serde::Deserialize;
use std::{
    fs,
    io::Write,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    time::Duration,
};
use winbridge_protocol::{
    update::UpdateSourcePin, ArtifactDescriptor, ArtifactRole, RuntimeImageEvidence,
};
use winbridge_update::{
    artifact,
    installed_set::{InstalledSetManifest, MANIFEST_NAME},
    journal::{UpdateJournal, UpdateJournalInfo, UPDATE_SCHEMA_VERSION},
    sha256,
};
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Reference {
    schema_version: u16,
    kind: String,
    reference_run: String,
    report_sha256: String,
    proof_sha256: String,
    source: UpdateSourcePin,
    image: RuntimeImageEvidence,
    descriptor: ArtifactDescriptor,
    manifest_sha256: String,
    update_id: String,
    activation_sha256: String,
    root_sha256: String,
    writer_sha256: String,
    service_sha256: Option<String>,
    controller_sha256: Option<String>,
    lifetime_sha256: Option<String>,
    finalization_sha256: Option<String>,
    keeper_sha256: Option<String>,
    current_journal: Option<UpdateJournalInfo>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Input {
    root: PathBuf,
    reference: Reference,
    proof: PathBuf,
}
fn rows(c: &Connection, profile: Profile) -> String {
    let mut q = c
        .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
        .unwrap();
    let names = q
        .query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let mut tables = vec![];
    for name in names {
        if name == "installation" || profile.tables().contains(&name.as_str()) {
            continue;
        }
        assert!(name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'));
        let mut q = c.prepare(&format!("SELECT * FROM {name}")).unwrap();
        let columns = q.column_count();
        let mut data = q
            .query_map([], |r| {
                (0..columns)
                    .map(|i| r.get::<_, rusqlite::types::Value>(i))
                    .collect::<Result<Vec<_>, _>>()
            })
            .unwrap()
            .map(|r| format!("{:?}", r.unwrap()))
            .collect::<Vec<_>>();
        data.sort();
        tables.push((name, data));
    }
    sha256(&serde_json::to_vec(&tables).unwrap())
}
fn bytes(directory: &Path) -> Vec<(String, Option<String>)> {
    ["updates.sqlite", "updates.sqlite-wal"]
        .into_iter()
        .map(|name| {
            let path = directory.join(name);
            let data = path.is_file().then(|| fs::read(path).unwrap());
            (
                name.into(),
                data.and_then(|b| {
                    if name.ends_with("-wal") && b.is_empty() {
                        None
                    } else {
                        Some(sha256(&b))
                    }
                }),
            )
        })
        .collect()
}
fn info(c: &Connection) -> UpdateJournalInfo {
    let (installation_id, scope_sha256, owner_epoch) = c
        .query_row(
            "SELECT installation,scope,epoch FROM installation WHERE singleton=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)?)),
        )
        .unwrap();
    UpdateJournalInfo {
        schema_version: c
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap(),
        installation_id,
        scope_sha256,
        owner_epoch: owner_epoch.try_into().unwrap(),
        active_update_id: c
            .query_row("SELECT id FROM updates WHERE active=1", [], |r| r.get(0))
            .optional()
            .unwrap(),
        last_sequence: c
            .query_row(
                "SELECT coalesce(max(sequence),0) FROM transitions",
                [],
                |r| r.get::<_, i64>(0),
            )
            .unwrap()
            .try_into()
            .unwrap(),
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Service19To20,
    Controller20To21,
    Lifetime21To22,
    Finalization22To23,
    Keeper23To24,
    Bootstrap24To25,
}
impl Profile {
    fn source_schema(self) -> u32 {
        match self {
            Self::Service19To20 => 19,
            Self::Controller20To21 => 20,
            Self::Lifetime21To22 => 21,
            Self::Finalization22To23 => 22,
            Self::Keeper23To24 => 23,
            Self::Bootstrap24To25 => 24,
        }
    }
    fn target_schema(self) -> u32 {
        self.source_schema() + 1
    }
    fn tables(self) -> &'static [&'static str] {
        match self {
            Self::Service19To20 => &[
                "activation_service_intents",
                "activation_service_records",
                "activation_service_history",
            ],
            Self::Controller20To21 => &[
                "activation_controller_intents",
                "activation_controller_records",
                "activation_controller_history",
            ],
            Self::Lifetime21To22 => &[
                "activation_lifetime_intents",
                "activation_lifetime_records",
                "activation_lifetime_history",
            ],
            Self::Finalization22To23 => &[
                "activation_finalization_intents",
                "activation_finalization_records",
                "activation_finalization_history",
            ],
            Self::Keeper23To24 => &["keeper_selections"],
            Self::Bootstrap24To25 => &["bootstrap_reservations"],
        }
    }
    fn kind(self) -> &'static str {
        match self {
            Self::Service19To20 => "activation_schema19_reference",
            Self::Controller20To21 => "activation_schema20_reference",
            Self::Lifetime21To22 => "activation_schema21_reference",
            Self::Finalization22To23 => "activation_schema22_reference",
            Self::Keeper23To24 => "activation_schema23_reference",
            Self::Bootstrap24To25 => "activation_schema24_reference",
        }
    }
    fn environment(self) -> &'static str {
        match self {
            Self::Service19To20 => "WINBRIDGE_SERVICE_MIGRATION_INPUT",
            Self::Controller20To21 => "WINBRIDGE_CONTROLLER_MIGRATION_INPUT",
            Self::Lifetime21To22 => "WINBRIDGE_LIFETIME_MIGRATION_INPUT",
            Self::Finalization22To23 => "WINBRIDGE_FINALIZATION_MIGRATION_INPUT",
            Self::Keeper23To24 => "WINBRIDGE_KEEPER_MIGRATION_INPUT",
            Self::Bootstrap24To25 => "WINBRIDGE_BOOTSTRAP_MIGRATION_INPUT",
        }
    }
}
pub fn run(profile: Profile) {
    assert_eq!(
        UPDATE_SCHEMA_VERSION,
        profile.target_schema(),
        "Use the exact pinned SDK for this historical profile; never relabel a migration"
    );
    let input: Input = serde_json::from_slice(
        &fs::read(std::env::var_os(profile.environment()).unwrap()).unwrap(),
    )
    .unwrap();
    let r = &input.reference;
    assert_eq!(r.schema_version, 1);
    assert_eq!(r.kind, profile.kind());
    assert!(!r.reference_run.is_empty());
    assert_eq!(r.report_sha256.len(), 64);
    let old_exe = Path::new(&r.image.path);
    let runtime = old_exe.parent().unwrap();
    winbridge_platform::require_safe_path(runtime).unwrap();
    winbridge_platform::require_local_disk(runtime).unwrap();
    let query = artifact::query_image(old_exe, ArtifactRole::Updater).unwrap();
    assert_eq!(query.image, r.image);
    assert_eq!(query.descriptor, r.descriptor);
    assert_eq!(
        query.descriptor.build.source_commit.as_ref(),
        Some(&r.source.source_commit)
    );
    assert_eq!(
        query.descriptor.build.source_manifest_sha256.as_ref(),
        Some(&r.source.manifest_sha256)
    );
    let manifest_file = runtime.join(MANIFEST_NAME);
    let manifest_evidence = artifact::inspect_image(&manifest_file).unwrap();
    assert_eq!(manifest_evidence.sha256, r.manifest_sha256);
    let manifest: InstalledSetManifest =
        serde_json::from_slice(&fs::read(&manifest_file).unwrap()).unwrap();
    let updater = manifest
        .artifacts
        .iter()
        .find(|a| a.name == "winbridge-update.exe")
        .unwrap();
    assert_eq!(updater.descriptor, r.descriptor);
    assert_eq!(updater.sha256, r.image.sha256);
    let source = runtime.join("update-state");
    let source_bytes = bytes(&source);
    let before = UpdateJournal::inspect(&source).unwrap();
    assert_eq!(before.schema_version, profile.source_schema());
    assert_eq!(before.installation_id, manifest.installation_id);
    assert_eq!(before.scope_sha256, manifest.scope_sha256);
    let activation = UpdateJournal::inspect_activation(&source, &r.update_id)
        .unwrap()
        .unwrap();
    assert_eq!(
        activation.revision,
        if profile == Profile::Service19To20 {
            6
        } else {
            7
        }
    );
    assert_eq!(
        activation.state,
        if profile == Profile::Service19To20 {
            winbridge_update::activation::ActivationState::StateOwned {}
        } else {
            winbridge_update::activation::ActivationState::LocalVerified {}
        }
    );
    let writer = UpdateJournal::inspect_activation_writer(&source, &r.update_id)
        .unwrap()
        .unwrap();
    assert_eq!(writer.revision, 1);
    assert!(matches!(
        writer.state,
        winbridge_update::activation::ActivationWriterState::Confirmed { .. }
    ));
    let writer_value = serde_json::to_value(&writer).unwrap();
    assert_eq!(
        sha256(&winbridge_protocol::canonical_evidence_json(&writer_value).unwrap()),
        r.writer_sha256
    );
    let retained_service =
        UpdateJournal::inspect_activation_service(&source, &r.update_id).unwrap();
    if profile.source_schema() >= 20 {
        let saved = retained_service
            .as_ref()
            .expect("Retained service confirmation missing");
        let winbridge_update::activation::service::ActivationServiceState::Confirmed { receipt } =
            &saved.state
        else {
            panic!("Retained service is not confirmed")
        };
        assert_eq!(activation.local.as_ref(), Some(&receipt.compatibility));
        assert_eq!(
            Some(sha256(
                &winbridge_protocol::canonical_evidence_json(&serde_json::to_value(saved).unwrap())
                    .unwrap()
            )),
            r.service_sha256
        );
    } else {
        assert!(retained_service.is_none() && r.service_sha256.is_none());
    }
    let retained_controller =
        UpdateJournal::inspect_activation_controller(&source, &r.update_id).unwrap();
    if profile.source_schema() >= 21 {
        let saved = retained_controller
            .as_ref()
            .expect("Actual21 controller history missing");
        assert!(matches!(
            saved.state,
            winbridge_update::activation::controller::ActivationControllerState::Confirmed { .. }
        ));
        assert_eq!(
            Some(sha256(
                &winbridge_protocol::canonical_evidence_json(&serde_json::to_value(saved).unwrap())
                    .unwrap()
            )),
            r.controller_sha256
        );
        if profile == Profile::Lifetime21To22 {
            assert!(
                UpdateJournal::inspect_activation_lifetime(&source, &r.update_id)
                    .unwrap()
                    .is_none()
            );
        }
    } else {
        assert!(retained_controller.is_none() && r.controller_sha256.is_none());
    }
    let retained_lifetime =
        UpdateJournal::inspect_activation_lifetime(&source, &r.update_id).unwrap();
    if profile.source_schema() >= 22 {
        let saved = retained_lifetime
            .as_ref()
            .expect("Actual22 confirmed lifetime missing");
        assert!(matches!(
            saved.state,
            winbridge_update::activation::lifetime::ActivationLifetimeState::Confirmed { .. }
        ));
        assert_eq!(
            Some(sha256(
                &winbridge_protocol::canonical_evidence_json(&serde_json::to_value(saved).unwrap())
                    .unwrap()
            )),
            r.lifetime_sha256
        );
        if profile == Profile::Finalization22To23 {
            assert!(
                UpdateJournal::inspect_activation_finalization(&source, &r.update_id)
                    .unwrap()
                    .is_none()
            );
        }
    } else {
        assert!(retained_lifetime.is_none() && r.lifetime_sha256.is_none());
    }
    let retained_finalization =
        UpdateJournal::inspect_activation_finalization(&source, &r.update_id).unwrap();
    if profile.source_schema() >= 23 {
        let fact = retained_finalization
            .as_ref()
            .expect("Actual23 finalization missing");
        assert!(matches!(
            fact.state,
            winbridge_update::activation::finalization::ActivationFinalizationState::Confirmed { .. }
        ));
        assert_eq!(
            r.finalization_sha256,
            Some(sha256(
                &winbridge_protocol::canonical_evidence_json(&serde_json::to_value(fact).unwrap())
                    .unwrap()
            ))
        );
    } else {
        assert!(retained_finalization.is_none() && r.finalization_sha256.is_none());
    }
    let retained_keeper = if profile == Profile::Bootstrap24To25 {
        assert_eq!(r.current_journal.as_ref(), Some(&before));
        let c = Connection::open_with_flags(
            source.join("updates.sqlite"),
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        let raw: String = c
            .query_row(
                "SELECT selection FROM keeper_selections WHERE update_id=?1",
                [&r.update_id],
                |v| v.get(0),
            )
            .unwrap();
        let keeper: winbridge_update::journal::KeeperSelection =
            serde_json::from_str(&raw).unwrap();
        keeper.validate().unwrap();
        assert_eq!(
            UpdateJournal::inspect_supervisor(&source, &keeper.selected.spec.launch_id).unwrap(),
            keeper.selected
        );
        assert!(
            keeper.selected.owner_epoch.unwrap() < before.owner_epoch,
            "Main31 acquired a later owner; never relabel the historical keeper epoch"
        );
        assert_eq!(
            r.keeper_sha256,
            Some(sha256(
                &winbridge_protocol::canonical_evidence_json(
                    &serde_json::to_value(&keeper).unwrap()
                )
                .unwrap()
            ))
        );
        Some(keeper)
    } else {
        assert!(r.keeper_sha256.is_none() && r.current_journal.is_none());
        None
    };
    let activation_value = serde_json::to_value(&activation).unwrap();
    assert_eq!(
        sha256(&winbridge_protocol::canonical_evidence_json(&activation_value).unwrap()),
        r.activation_sha256
    );
    let parent = UpdateJournal::read_snapshot(&source, Some(&r.update_id)).unwrap();
    let root_value = serde_json::to_value(parent.1.as_ref().unwrap()).unwrap();
    assert_eq!(
        parent.1.as_ref().unwrap().phase,
        if profile.source_schema() >= 23 {
            winbridge_protocol::update::UpdatePhase::Committed
        } else if profile == Profile::Service19To20 {
            winbridge_protocol::update::UpdatePhase::VerifyingLocal
        } else {
            winbridge_protocol::update::UpdatePhase::AwaitingController
        }
    );
    assert_eq!(
        sha256(&winbridge_protocol::canonical_evidence_json(&root_value).unwrap()),
        r.root_sha256
    );
    let supervisor =
        UpdateJournal::inspect_supervisor(&source, &activation.intent.source.launch_id).unwrap();
    let original = Connection::open_with_flags(
        source.join("updates.sqlite"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let rows_before = rows(&original, profile);
    fs::create_dir(&input.root).unwrap();
    let copied_runtime = input.root.join("runtime");
    fs::create_dir(&copied_runtime).unwrap();
    let copy = copied_runtime.join("update-state");
    fs::create_dir(&copy).unwrap();
    let copy_file = copy.join("updates.sqlite");
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&copy_file)
        .unwrap();
    file.sync_all().unwrap();
    drop(file);
    {
        let mut dest =
            Connection::open_with_flags(&copy_file, OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap();
        rusqlite::backup::Backup::new(&original, &mut dest)
            .unwrap()
            .run_to_completion(64, Duration::from_millis(10), None)
            .unwrap();
    }
    let mut journal = UpdateJournal::open(&copy, &before.scope_sha256).unwrap();
    let after = journal.info().unwrap();
    assert_eq!(after.schema_version, UPDATE_SCHEMA_VERSION);
    assert_eq!(after.owner_epoch, before.owner_epoch + 1);
    assert_eq!(after.installation_id, before.installation_id);
    assert_eq!(after.scope_sha256, before.scope_sha256);
    assert_eq!(after.last_sequence, before.last_sequence);
    assert_eq!(after.active_update_id, before.active_update_id);
    assert_eq!(
        UpdateJournal::inspect_activation(&copy, &r.update_id)
            .unwrap()
            .as_ref(),
        Some(&activation)
    );
    assert_eq!(
        UpdateJournal::read_snapshot(&copy, Some(&r.update_id))
            .unwrap()
            .1,
        parent.1
    );
    let inspected =
        Connection::open_with_flags(&copy_file, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    assert_eq!(
        UpdateJournal::inspect_activation_writer(&copy, &r.update_id)
            .unwrap()
            .as_ref(),
        Some(&writer)
    );
    assert_eq!(
        UpdateJournal::inspect_activation_service(&copy, &r.update_id).unwrap(),
        retained_service
    );
    assert_eq!(
        UpdateJournal::inspect_activation_controller(&copy, &r.update_id).unwrap(),
        retained_controller
    );
    assert_eq!(
        UpdateJournal::inspect_activation_lifetime(&copy, &r.update_id).unwrap(),
        retained_lifetime
    );
    if profile == Profile::Finalization22To23 {
        assert!(
            UpdateJournal::inspect_activation_finalization(&copy, &r.update_id)
                .unwrap()
                .is_none()
        );
    }
    assert_eq!(
        UpdateJournal::inspect_activation_finalization(&copy, &r.update_id).unwrap(),
        retained_finalization
    );
    if let Some(keeper) = &retained_keeper {
        assert_eq!(
            UpdateJournal::inspect_supervisor(&copy, &keeper.selected.spec.launch_id).unwrap(),
            keeper.selected
        );
    }
    let rows_after = rows(&inspected, profile);
    assert_eq!(rows_after, rows_before);
    let query = profile
        .tables()
        .iter()
        .map(|table| format!("(SELECT count(*) FROM {table})"))
        .collect::<Vec<_>>()
        .join("+");
    let gate_rows: i64 = inspected
        .query_row(&format!("SELECT {query}"), [], |r| r.get(0))
        .unwrap();
    assert_eq!(gate_rows, 0);
    let backups = fs::read_dir(&copy)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(&format!("updates-v{}-", profile.source_schema()))
                && p.extension().is_some_and(|e| e == "sqlite")
        })
        .collect::<Vec<_>>();
    assert_eq!(backups.len(), 1);
    let archived =
        Connection::open_with_flags(&backups[0], OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let backup_info = info(&archived);
    assert_eq!(backup_info, before);
    let backup_rows = rows(&archived, profile);
    assert_eq!(backup_rows, rows_before);
    assert_eq!(
        archived
            .query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    let owner = journal.acquire_owner().unwrap();
    let winbridge_update::runtime_replacement::RuntimeReplacementAdmission::Existing(existing) =
        journal
            .admit_runtime_replacement(&owner, &supervisor, None)
            .unwrap()
    else {
        panic!("Cold retained replacement may not recreate a fresh permit")
    };
    assert_eq!(
        Some(existing.as_ref()),
        UpdateJournal::inspect_runtime_replacement(&copy, &r.update_id)
            .unwrap()
            .as_ref()
    );
    assert_eq!(
        UpdateJournal::inspect_activation(&copy, &r.update_id)
            .unwrap()
            .as_ref(),
        Some(&activation)
    );
    assert_eq!(
        UpdateJournal::inspect_activation_writer(&copy, &r.update_id)
            .unwrap()
            .as_ref(),
        Some(&writer)
    );
    assert_eq!(
        UpdateJournal::inspect_activation_service(&copy, &r.update_id).unwrap(),
        retained_service
    );
    assert_eq!(
        UpdateJournal::inspect_activation_controller(&copy, &r.update_id).unwrap(),
        retained_controller
    );
    assert_eq!(
        UpdateJournal::inspect_activation_lifetime(&copy, &r.update_id).unwrap(),
        retained_lifetime
    );
    if profile == Profile::Finalization22To23 {
        assert!(
            UpdateJournal::inspect_activation_finalization(&copy, &r.update_id)
                .unwrap()
                .is_none()
        );
    }
    assert_eq!(rows(&inspected, profile), rows_before);
    let after_cold_observation = journal.info().unwrap();
    assert_eq!(after_cold_observation.owner_epoch, after.owner_epoch + 1);
    assert_eq!(after_cold_observation.last_sequence, after.last_sequence);
    assert_eq!(
        after_cold_observation.active_update_id,
        after.active_update_id
    );
    if profile == Profile::Lifetime21To22 {
        assert!(
            UpdateJournal::inspect_activation_controller_receiver(
                &copy,
                &r.update_id,
                &activation.intent.attempt_id,
                &activation.created.as_ref().unwrap().process,
            )
            .is_err(),
            "Retained21 metadata must not become a current22 receiver snapshot"
        );
    }
    let cold_resident = if profile.source_schema() >= 23 {
        assert_eq!(
            UpdateJournal::inspect_activation_finalization(&copy, &r.update_id).unwrap(),
            retained_finalization
        );
        let view =
            UpdateJournal::activation_finalization_snapshot(&copy, &r.update_id, false, None)
                .unwrap();
        assert_eq!(view.schema_version, 21);
        let cold = view.activation_finalization.as_ref().unwrap();
        assert_eq!(
            cold.phase,
            winbridge_protocol::update::ActivationFinalizationPhase::NoOriginalCustody
        );
        assert!(
            cold.original_custody_held.is_none()
                && cold.resident_process.is_none()
                && cold.delivery_attempted.is_none()
                && cold.observation.is_none()
        );
        assert_eq!(rows(&inspected, profile), rows_before);
        Some(view)
    } else if profile == Profile::Finalization22To23 {
        assert!(
            UpdateJournal::inspect_activation_lifetime_receiver(
                &copy,
                &r.update_id,
                &activation.intent.attempt_id,
                &activation.created.as_ref().unwrap().process
            )
            .is_err(),
            "Retained22 metadata must not become a current23 receiver"
        );
        let view =
            UpdateJournal::activation_resident_snapshot(&copy, &r.update_id, false, None).unwrap();
        assert_eq!(view.schema_version, 20);
        let resident = view.activation_resident.as_ref().unwrap();
        assert_eq!(
            resident.phase,
            winbridge_protocol::update::ActivationResidentPhase::NotResident
        );
        assert_eq!(
            resident.lifetime_command_id.as_deref(),
            retained_lifetime
                .as_ref()
                .map(|v| v.command.command_id.as_str())
        );
        assert!(
            resident.resident_process.is_none()
                && resident.process_alive.is_none()
                && resident.original_custody_held.is_none()
                && resident.observation.is_none()
        );
        assert_eq!(rows(&inspected, profile), rows_before);
        Some(view)
    } else {
        None
    };
    drop(owner);
    drop(journal);
    drop(inspected);
    drop(archived);
    let project = input.root.join("project");
    fs::create_dir(&project).unwrap();
    let worker = copied_runtime.join("worker.local.json");
    fs::write(&worker, b"{}").unwrap();
    let config = copied_runtime.join("update.local.json");
    fs::write(&config,serde_json::to_vec(&serde_json::json!({"schemaVersion":1,"sourceDirectory":project,"runtimeDirectory":copied_runtime,"workerConfigPath":worker})).unwrap()).unwrap();
    let unchanged = bytes(&copy);
    for operation in ["init", "status"] {
        let out = std::process::Command::new(old_exe)
            .creation_flags(0x08000000)
            .arg("--config")
            .arg(&config)
            .args(["journal", operation])
            .output()
            .unwrap();
        assert!(!out.status.success());
        assert!(String::from_utf8_lossy(&out.stderr).contains("UnsupportedSchema"));
        assert_eq!(bytes(&copy), unchanged);
    }
    drop(original);
    assert_eq!(bytes(&source), source_bytes);
    assert_eq!(UpdateJournal::inspect(&source).unwrap(), before);
    assert_eq!(artifact::inspect_image(old_exe).unwrap(), r.image);
    assert_eq!(
        artifact::inspect_image(&manifest_file).unwrap(),
        manifest_evidence
    );
    let proof_kind = match profile {
        Profile::Service19To20 => "activation_service_schema_migration_proof",
        Profile::Controller20To21 => "activation_controller_schema_migration_proof",
        Profile::Lifetime21To22 => "activation_lifetime_schema_migration_proof",
        Profile::Finalization22To23 => "activation_finalization_schema_migration_proof",
        Profile::Keeper23To24 => "activation_keeper_schema_migration_proof",
        Profile::Bootstrap24To25 => "activation_bootstrap_schema_migration_proof",
    };
    let mut proof = serde_json::json!({"schemaVersion":1,"kind":proof_kind,"passed":true,"platform":"windows","build":winbridge_build_identity::build_identity(),
        "referenceProofSha256":r.proof_sha256,"referenceReportSha256":r.report_sha256,"referenceImage":r.image,"referenceManifestSha256":r.manifest_sha256,
        "before":before,"after":after,"afterColdObservation":after_cold_observation,"backupInfo":backup_info,"retainedActivation":activation_value,"retainedRoot":root_value,"retainedWriter":writer_value,
        "rowsBefore":rows_before,"rowsAfter":rows_after,"backupRows":backup_rows,"gateRows":gate_rows,
        "sourceBytesUnchanged":true,"copyBytesUnchangedByOld":true,
        "noFreshReplacementPermit":true,"existingReplacementObserved":true,"migrationBackupVerified":true,"runtimeApplied":false,"installedRuntimeApplied":false,"windowsOpened":false});
    if profile == Profile::Service19To20 {
        proof["oldNineteenInitRefused"] = true.into();
        proof["oldNineteenStatusRefused"] = true.into();
        proof["noFreshServiceIntent"] = true.into();
    } else if profile == Profile::Controller20To21 {
        proof["oldTwentyInitRefused"] = true.into();
        proof["oldTwentyStatusRefused"] = true.into();
        proof["noFreshControllerIntent"] = true.into();
        proof["retainedService"] = serde_json::to_value(&retained_service).unwrap();
    } else if profile == Profile::Lifetime21To22 {
        proof["oldTwentyOneInitRefused"] = true.into();
        proof["oldTwentyOneStatusRefused"] = true.into();
        proof["noFreshLifetimeIntent"] = true.into();
        proof["oldControllerReceiverRefused"] = true.into();
        proof["retainedService"] = serde_json::to_value(&retained_service).unwrap();
        proof["retainedController"] = serde_json::to_value(&retained_controller).unwrap();
    } else if profile == Profile::Bootstrap24To25 {
        proof["oldTwentyFourInitRefused"] = true.into();
        proof["oldTwentyFourStatusRefused"] = true.into();
        proof["noFreshBootstrapReservation"] = true.into();
        proof["retainedService"] = serde_json::to_value(&retained_service).unwrap();
        proof["retainedController"] = serde_json::to_value(&retained_controller).unwrap();
        proof["retainedLifetime"] = serde_json::to_value(&retained_lifetime).unwrap();
        proof["retainedFinalization"] = serde_json::to_value(&retained_finalization).unwrap();
        proof["retainedKeeper"] = serde_json::to_value(&retained_keeper).unwrap();
        proof["coldFinalization"] = serde_json::to_value(&cold_resident).unwrap();
    } else if profile == Profile::Keeper23To24 {
        proof["oldTwentyThreeInitRefused"] = true.into();
        proof["oldTwentyThreeStatusRefused"] = true.into();
        proof["noFreshKeeperSelection"] = true.into();
        proof["retainedService"] = serde_json::to_value(&retained_service).unwrap();
        proof["retainedController"] = serde_json::to_value(&retained_controller).unwrap();
        proof["retainedLifetime"] = serde_json::to_value(&retained_lifetime).unwrap();
        proof["retainedFinalization"] = serde_json::to_value(&retained_finalization).unwrap();
        proof["coldFinalization"] = serde_json::to_value(&cold_resident).unwrap();
    } else {
        proof["oldTwentyTwoInitRefused"] = true.into();
        proof["oldTwentyTwoStatusRefused"] = true.into();
        proof["noFreshFinalizationIntent"] = true.into();
        proof["oldLifetimeReceiverRefused"] = true.into();
        proof["retainedService"] = serde_json::to_value(&retained_service).unwrap();
        proof["retainedController"] = serde_json::to_value(&retained_controller).unwrap();
        proof["retainedLifetime"] = serde_json::to_value(&retained_lifetime).unwrap();
        proof["coldResident"] = serde_json::to_value(&cold_resident).unwrap();
    }
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(input.proof)
        .unwrap();
    file.write_all(&serde_json::to_vec_pretty(&proof).unwrap())
        .unwrap();
    file.sync_all().unwrap();
}

#[test]
fn wrong_fixed_profile_refuses_before_loading_reference_or_touching_runtime() {
    for profile in [
        Profile::Service19To20,
        Profile::Controller20To21,
        Profile::Lifetime21To22,
        Profile::Finalization22To23,
        Profile::Keeper23To24,
        Profile::Bootstrap24To25,
    ] {
        if UPDATE_SCHEMA_VERSION != profile.target_schema() {
            let error = std::panic::catch_unwind(|| run(profile))
                .expect_err("Historical profile must refuse this SDK");
            let message = error
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| error.downcast_ref::<&str>().copied())
                .unwrap_or("");
            assert!(
                message.contains("Use the exact pinned SDK"),
                "Refusal must precede input/IO: {message}"
            );
        }
    }
}
