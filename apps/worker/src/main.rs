use std::{path::Path, process::ExitCode};
use winbridge_core::config::WorkerConfig;
use winbridge_protocol::{LocalRequest, LocalResponse};

// Full committed activation graphs need the same bounded stack as the native
// activation owner. This also covers normal restart and management handlers.
const COMMAND_STACK_BYTES: usize = 8 * 1024 * 1024;

fn main() -> ExitCode {
    std::hint::black_box(winbridge_protocol::update::WORKER_SAVE_300_MARKER);
    std::hint::black_box(winbridge_protocol::update::WORKER_SAVE_600_MARKER);
    let result = std::thread::Builder::new()
        .name("winbridge-worker-command".into())
        .stack_size(COMMAND_STACK_BYTES)
        .spawn(main_inner)
        .map_err(|e| format!("Cannot create worker command thread: {e}"))
        .and_then(|thread| {
            thread
                .join()
                .map_err(|_| "Worker command panicked; preserve the original attempt".to_owned())
        });
    match result {
        Ok(code) => code,
        Err(error) => {
            eprintln!("WinBridge: {error}");
            ExitCode::FAILURE
        }
    }
}

fn main_inner() -> ExitCode {
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_stack_size(COMMAND_STACK_BYTES)
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("WinBridge: Cannot create worker runtime: {error}");
            return ExitCode::FAILURE;
        }
    };
    runtime.block_on(command())
}

