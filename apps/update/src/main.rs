use std::{
    path::{Path, PathBuf},
    process::ExitCode,
};

fn run() -> Result<bool, String> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args
        .first()
        .is_some_and(|arg| arg == "--bridge-reentry-support")
    {
        if args.len() != 1 {
            return Err(
                "Unsupported reentry query arguments; no configuration or work executed".into(),
            );
        }
        println!(
            "{}",
            serde_json::to_string(&winbridge_update::bootstrap_support::current_reentry()?)
                .map_err(|e| e.to_string())?
        );
        return Ok(true);
    }
    if args.first().is_some_and(|arg| arg == "--bootstrap-support") {
        if args.len() != 1 {
            return Err(
                "Unsupported bootstrap query arguments; no configuration or work executed".into(),
            );
        }
        println!(
            "{}",
            serde_json::to_string(&winbridge_update::bootstrap_support::current()?)
                .map_err(|e| e.to_string())?
        );
        return Ok(true);
    }
    if args.first().is_some_and(|arg| arg == "--runtime-support") {
        if args.len() != 1 {
            return Err(
                "Unsupported updater support arguments; no configuration or work executed".into(),
            );
        }
        println!(
            "{}",
            serde_json::to_string(&winbridge_update::updater_support::current()?)
                .map_err(|e| e.to_string())?
        );
        return Ok(true);
    }
    if args.first().is_some_and(|arg| arg == "desktop-support") {
        let [_, image] = args.as_slice() else {
            return Err("desktop-support requires exactly one absolute image path; no configuration or work executed".into());
        };
        let report = winbridge_update::desktop_support::inspect_path(Path::new(image))?;
        println!(
            "{}",
            serde_json::to_string(&report).map_err(|error| error.to_string())?
        );
        return Ok(true);
    }
    if args
        .first()
        .is_some_and(|arg| arg == "desktop-background-support")
    {
        let [_, image] = args.as_slice() else {
            return Err(
                "desktop-background-support requires exactly one absolute image path".into(),
            );
        };
        println!(
            "{}",
            winbridge_update::desktop_support::supports_background_start(Path::new(image))?
        );
        return Ok(true);
    }
    if let [op, image, sha, config, config_sha] = args.as_slice() {
        if op == "check-worker-config" {
            let report = winbridge_update::worker_compatibility::inspect_config(
                Path::new(image),
                sha,
                Path::new(config),
                config_sha,
            )?;
            println!(
                "{}",
                serde_json::to_string(&report).map_err(|e| e.to_string())?
            );
            return Ok(true);
        }
    }
    if let [op, image, sha, directory, worker_schema, updater_schema] = args.as_slice() {
        if op == "rehearse-worker" {
            let proof = winbridge_update::worker_rehearsal::inspect(
                Path::new(image),
                sha,
                Path::new(directory),
                worker_schema.parse().map_err(|_| "Invalid worker schema")?,
                updater_schema
                    .parse()
                    .map_err(|_| "Invalid updater schema")?,
            )?;
            println!(
                "{}",
                serde_json::to_string(&proof).map_err(|e| e.to_string())?
            );
            return Ok(true);
        }
    }
    if let [op, source, manifest, stage, report_sha256] = args.as_slice() {
        if op == "inspect-candidate-files" {
            let inspection = winbridge_update::candidate_artifacts::inspect_candidate_files(
                Path::new(source),
                manifest,
                Path::new(stage),
                report_sha256,
            )?;
            println!(
                "{}",
                serde_json::to_string(&inspection).map_err(|e| e.to_string())?
            );
            return Ok(true);
        }
    }
    if let [op, image, role] = args.as_slice() {
        if op == "artifact-query" {
            let role = match role.as_str() {
                "worker" => winbridge_protocol::ArtifactRole::Worker,
                "fixture" => winbridge_protocol::ArtifactRole::Fixture,
                "desktop" => winbridge_protocol::ArtifactRole::Desktop,
                "updater" => winbridge_protocol::ArtifactRole::Updater,
                _ => return Err("Unknown artifact role".into()),
            };
            let report = winbridge_update::artifact::query_image(Path::new(image), role)?;
            println!(
                "{}",
                serde_json::to_string(&report).map_err(|e| e.to_string())?
            );
            return Ok(true);
        }
    }
    if args == ["--build-info"] {
        println!(
            "{}",
            serde_json::to_string(&winbridge_build_identity::build_identity())
                .map_err(|e| e.to_string())?
        );
        return Ok(true);
    }
    if args.first().is_some_and(|arg| arg == "--artifact-info") {
        if args.len() != 1 {
            return Err(
                "Unsupported artifact query arguments; no configuration or work executed".into(),
            );
        }
        println!(
            "{}",
            serde_json::to_string(&winbridge_build_identity::artifact_descriptor(
                winbridge_protocol::ArtifactRole::Updater
            ))
            .map_err(|e| e.to_string())?
        );
        return Ok(true);
    }
    if args.is_empty() || args == ["--help"] || args == ["-h"] {
        println!("WinBridge updater — preparation and update journal\n  desktop-support ABSOLUTE_IMAGE (readonly marker-gated desktop contracts; null if unsupported; no exit authority)\n  check-worker-config IMAGE IMAGE_SHA CONFIG CONFIG_SHA (readonly candidate config compatibility)\n  rehearse-worker IMAGE SHA256 NEW_ABSOLUTE_DIRECTORY WORKER_SCHEMA UPDATER_SCHEMA (isolated diagnostic; creates fresh state, no install authority)\n  --build-info (readonly identity; no configuration required)\n  --bootstrap-support (readonly bootstrap contracts; no config/journal or launch authority)\n  --runtime-support (readonly contracts/build flavor; no configuration or install authority)\n  inspect-candidate-files ABSOLUTE_SOURCE MANIFEST_SHA256 ABSOLUTE_STAGING REPORT_SHA256 (readonly files; no journal/install authority)\n  verify-source ABSOLUTE_DIRECTORY EXPECTED_MANIFEST_SHA256\n  verify-source-timing ABSOLUTE_DIRECTORY EXPECTED_MANIFEST_SHA256 (readonly stage breakdown)\n  verify-archive ABSOLUTE_ZIP ARCHIVE_SHA256 MANIFEST_SHA256\n  [--config PATH] plan ABSOLUTE_INCOMING_DIRECTORY EXPECTED_MANIFEST_SHA256\n  [--config PATH] journal init\n  [--config PATH] journal status [UPDATE_ID]\n  [--config PATH] journal verify-previous-runtime UPDATE_ID (readonly check of the archived files)\n  [--config PATH] journal retire-unstarted UPDATE_ID IDEMPOTENCY_KEY (offline; Requested only; preserves both journals)\n  [--config PATH] journal desktop-status UPDATE_ID (readonly result independent of worker)\n  [--config PATH] journal desktop-timing UPDATE_ID (readonly Save/Exit chronology)\n  [--config PATH] journal publish-desktop-status (refresh desktop presentation from the local journal)\n  [--config PATH] journal build-status UPDATE_ID_OR_ATTEMPT_ID\n  [--config PATH] journal supervisor-status UPDATE_ID_OR_LAUNCH_ID\n  [--config PATH] journal source-status UPDATE_ID [OFFSET] [LIMIT]\n  [--config PATH] journal source-inspect UPDATE_ID [OFFSET] [LIMIT]\nDefault config: winbridge-update.local.json beside this executable.\nSupervisor internal entry is gated by a durable launch and is not a user update command. Public metadata operations initialize the journal or publish its desktop status. Source apply, shutdown and experimental runtime replacement require trusted internal drivers. Ordinary installation uses the explicitly opted-in worker update-info/update commands; this executable has no direct installation command.");
        #[cfg(windows)]
        println!("Windows Standard recovery preparation:\n  --config PATH journal inspect-released-recovery UPDATE_ID (readonly V8 release delta only, no Active proof or rollback)\n  --config PATH journal inspect-unfinalized-recovery UPDATE_ID (readonly original graph and data comparison; no recovery authority)\n  --config PATH journal prepare-rollback-checkpoint KEY ZIP SHA256 NEW_DIRECTORY");
        return Ok(true);
    }
    let config_path = if args.first().is_some_and(|a| a == "--config") {
        if args.len() < 3 {
            return Err("--config requires a file and operation".into());
        }
        let path = PathBuf::from(args.remove(1));
        args.remove(0);
        path
    } else {
        std::env::current_exe()
            .map_err(|e| e.to_string())?
            .with_file_name("winbridge-update.local.json")
    };
    match args.as_slice() {
        [op, session, launch, token]
            if op == winbridge_update::bootstrap::BRIDGE_INTERNAL_OPERATION =>
        {
            winbridge_update::bootstrap::run_bridge_internal(&config_path, session, launch, token)?;
            Ok(true)
        }
        [op, action, id, key] if op == "journal" && action == "retire-unstarted" => {
            let config = winbridge_update::load_config(&config_path)?;
            let report = winbridge_update::unstarted_recovery::retire(&config, id, key)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(true)
        }
        [op, action, id] if op == "journal" && action == "verify-previous-runtime" => {
            let config = winbridge_update::load_config(&config_path)?;
            let files = winbridge_update::runtime_preimages::pin_saved_runtime(&config, id)?;
            let report = serde_json::json!({
                "kind": "verified_previous_runtime",
                "readOnly": true,
                "updateId": id,
                "installedSet": files.observation(),
            });
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(true)
        }
        #[cfg(windows)]
        [op, action, key, archive, sha, directory]
            if op == "journal" && action == "prepare-rollback-checkpoint" =>
        {
            let config = winbridge_update::load_config(&config_path)?;
            let report = winbridge_update::runtime_replacement::prepare_rollback_checkpoint(
                &config,
                key,
                Path::new(archive),
                sha,
                Path::new(directory),
            )?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(true)
        }
        #[cfg(all(windows, feature = "update-validation"))]
        [op, action, id, source @ ..]
            if op == "journal" && action == "restore-runtime-files-fixture" =>
        {
            let source = match source {
                [] => None,
                [archive, sha] => Some((Path::new(archive), sha.as_str())),
                _ => return Err("Expected an optional previous source ZIP and its SHA-256".into()),
            };
            let config = winbridge_update::load_config(&config_path)?;
            if config.schema_version != 3 || config.installation.is_some() {
                return Err(
                    "Runtime file restore validation requires an isolated schema3 fixture".into(),
                );
            }
            let report =
                winbridge_update::runtime_replacement::restore_runtime_files(&config, id, source)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(true)
        }
        [op, action, id] if op == "journal" && action == "build-status" => {
            let config = winbridge_update::load_config(&config_path)?;
            let dir = config.runtime_directory.join("update-state");
            let info = winbridge_update::journal::UpdateJournal::inspect(&dir)
                .map_err(|e| e.to_string())?;
            if info.scope_sha256 != winbridge_update::installation_scope(&config)? {
                return Err("Build journal belongs to another installation".into());
            }
            println!(
                "{}",
                serde_json::to_string_pretty(&winbridge_update::build::inspect_build(&dir, id)?)
                    .map_err(|e| e.to_string())?
            );
            Ok(true)
        }
        [op, action] if op == "journal" && action == "publish-desktop-status" => {
            let config = winbridge_update::load_config(&config_path)?;
            let status = winbridge_update::journal::UpdateJournal::publish_desktop_status(
                &config.runtime_directory.join("update-state"),
                &winbridge_update::installation_scope(&config)?,
            )
            .map_err(|error| error.to_string())?;
            println!(
                "{}",
                serde_json::to_string(&status).map_err(|error| error.to_string())?
            );
            Ok(true)
        }
        [op, action, id] if op == "journal" && action == "desktop-status" => {
            let config = winbridge_update::load_config(&config_path)?;
            let status = winbridge_update::journal::UpdateJournal::inspect_desktop_status(
                &config.runtime_directory.join("update-state"),
                &winbridge_update::installation_scope(&config)?,
                id,
            )
            .map_err(|error| error.to_string())?;
            println!(
                "{}",
                serde_json::to_string(&status).map_err(|error| error.to_string())?
            );
            Ok(true)
        }
        [op, action, id] if op == "journal" && action == "desktop-timing" => {
            let config = winbridge_update::load_config(&config_path)?;
            let timing = winbridge_update::journal::UpdateJournal::inspect_desktop_timing(
                &config.runtime_directory.join("update-state"),
                &winbridge_update::installation_scope(&config)?,
                id,
            )
            .map_err(|error| error.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&timing).map_err(|e| e.to_string())?
            );
            Ok(true)
        }
        #[cfg(windows)]
        [op, action, id] if op == "journal" && action == "inspect-released-recovery" => {
            let config = winbridge_update::load_config(&config_path)?;
            let report =
                winbridge_update::runtime_replacement::inspect_released_standard(&config, id)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(true)
        }
        #[cfg(windows)]
        [op, action, id] if op == "journal" && action == "inspect-unfinalized-recovery" => {
            let config = winbridge_update::load_config(&config_path)?;
            let report =
                winbridge_update::runtime_replacement::inspect_unfinalized_standard(&config, id)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(true)
        }
        [op, action, id] if op == "journal" && action == "supervisor-status" => {
            let config = winbridge_update::load_config(&config_path)?;
            let dir = config.runtime_directory.join("update-state");
            let info = winbridge_update::journal::UpdateJournal::inspect(&dir)
                .map_err(|e| e.to_string())?;
            if info.scope_sha256 != winbridge_update::installation_scope(&config)? {
                return Err("Supervisor journal belongs to another installation".into());
            }
            println!(
                "{}",
                serde_json::to_string_pretty(&winbridge_update::supervisor::inspect(&dir, id)?)
                    .map_err(|e| e.to_string())?
            );
            Ok(true)
        }
        [op, id, token] if op == "supervisor-internal" => {
            // Debug mailbox/serde frames must not share the Windows Main stack
            // with this CLI's other command branches. One updater owner gets a
            // bounded dedicated stack; no global thread/environment setting.
            let (id, token) = (id.clone(), token.clone());
            std::thread::Builder::new()
                .name("winbridge-update-owner".into())
                .stack_size(8 * 1024 * 1024)
                .spawn(move || {
                    tokio::runtime::Runtime::new()
                        .map_err(|e| e.to_string())?
                        .block_on(winbridge_update::supervisor::run(&config_path, &id, &token))
                })
                .map_err(|e| format!("Cannot create updater owner thread: {e}"))?
                .join()
                .map_err(|_| "Updater owner thread failed; preserve journal and barrier")??;
            Ok(true)
        }
        [op, action, id, paging @ ..]
            if op == "journal"
                && matches!(action.as_str(), "source-status" | "source-inspect")
                && paging.len() <= 2 =>
        {
            let config = winbridge_update::load_config(&config_path)?;
            let directory = config.runtime_directory.join("update-state");
            let info = winbridge_update::journal::UpdateJournal::inspect(&directory)
                .map_err(|e| e.to_string())?;
            if info.scope_sha256 != winbridge_update::installation_scope(&config)? {
                return Err("Source journal belongs to another installation".into());
            }
            let offset = paging
                .first()
                .map(|s| s.parse::<u32>())
                .transpose()
                .map_err(|_| "Invalid source offset")?
                .unwrap_or(0);
            let limit = paging
                .get(1)
                .map(|s| s.parse::<u16>())
                .transpose()
                .map_err(|_| "Invalid source limit")?
                .unwrap_or(100);
            let value = if action == "source-status" {
                serde_json::to_value(
                    winbridge_update::journal::UpdateJournal::read_source_status(
                        &directory, id, offset, limit,
                    )
                    .map_err(|e| e.to_string())?,
                )
            } else {
                serde_json::to_value(winbridge_update::source::inspect_source(
                    &directory, id, offset, limit,
                )?)
            }
            .map_err(|e| e.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?
            );
            Ok(true)
        }
        [op, path, archive_hash, manifest_hash] if op == "verify-archive" => {
            let result = winbridge_update::archive::verify_archive(
                Path::new(path),
                archive_hash,
                manifest_hash,
            )?;
            println!(
                "{}",
                serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?
            );
            Ok(true)
        }
        [op, directory, hash] if op == "verify-source-timing" => {
            let result = winbridge_update::source_diagnostics::inspect(Path::new(directory), hash);
            println!(
                "{}",
                serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?
            );
            Ok(result.passed)
        }
        [op, directory, hash] if op == "verify-source" => {
            let result = winbridge_update::verify_source(Path::new(directory), hash)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?
            );
            Ok(true)
        }
        [op, directory, hash] if op == "plan" => {
            let config = winbridge_update::load_config(&config_path)?;
            let result = winbridge_update::source_plan(&config, Path::new(directory), hash)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?
            );
            Ok(result.plan.can_apply)
        }
        [op, action, tail @ ..]
            if op == "journal"
                && ((action == "init" && tail.is_empty())
                    || (action == "status" && tail.len() <= 1)) =>
        {
            let config = winbridge_update::load_config(&config_path)?;
            let scope = winbridge_update::installation_scope(&config)?;
            let directory = config.runtime_directory.join("update-state");
            use winbridge_update::journal::{JournalStatus, UpdateJournal};
            let status = if action == "init" {
                let mut store =
                    UpdateJournal::open(&directory, &scope).map_err(|e| e.to_string())?;
                JournalStatus {
                    info: store.info().map_err(|e| e.to_string())?,
                    update: None,
                    activation_progress: None,
                }
            } else {
                UpdateJournal::read_status(&directory, tail.first().map(String::as_str))
                    .map_err(|e| e.to_string())?
            };
            if status.info.scope_sha256 != scope {
                return Err("Update journal belongs to different installation paths".into());
            }
            let applied = winbridge_update::runtime_replacement::applied_observation(
                status.update.as_ref().map(|r| r.phase),
            );
            let mut reply = serde_json::json!({
                "schemaVersion": 2, "kind": "update_journal", "readOnly": action == "status",
                "runtimeApplied": applied, "info": status.info, "update": status.update,
            });
            if let Some(stage) = status.activation_progress {
                reply["activationProgress"] = serde_json::json!(stage);
            }
            println!(
                "{}",
                serde_json::to_string_pretty(&reply).map_err(|e| e.to_string())?
            );
            Ok(true)
        }
        _ => Err(
            "Unsupported operation; see --help. Public runtime installation is disabled.".into(),
        ),
    }
}
fn main() -> ExitCode {
    // The CLI can read the same complete committed graph as the native owner.
    // Keep it off the small Windows initial stack, without global stack flags.
    let result = std::thread::Builder::new()
        .name("winbridge-update-command".into())
        .stack_size(8 * 1024 * 1024)
        .spawn(main_inner)
        .map_err(|e| format!("Cannot create updater command thread: {e}"))
        .and_then(|thread| {
            thread
                .join()
                .map_err(|_| "Updater command panicked; preserve the original attempt".to_owned())
        });
    match result {
        Ok(code) => code,
        Err(message) => {
            eprintln!(
                "{}",
                serde_json::json!({"schemaVersion":1,"kind":"error","message":message})
            );
            ExitCode::FAILURE
        }
    }
}

fn main_inner() -> ExitCode {
    winbridge_build_identity::build_identity();
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(2),
        Err(message) => {
            eprintln!(
                "{}",
                serde_json::json!({"schemaVersion":1,"kind":"error","message":message})
            );
            ExitCode::FAILURE
        }
    }
}