async fn command() -> ExitCode {
    winbridge_build_identity::build_identity();
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("WinBridge: {error}");
            ExitCode::FAILURE
        }
    }
}
async fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args == ["--version"] || args == ["-V"] {
        let build = winbridge_build_identity::build_identity();
        println!(
            "WinBridge worker {} (source {}; dirty {}; build {})",
            env!("CARGO_PKG_VERSION"),
            build.source_commit.as_deref().unwrap_or("unknown"),
            build.source_dirty,
            build.build_id
        );
        return Ok(());
    }
    if args.first().is_some_and(|arg| {
        arg == "--activation-startup-support" || arg == "--activation-startup-support-v2"
    }) {
        if args.len() != 1 {
            return Err(
                "Use --activation-startup-support or --activation-startup-support-v2 without arguments; no configuration opened"
                    .into(),
            );
        }
        let marker = if args[0] == "--activation-startup-support-v2" {
            winbridge_update::activation::STARTUP_BUDGET_MARKER_V2
        } else {
            winbridge_update::activation::STARTUP_BUDGET_MARKER
        };
        println!("{marker}");
        return Ok(());
    }
    if args.first().is_some_and(|arg| arg == "--activate-update") {
        if let [_, config, update, attempt] = args.as_slice() {
            #[cfg(all(windows, feature = "update-validation"))]
            {
                // The normal fixture Main owns this input. A successor has a
                // different loaded build, source baseline and update ID; it
                // must not inject the predecessor's backup faults or rebind
                // its original runtime reservation. Keep the separate
                // generation-aware bootstrap/finalization hooks intact.
                std::env::remove_var("WINBRIDGE_SHUTDOWN_MAIN_INPUT");
                std::env::remove_var("WINBRIDGE_SHUTDOWN_MAIN_INPUT_SHA256");
            }
            return winbridge_worker::activation::run(Path::new(config), update, attempt);
        }
        return Err("Use --activate-update ABSOLUTE_CONFIG UPDATE_ID ATTEMPT_ID; private parent handshake required, no normal startup".into());
    }
    if args
        .first()
        .is_some_and(|arg| arg == "--export-update-state")
    {
        if let [_, path, sha] = args.as_slice() {
            let report = winbridge_worker::state_backup_export::export(Path::new(path), sha)?;
            println!(
                "{}",
                serde_json::to_string(&report).map_err(|e| e.to_string())?
            );
            return Ok(());
        }
        return Err("Use --export-update-state ABSOLUTE_INPUT_JSON SHA256; exact saved attempt required, no normal worker startup".into());
    }
    if args
        .first()
        .is_some_and(|arg| arg == "--inspect-update-shutdown")
    {
        if let [_, path, sha] = args.as_slice() {
            let report = winbridge_worker::shutdown_inspection::inspect(Path::new(path), sha)?;
            println!(
                "{}",
                serde_json::to_string(&report).map_err(|e| e.to_string())?
            );
            return Ok(());
        }
        return Err(
            "Use --inspect-update-shutdown ABSOLUTE_INPUT_JSON SHA256; readonly, no worker startup"
                .into(),
        );
    }
    if args
        .first()
        .is_some_and(|arg| arg == "--check-update-config")
    {
        if let [_, path, sha] = args.as_slice() {
            let report = winbridge_worker::compatibility::check_config(Path::new(path), sha)?;
            println!(
                "{}",
                serde_json::to_string(&report).map_err(|e| e.to_string())?
            );
            return Ok(());
        }
        return Err("Use --check-update-config ABSOLUTE_CONFIG SHA256; no journal opened".into());
    }
    if args.first().is_some_and(|arg| arg == "--rehearsal") {
        if let [_, directory] = args.as_slice() {
            let report = winbridge_worker::rehearsal::run(Path::new(directory)).await?;
            println!(
                "{}",
                serde_json::to_string(&report).map_err(|e| e.to_string())?
            );
            return Ok(());
        }
        return Err(
            "Use --rehearsal NEW_ABSOLUTE_DIRECTORY; production config is never accepted".into(),
        );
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
                winbridge_protocol::ArtifactRole::Worker
            ))
            .map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    if args.is_empty() || args == ["--help"] || args == ["-h"] {
        println!("WinBridge worker — local command service\n  --version | -V (no configuration; build identity)\n  --artifact-info (JSON artifact identity; no configuration)\n  --check-update-config ABSOLUTE_CONFIG SHA256 (readonly; no journal)\n  --rehearsal NEW_ABSOLUTE_DIRECTORY (fresh isolated diagnostic, no production config)\n  --describe\n  --config PATH validate\n  --config PATH verify-runtime (read-only; no journal/scheduler)\n  --config PATH serve\n  --config PATH serve-recovery (read-only; persistent execution block)\n  --config PATH prepare-recovery NEW_DIRECTORY (archive/new pair; stays blocked)\n  --config PATH activate-recovery (prepared target config; physical check required)\n  --config PATH update-info (Windows; explicit installed policy required)\n  --config PATH update REQUEST.json | update-status KEY | update-abort KEY (Windows; same accepted attempt, no automatic replay)\n  --config PATH info | list\n  --config PATH operations REQUEST.json (readonly; pinned journal scope)\n  --config PATH invoke-v2 ENVELOPE.json (caller-pinned context; no fallback)\n  --config PATH submit REQUEST.json\n  --config PATH attention REQUEST.json | attention-list [AFTER_SEQUENCE] | attention-history [AFTER_SEQUENCE] | ack-attention ID\n  --config PATH attention-events [AFTER_SEQUENCE] | attention-events-history [AFTER_SEQUENCE] | ack-attention-event ID\n  --config PATH history QUERY.json | diagnostic REQUEST.json | storage-usage\n  --config PATH import-delta REQUEST.json\n  --config PATH import REQUEST.json | imports | get-import ID | cancel-import ID\n  --config PATH preview PROJECT SNAPSHOT\n  --config PATH snapshots PROJECT [OFFSET]\n  --config PATH workflow REQUEST.json | workflows | get-workflow ID | cancel-workflow ID\n  --config PATH applications | get-application ID | stop-application ID | log ID [CURSOR.json]\n  --config PATH get TASK_ID\n  --config PATH output TASK_ID [AFTER_SEQUENCE]\n  --config PATH cancel TASK_ID\nRuntime data stays in stateDirectory; UI/client exit does not cancel tasks.");
        #[cfg(windows)]
        println!("For a confirmed update on an older installed runtime:\n  --config PATH reconcile-completed-restart RUNTIME UPDATE_ID");
        #[cfg(windows)]
        println!("For offline recovery of the original interrupted Standard replacement:\n  --config PATH rollback-released-test RUNTIME UPDATE_ID SNAPSHOT SHA256 (TEST-205 only, original V8 indeterminate and Release persisted, all owners gone)\n  --config PATH inspect-partial-replacement RUNTIME UPDATE_ID SNAPSHOT SHA256 (offline Replacing inspection only; no rollback authority)\n  --config PATH rollback-interrupted-standard RUNTIME UPDATE_ID SNAPSHOT SHA256\n  --config PATH rollback-unfinalized-standard RUNTIME UPDATE_ID SNAPSHOT SHA256 (AwaitingController only; confirmed writer/lifetime, no finalization, all owned processes gone; preserves current DB authority)");
        return Ok(());
    }
    if args == ["--describe"] {
        let mut descriptor = winbridge_core::descriptor(winbridge_protocol::Component::Worker);
        descriptor.scaffold = false;
        descriptor.implemented_capabilities = vec![
            winbridge_protocol::Capability::TaskSubmit,
            winbridge_protocol::Capability::TaskCancel,
            winbridge_protocol::Capability::WorkspaceImport,
            winbridge_protocol::Capability::WorkspaceDelta,
            winbridge_protocol::Capability::LogRead,
            winbridge_protocol::Capability::AttentionRequest,
            winbridge_protocol::Capability::AttentionTargets,
            winbridge_protocol::Capability::HistoryRead,
        ];
        descriptor.planned_capabilities = vec![];
        println!(
            "{}",
            serde_json::to_string_pretty(&descriptor).map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    if args.len() < 3 || args[0] != "--config" {
        return Err("use --config PATH followed by an operation; see --help".into());
    }
    let config = WorkerConfig::load(Path::new(&args[1]))?;
    let operation = &args[2..];
    match operation {
        [name, path] if name == "operations" => {
            let request: winbridge_protocol::OperationPageRequest =
                serde_json::from_slice(&winbridge_workspace_sync::read_bounded(
                    Path::new(path),
                    winbridge_transport::MAX_FRAME_BYTES as u64,
                )?)
                .map_err(|e| e.to_string())?;
            let endpoint =
                winbridge_transport::endpoint(&config.state_directory, &config.instance_id)
                    .map_err(|e| e.to_string())?;
            let page = winbridge_transport::operation_page(&endpoint, &request).await?;
            println!(
                "{}",
                serde_json::to_string_pretty(&page).map_err(|e| e.to_string())?
            );
            Ok(())
        }
        [name, path] if name == "prepare-recovery" => {
            let prepared = winbridge_worker::prepare_recovery(&config, Path::new(path))?;
            println!(
                "{}",
                serde_json::to_string_pretty(&prepared).map_err(|e| e.to_string())?
            );
            Ok(())
        }
        [name] if name == "activate-recovery" => {
            let receipt = winbridge_worker::activate_recovery(&config)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&receipt).map_err(|e| e.to_string())?
            );
            Ok(())
        }
        [name, path] if name == "invoke-v2" => {
            let request: winbridge_protocol::FencedRequest =
                serde_json::from_slice(&winbridge_workspace_sync::read_bounded(
                    Path::new(path),
                    winbridge_transport::MAX_FRAME_BYTES as u64,
                )?)
                .map_err(|_| "Invalid contract-2 request JSON")?;
            let endpoint =
                winbridge_transport::endpoint(&config.state_directory, &config.instance_id)
                    .map_err(|e| e.to_string())?;
            let response = winbridge_transport::call_fenced(&endpoint, &request)
                .await
                .map_err(|e| {
                    format!(
                        "Contract-2 request unconfirmed: {e}; retain the same request context/key"
                    )
                })?;
            println!(
                "{}",
                serde_json::to_string(&response).map_err(|e| e.to_string())?
            );
            if let LocalResponse::Error { message } = response.response {
                return Err(message);
            }
            Ok(())
        }
        #[cfg(windows)]
        [name] if name == "update-info" => {
            management(
                &config,
                &args[1],
                winbridge_protocol::update::UpdateManagementCommand::Inspect,
            )
            .await
        }
        #[cfg(windows)]
        [name, path] if name == "update" => {
            let update = serde_json::from_slice(&winbridge_workspace_sync::read_bounded(
                Path::new(path),
                32768,
            )?)
            .map_err(|_| "Invalid managed update request JSON/fields")?;
            management(
                &config,
                &args[1],
                winbridge_protocol::update::UpdateManagementCommand::Start { update },
            )
            .await
        }
        #[cfg(windows)]
        [name, key] if name == "update-status" || name == "update-abort" => {
            let command = if name == "update-status" {
                winbridge_protocol::update::UpdateManagementCommand::Observe { key: key.clone() }
            } else {
                winbridge_protocol::update::UpdateManagementCommand::AbortBeforeCutover {
                    key: key.clone(),
                }
            };
            management(&config, &args[1], command).await
        }
        [name] if name == "validate" => {
            let connections = config
                .worker
                .topology()?
                .map(|t| {
                    t.controllers
                        .iter()
                        .map(|p| format!("{}={}", p.id, p.url))
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_else(|| "disabled".into());
            println!("Valid config: instance {}, {} project(s); controller connections {}; snapshot import available when delivery is configured", config.instance_id, config.projects.len(), connections);
            Ok(())
        }
        #[cfg(windows)]
        [name, runtime, id] if name == "reconcile-completed-restart" => {
            let archive = winbridge_worker::reconcile_installed_restart(
                Path::new(&args[1]),
                Path::new(runtime),
                Some(id),
            )?
            .ok_or("Expected the exact completed guard to be archived")?;
            println!(
                "{}",
                serde_json::json!({"updateId": id, "archivedGuard": archive})
            );
            Ok(())
        }
        #[cfg(windows)]
        [name, runtime, id, snapshot, sha] if name == "inspect-partial-replacement" => {
            let report = winbridge_worker::inspect_partial_replacement(
                Path::new(&args[1]),
                Path::new(runtime),
                id,
                Path::new(snapshot),
                sha,
            )?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(())
        }
        #[cfg(windows)]
        [name, runtime, id, snapshot, sha] if name == "rollback-released-test" => {
            let report = winbridge_worker::rollback_released_test(
                Path::new(&args[1]),
                Path::new(runtime),
                id,
                Path::new(snapshot),
                sha,
            )?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(())
        }
        #[cfg(windows)]
        [name, runtime, id, snapshot, sha] if name == "rollback-unfinalized-standard" => {
            let report = winbridge_worker::rollback_unfinalized(
                Path::new(&args[1]),
                Path::new(runtime),
                id,
                Path::new(snapshot),
                sha,
            )?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(())
        }
        #[cfg(windows)]
        [name, runtime, id, snapshot, sha]
            if name == "rollback-interrupted-standard"
                || cfg!(feature = "update-validation")
                    && name == "finish-interrupted-rollback-fixture" =>
        {
            let report = winbridge_worker::rollback_interrupted(
                Path::new(&args[1]),
                Path::new(runtime),
                id,
                Path::new(snapshot),
                sha,
                name == "rollback-interrupted-standard",
            )?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(())
        }
        [name] if name == "serve" || cfg!(windows) && name == "serve-test-launcher" => {
            #[cfg(windows)]
            if name == "serve-test-launcher" && !winbridge_worker::test_launcher_config(&config) {
                return Err("serve-test-launcher requires the designated 1144 test worker".into());
            }
            // Known-runtime validation precedes opening/migrating the worker journal.
            let guard =
                winbridge_worker::runtime_guard::prepare_normal_runtime_guard(Path::new(&args[1]))?;
            #[cfg(windows)]
            if let Some(guard) = &guard {
                let runtime = Path::new(&guard.identity().image.path)
                    .parent()
                    .ok_or("Installed worker image has no runtime directory")?;
                if let Some(archive) = winbridge_worker::reconcile_installed_restart(
                    Path::new(&args[1]),
                    runtime,
                    None,
                )? {
                    eprintln!(
                        "WinBridge: guard завершённого обновления сохранён в {}",
                        archive.display()
                    );
                }
            }
            let worker = winbridge_worker::Worker::open_file(Path::new(&args[1]))?;
            if let Some(guard) = guard {
                worker.attach_runtime_guard(guard)?;
            }
            #[cfg(windows)]
            if worker.enable_installed_update_management()? {
                eprintln!("WinBridge installed update management enabled by explicit local policy");
            }
            #[cfg(feature = "update-validation")]
            let validation = winbridge_worker::update_validation::attach(&worker)?;
            #[cfg(all(windows, feature = "update-validation"))]
            let desktop_validation = winbridge_worker::update_validation::attach_desktop(&worker)?;
            #[cfg(windows)]
            let outcome = if name == "serve-test-launcher" {
                winbridge_worker::serve_test_launcher(worker).await
            } else {
                winbridge_worker::serve(worker).await
            };
            #[cfg(not(windows))]
            let outcome = winbridge_worker::serve(worker).await;
            #[cfg(feature = "update-validation")]
            if let Some(validation) = validation {
                validation.await.map_err(|e| e.to_string())??;
            }
            #[cfg(all(windows, feature = "update-validation"))]
            if let Some(validation) = desktop_validation {
                validation.await.map_err(|e| e.to_string())??;
            }
            outcome
        }
        [name] if name == "verify-runtime" => {
            let guard =
                winbridge_worker::runtime_guard::prepare_runtime_guard(Path::new(&args[1]))?
                    .ok_or(
                        "Bootstrap required: no known installed-set manifest; no journal opened",
                    )?;
            guard.revalidate()?;
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "schemaVersion": 1, "kind": "worker_runtime_verification", "readOnly": true,
                    "identity": guard.identity(), "workerJournalOpened": false,
                    "schedulerStarted": false, "updateAuthorityEnabled": false
                }))
                .map_err(|e| e.to_string())?
            );
            Ok(())
        }
        [name] if name == "serve-recovery" => {
            eprintln!("Read-only journal recovery: saved statuses are historical; execution and all changes are blocked. A persistent marker also blocks normal serve after restart.");
            winbridge_worker::serve(winbridge_worker::Worker::open_recovery_file(Path::new(
                &args[1],
            ))?)
            .await
        }
        _ => {
            let request = match operation {
                [name, path] if name == "attention" => LocalRequest::RequestAttention {
                    request: serde_json::from_slice(&winbridge_workspace_sync::read_bounded(
                        Path::new(path),
                        8192,
                    )?)
                    .map_err(|_| "Invalid attention request JSON")?,
                },
                [name] if name == "attention-list" || name == "attention-history" => {
                    LocalRequest::ListAttention {
                        after_sequence: 0,
                        pending_only: name == "attention-list",
                    }
                }
                [name, after] if name == "attention-list" || name == "attention-history" => {
                    LocalRequest::ListAttention {
                        after_sequence: after
                            .parse()
                            .map_err(|_| "Attention cursor must be an unsigned integer")?,
                        pending_only: name == "attention-list",
                    }
                }
                [name, id] if name == "ack-attention" => LocalRequest::AcknowledgeAttention {
                    attention_id: id.clone(),
                },
                [name, path] if name == "history" => LocalRequest::History {
                    query: serde_json::from_slice(&winbridge_workspace_sync::read_bounded(
                        Path::new(path),
                        65536,
                    )?)
                    .map_err(|_| "Invalid history query JSON")?,
                },
                [name, path] if name == "diagnostic" => LocalRequest::PrepareTaskDiagnostic {
                    request: serde_json::from_slice(&winbridge_workspace_sync::read_bounded(
                        Path::new(path),
                        262144,
                    )?)
                    .map_err(|_| "Invalid diagnostic request JSON")?,
                },
                [name] if name == "storage-usage" => LocalRequest::StorageUsage,
                [name] if name == "attention-events" || name == "attention-events-history" => {
                    LocalRequest::ListAttentionEvents {
                        after_sequence: 0,
                        pending_only: name == "attention-events",
                    }
                }
                [name, after]
                    if name == "attention-events" || name == "attention-events-history" =>
                {
                    LocalRequest::ListAttentionEvents {
                        after_sequence: after
                            .parse()
                            .map_err(|_| "Attention cursor must be an unsigned integer")?,
                        pending_only: name == "attention-events",
                    }
                }
                [name, id] if name == "ack-attention-event" => {
                    LocalRequest::AcknowledgeAttentionEvent {
                        attention_id: id.clone(),
                    }
                }
                [name, path] if name == "workflow" => LocalRequest::SubmitWorkflow {
                    request: serde_json::from_slice(&winbridge_workspace_sync::read_bounded(
                        Path::new(path),
                        65536,
                    )?)
                    .map_err(|_| "Invalid workflow JSON")?,
                },
                [name] if name == "workflows" => LocalRequest::ListWorkflows,
                [name, id] if name == "get-workflow" => LocalRequest::GetWorkflow {
                    workflow_id: id.clone(),
                },
                [name, id] if name == "cancel-workflow" => LocalRequest::CancelWorkflow {
                    workflow_id: id.clone(),
                },
                [name] if name == "applications" => LocalRequest::ListApplications,
                [name, id] if name == "get-application" => LocalRequest::GetApplication {
                    application_id: id.clone(),
                },
                [name, id] if name == "stop-application" => LocalRequest::StopApplication {
                    application_id: id.clone(),
                },
                [name, id] if name == "log" => LocalRequest::ReadApplicationLog {
                    application_id: id.clone(),
                    cursor: None,
                    max_bytes: 65536,
                },
                [name, id, path] if name == "log" => LocalRequest::ReadApplicationLog {
                    application_id: id.clone(),
                    cursor: Some(
                        serde_json::from_slice(&winbridge_workspace_sync::read_bounded(
                            Path::new(path),
                            8192,
                        )?)
                        .map_err(|_| "Invalid log cursor JSON")?,
                    ),
                    max_bytes: 65536,
                },
                [name] if name == "imports" => LocalRequest::ListImports,
                [name, project] if name == "snapshots" => LocalRequest::ListSnapshots {
                    project_id: project.clone(),
                    offset: 0,
                },
                [name, project, offset] if name == "snapshots" => LocalRequest::ListSnapshots {
                    project_id: project.clone(),
                    offset: offset
                        .parse()
                        .map_err(|_| "Snapshot offset must be an integer")?,
                },
                [name, id] if name == "get-import" => LocalRequest::GetImport {
                    import_id: id.clone(),
                },
                [name, id] if name == "cancel-import" => LocalRequest::CancelImport {
                    import_id: id.clone(),
                },
                [name, project, snapshot] if name == "preview" => LocalRequest::PreviewSnapshot {
                    project_id: project.clone(),
                    snapshot_id: snapshot.clone(),
                    offset: 0,
                },
                [name, path] if name == "import-delta" => LocalRequest::ImportDeltaSnapshot {
                    request: serde_json::from_slice(&winbridge_workspace_sync::read_bounded(
                        Path::new(path),
                        65536,
                    )?)
                    .map_err(|_| "Invalid import request JSON")?,
                },
                [name, path] if name == "import" => LocalRequest::ImportSnapshot {
                    request: serde_json::from_slice(&winbridge_workspace_sync::read_bounded(
                        Path::new(path),
                        65536,
                    )?)
                    .map_err(|_| "Invalid import request JSON")?,
                },
                [name] if name == "info" => LocalRequest::Info,
                [name] if name == "list" => LocalRequest::ListTasks,
                [name, path] if name == "submit" => {
                    let bytes = std::fs::read(path).map_err(|e| format!("request {path}: {e}"))?;
                    if bytes.len() > winbridge_transport::MAX_FRAME_BYTES {
                        return Err("request file exceeds 1 MiB".into());
                    }
                    LocalRequest::Submit {
                        request: serde_json::from_slice(&bytes)
                            .map_err(|e| format!("request {path}: {e}"))?,
                    }
                }
                [name, id] if name == "get" => LocalRequest::GetTask {
                    task_id: id.clone(),
                },
                [name, id] if name == "cancel" => LocalRequest::Cancel {
                    task_id: id.clone(),
                },
                [name, id] if name == "output" => LocalRequest::ReadOutput {
                    task_id: id.clone(),
                    after_sequence: 0,
                },
                [name, id, after] if name == "output" => LocalRequest::ReadOutput {
                    task_id: id.clone(),
                    after_sequence: after
                        .parse()
                        .map_err(|_| "AFTER_SEQUENCE must be an unsigned integer")?,
                },
                _ => return Err("unsupported operation; see --help".into()),
            };
            let endpoint =
                winbridge_transport::endpoint(&config.state_directory, &config.instance_id)
                    .map_err(|e| e.to_string())?;
            let response = winbridge_transport::call(&endpoint, &request)
                .await
                .map_err(|e| format!("worker unavailable at {endpoint}: {e}"))?;
            println!(
                "{}",
                serde_json::to_string(&response).map_err(|e| e.to_string())?
            );
            if let LocalResponse::Error { message } = response {
                return Err(message);
            }
            Ok(())
        }
    }
}

#[cfg(windows)]
async fn management(
    config: &WorkerConfig,
    config_path: &str,
    command: winbridge_protocol::update::UpdateManagementCommand,
) -> Result<(), String> {
    use winbridge_protocol::update::*;
    let endpoint = winbridge_transport::endpoint(&config.state_directory, &config.instance_id)
        .map_err(|e| e.to_string())?;
    let original = winbridge_transport::desktop_broker::capture_configured(&endpoint)
        .await
        .map_err(|e| e.to_string())?;
    let bytes = winbridge_workspace_sync::read_bounded(Path::new(config_path), 65536)?;
    let binding = original
        .binding(&winbridge_update::sha256(&bytes), &config.state_directory)
        .map_err(|e| e.to_string())?;
    if let UpdateManagementCommand::Start { update } = &command {
        eprintln!(
            "WinBridge update key: {}; an unknown reply requires update-status of this SAME key",
            update.request.idempotency_key
        );
    }
    let request = UpdateManagementRequest {
        management_version: 1,
        worker: binding,
        command,
    };
    let reply = winbridge_transport::update_management::call(&original, &endpoint, &request).await
        .map_err(|e| format!("Installed update reply unconfirmed: {e}; observe the SAME key, do not submit a new request"))?;
    println!(
        "{}",
        serde_json::to_string_pretty(&reply).map_err(|e| e.to_string())?
    );
    if let Some(error) = reply.error {
        return Err(error);
    }
    if matches!(request.command, UpdateManagementCommand::Start { .. }) {
        if let Some(attempt) = reply.operation.as_ref().filter(|attempt| {
            attempt.error.is_none()
                && matches!(
                    attempt.phase,
                    ManagedUpdatePhase::Admitting
                        | ManagedUpdatePhase::BuildingFreshUpdater
                        | ManagedUpdatePhase::StartingSupervisor
                        | ManagedUpdatePhase::PreparingCandidate
                        | ManagedUpdatePhase::PreparingDesktop
                        | ManagedUpdatePhase::Continuing
                )
        }) {
            eprintln!(
                "Запрос принят. Обновление ещё выполняется. Для проверки результата используйте update-status с тем же ключом: {}",
                attempt.key
            );
        }
    }
    Ok(())
}
