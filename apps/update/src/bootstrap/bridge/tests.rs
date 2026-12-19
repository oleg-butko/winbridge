//! Real file/pin/rollback checks with synthetic worker/build metadata. No live
//! original session, managed image query, keeper Start or admission is proved.
use super::*;
#[path = "abort_tests.rs"]
mod abort_tests;
#[path = "control_tests.rs"]
mod control_tests;
#[path = "entry_tests.rs"]
mod entry_tests;
#[path = "handoff_tests.rs"]
mod handoff_tests;

#[path = "abort_cleanup_tests.rs"]
mod abort_cleanup_tests;

struct Fixture {
    runtime: PathBuf,
    config: BootstrapConfigPins,
    request: UpdateRequest,
    worker: SupervisorWorkerBinding,
    domain: DomainIdentity,
    keeper: KeeperBinding,
    owner: String,
    session: String,
    launch: String,
    candidate: PathBuf,
    // Drop read pins before TempDir removes the owned Windows fixture files.
    _root: tempfile::TempDir,
}
impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source");
        let runtime = root.path().join("runtime");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&runtime).unwrap();
        fs::write(source.join("Cargo.toml"), b"fixture").unwrap();
        let manifest = SourceManifest {
            schema_version: 1,
            source_commit: "a".repeat(40),
            dirty: false,
            created_at: "2026-11-06T00:00:00Z".into(),
            includes_built_ui: false,
            files: vec![SourceFile {
                path: "Cargo.toml".into(),
                bytes: 7,
                sha256: crate::sha256(b"fixture"),
            }],
        };
        let baseline = serde_json::to_vec(&manifest).unwrap();
        fs::write(source.join("winbridge-source-manifest.json"), &baseline).unwrap();
        let wk = runtime.join("worker.local.json");
        let cfg = runtime.join("winbridge-update.local.json");
        fs::write(&wk, b"{}").unwrap();
        let bytes=serde_json::to_vec(&serde_json::json!({"schemaVersion":1,"sourceDirectory":source,"runtimeDirectory":runtime,"workerConfigPath":wk})).unwrap();
        fs::write(&cfg, &bytes).unwrap();
        fs::write(
            runtime.join("winbridge-update.exe"),
            b"installed updater sentinel",
        )
        .unwrap();
        fs::create_dir(runtime.join("update-state")).unwrap();
        fs::write(
            runtime.join("update-state/updates.sqlite"),
            b"future SQLite sentinel; must never open",
        )
        .unwrap();
        let config =
            BootstrapConfigPins::acquire(&cfg, &crate::sha256(&bytes), &wk, &crate::sha256(b"{}"))
                .unwrap();
        let model = crate::bootstrap::tests::fixture();
        let mut request = model.update.request;
        request.expected.scope_sha256 =
            crate::installation_scope(&crate::load_config(&cfg).unwrap()).unwrap();
        request.expected.worker_config_sha256 = crate::sha256(b"{}");
        request.expected.baseline_manifest_sha256 = crate::sha256(&baseline);
        let actual = winbridge_platform::infrastructure::stamp(std::process::id()).unwrap();
        let mut keeper = model.previous;
        keeper.worker = actual.clone();
        keeper.coordinator = SupervisorProcess {
            process_id: actual.process_id + 50_000,
            birth: "123456".into(),
            host_id: actual.host_id.clone(),
            session_id: actual.session_id,
        };
        let worker = SupervisorWorkerBinding {
            endpoint: if cfg!(windows) {
                winbridge_transport::supervisor::endpoint(Path::new("."), &keeper.generation)
                    .unwrap()
            } else {
                "synthetic-worker-channel".into()
            },
            context: keeper.context.clone(),
            generation: keeper.generation.clone(),
            process: actual.clone(),
            build: winbridge_protocol::BuildIdentity {
                version: "0.2.0".into(),
                source_commit: Some("a".repeat(40)),
                source_dirty: false,
                source_manifest_sha256: Some(request.expected.baseline_manifest_sha256.clone()),
                build_id: request.expected.worker_build_id.clone(),
            },
            config_sha256: request.expected.worker_config_sha256.clone(),
        };
        let domain = DomainIdentity {
            host_id: actual.host_id,
            session_id: actual.session_id,
            ..model.excluded_domain
        };
        let candidate = root.path().join("managed-updater.exe");
        fs::write(
            &candidate,
            b"synthetic clean image; query deliberately not claimed",
        )
        .unwrap();
        Self {
            _root: root,
            runtime,
            config,
            request,
            worker,
            domain,
            keeper,
            owner: model.parent_owner_id,
            session: uuid::Uuid::new_v4().to_string(),
            launch: uuid::Uuid::new_v4().to_string(),
            candidate,
        }
    }
    fn fresh(&self) -> ForwardUpdater {
        ForwardUpdater {
            image: artifact::pin(&self.candidate).unwrap(),
            descriptor: ArtifactDescriptor {
                schema_version: 1,
                kind: "winbridge_artifact".into(),
                query_contract: 1,
                role: ArtifactRole::Updater,
                target_os: std::env::consts::OS.into(),
                target_arch: std::env::consts::ARCH.into(),
                build: winbridge_protocol::BuildIdentity {
                    version: "0.2.0".into(),
                    build_id: "synthetic-forward-build".into(),
                    source_commit: Some(self.request.source.source_commit.clone()),
                    source_manifest_sha256: Some(self.request.source.manifest_sha256.clone()),
                    source_dirty: false,
                },
            },
            source: self.request.source.clone(),
            schema: crate::journal::UPDATE_SCHEMA_VERSION,
            flavor: UpdaterBuildFlavor::Standard,
        }
    }
    fn input(&self) -> BridgeFileContext<'_> {
        BridgeFileContext {
            session_id: &self.session,
            launch_id: &self.launch,
            request: &self.request,
            worker: &self.worker,
            configurations: &self.config,
            domain: &self.domain,
            keeper_owner_id: &self.owner,
            keeper_owner_epoch: 3,
        }
    }
    fn prepare(&self) -> PreparedBridgeFiles {
        PreparedBridgeFiles::prepare(self.input(), self.fresh(), || Ok(()), || Ok(())).unwrap()
    }
    fn unchanged(&self) {
        assert_eq!(
            fs::read(self.runtime.join("update-state/updates.sqlite")).unwrap(),
            b"future SQLite sentinel; must never open"
        );
        assert!(!self.runtime.join("update-state/owner.lock").exists());
        assert_eq!(
            fs::read(self.runtime.join("winbridge-update.exe")).unwrap(),
            b"installed updater sentinel"
        );
    }
}

#[test]
fn forward_preparation_and_write_once_input_never_open_updater_sqlite() {
    let f = Fixture::new();
    let mut calls = 0;
    let mut p = PreparedBridgeFiles::prepare(
        f.input(),
        f.fresh(),
        || {
            calls += 1;
            Ok(())
        },
        || Ok(()),
    )
    .unwrap();
    assert!(calls >= 3);
    assert!(!p.bind_attempted);
    assert!(p.envelope.is_none());
    let ticket = p.write_bootstrap(&f.keeper, None, 1000, || Ok(())).unwrap();
    assert_eq!(
        (ticket.prepared_at_ms, ticket.startup_deadline_at_ms),
        (1000, 21000)
    );
    let raw = fs::read(p.helper.join("bootstrap.json")).unwrap();
    let e: UpdaterBridgeBootstrap = serde_json::from_slice(&raw).unwrap();
    validate_bridge_bootstrap(&e).unwrap();
    assert_eq!(
        e.original_journal_schema,
        crate::journal::UPDATE_SCHEMA_VERSION
    );
    assert_eq!(
        e.updater_journal_schema,
        crate::journal::UPDATE_SCHEMA_VERSION
    );
    assert_eq!(e.token_sha256, crate::sha256(ticket.token.as_bytes()));
    assert_eq!(ticket.envelope.sha256, crate::sha256(&raw));
    assert!(!String::from_utf8(raw.clone())
        .unwrap()
        .contains(&ticket.token));
    assert!(p.write_bootstrap(&f.keeper, None, 1001, || Ok(())).is_err());
    assert_eq!(fs::read(p.helper.join("bootstrap.json")).unwrap(), raw);
    p.require_current().unwrap();
    f.unchanged();
}

#[test]
fn forward_scope_source_config_domain_and_schema_refuse_before_any_staging() {
    for fault in 0..9 {
        let mut f = Fixture::new();
        let mut fresh = f.fresh();
        match fault {
            0 => f.request.expected.scope_sha256 = "0".repeat(64),
            1 => f.request.expected.worker_build_id = "wrong".into(),
            2 => f.request.expected.worker_config_sha256 = "0".repeat(64),
            3 => f.session = "../escape".into(),
            4 => f.domain.session_id += 1,
            5 => fresh.schema = 24,
            6 => fresh.descriptor.build.source_dirty = true,
            7 => f.worker.process.birth = "999".into(),
            _ => fs::write(
                f.runtime.parent().unwrap().join("source/Cargo.toml"),
                b"changed",
            )
            .unwrap(),
        }
        assert!(
            PreparedBridgeFiles::prepare(f.input(), fresh, || Ok(()), || Ok(())).is_err(),
            "{fault}"
        );
        assert!(!f.runtime.join("update-bridge").exists(), "{fault}");
        f.unchanged();
    }
}

#[test]
fn forward_partial_preparation_and_binding_never_retry_or_overwrite_original_files() {
    let f = Fixture::new();
    let mut p = f.prepare();
    assert!(PreparedBridgeFiles::prepare(f.input(), f.fresh(), || Ok(()), || Ok(())).is_err());
    assert!(p
        .write_bootstrap(&f.keeper, None, 1000, || Err(
            "Injected original session loss".into()
        ))
        .is_err());
    assert!(p.write_bootstrap(&f.keeper, None, 2000, || Ok(())).is_err());
    assert!(p.bind_attempted && p.envelope.is_none() && p.ticket.is_none());
    p.require_current().unwrap();
    f.unchanged();
}

#[test]
fn forward_envelope_rejects_future_rows_aliases_stale_identity_and_budget() {
    let f = Fixture::new();
    let mut p = f.prepare();
    p.write_bootstrap(&f.keeper, None, 1000, || Ok(())).unwrap();
    let e: UpdaterBridgeBootstrap =
        serde_json::from_slice(&fs::read(p.helper.join("bootstrap.json")).unwrap()).unwrap();
    for fault in 0..16 {
        let mut e = e.clone();
        match fault {
            0 => e.contract_version = 2,
            1 => e.session_id = e.launch_id.clone(),
            2 => e.worker.process.birth = "99".into(),
            3 => e.keeper.selection_sha256 = None,
            4 => e.keeper_owner_epoch = 0,
            5 => e.original_journal_schema = e.updater_journal_schema + 1,
            6 => e.updater_descriptor.build.source_dirty = true,
            7 => e.worker.config_sha256 = "0".repeat(64),
            8 => e.worker_config.file_identity = e.image.file_identity.clone(),
            9 => e.token_sha256 = "bad".into(),
            10 => e.startup_deadline_at_ms += 1,
            11 => e.startup_deadline_at_ms -= 1,
            12 => e.excluded_job = e.keeper.job_name.clone(),
            13 => e.worker.build.source_manifest_sha256 = None,
            14 => e.predecessor = Some(e.keeper.coordinator.clone()),
            _ => e.keeper_owner_id = "wrong".into(),
        }
        assert!(validate_bridge_bootstrap(&e).is_err(), "{fault}");
    }
    for key in ["root", "supervisor", "argv", "imagePath"] {
        let mut raw = serde_json::to_value(&e).unwrap();
        raw[key] = "future".into();
        assert!(serde_json::from_value::<UpdaterBridgeBootstrap>(raw).is_err());
    }
    f.unchanged();
}

#[test]
fn lost_copy_guard_leaves_partial_staging_without_a_ticket_or_sql_effect() {
    let f = Fixture::new();
    let mut blocks = 0;
    let result = PreparedBridgeFiles::prepare(
        f.input(),
        f.fresh(),
        || Ok(()),
        || {
            blocks += 1;
            if blocks == 2 {
                Err("Injected original copy guard loss".into())
            } else {
                Ok(())
            }
        },
    );
    assert!(result.is_err());
    assert_eq!(blocks, 2);
    let helper = f
        .runtime
        .join("update-bridge")
        .join(&f.session)
        .join("supervisor");
    assert!(helper.join("winbridge-update.exe").exists());
    assert!(!helper.join("bootstrap.json").exists());
    assert!(PreparedBridgeFiles::prepare(f.input(), f.fresh(), || Ok(()), || Ok(())).is_err());
    f.unchanged();
}

fn exchange_fixture() -> (Fixture, exchange::Exchange) {
    let f = Fixture::new();
    let mut files = f.prepare();
    let t = files
        .write_bootstrap(&f.keeper, None, 1000, || Ok(()))
        .unwrap();
    let x = exchange::Exchange::new(f.keeper.clone(), t).unwrap();
    (f, x)
}
fn reply(x: &exchange::Exchange, q: &KeeperBridgeLaunchRequest) -> KeeperBridgeLaunchResponse {
    let KeeperBridgeLaunchCommand::Observe { ticket_sha256, .. } = x.observe().unwrap().command
    else {
        unreachable!()
    };
    let p = SupervisorProcess {
        process_id: x.binding.worker.process_id + 50_001,
        birth: "999999".into(),
        host_id: x.binding.worker.host_id.clone(),
        session_id: x.binding.worker.session_id,
    };
    KeeperBridgeLaunchResponse {
        keeper_bridge_launch_version: 1,
        request_id: Some(q.request_id.clone()),
        result: KeeperBridgeLaunchResult::Status {
            status: Box::new(KeeperLaunchStatus {
                launch_id: x.ticket.launch_id.clone(),
                ticket_sha256,
                phase: KeeperLaunchPhase::Created,
                process: Some(p),
                expires_at_ms: x.ticket.startup_deadline_at_ms,
                reason: None,
            }),
        },
    }
}
#[test]
fn forward_start_uses_only_remaining_time_on_both_clocks() {
    use exchange::start_reply_budget;
    use std::time::Duration;
    let (_f, x) = exchange_fixture();
    let ticket = &x.ticket;
    let end = ticket.startup_deadline_at_ms;
    assert_eq!(
        start_reply_budget(ticket, end - 9000, None).unwrap(),
        Duration::from_secs(9)
    );
    assert_eq!(
        start_reply_budget(ticket, end - 9000, Some(Duration::from_secs(4))).unwrap(),
        Duration::from_secs(4)
    );
    assert_eq!(
        start_reply_budget(ticket, end - 1, Some(Duration::from_secs(4))).unwrap(),
        Duration::from_millis(1)
    );
    assert!(start_reply_budget(ticket, end - 1, Some(Duration::ZERO)).is_err());
    assert!(start_reply_budget(ticket, end, None).is_err());
    assert!(start_reply_budget(ticket, ticket.prepared_at_ms - 1, None).is_err());
}

#[test]
fn forward_exchange_lost_reply_only_observes_same_attempt_and_does_not_renew_budget() {
    let (_f, mut x) = exchange_fixture();
    assert!(x.observe().is_err());
    let q = x.start(1000).unwrap();
    assert!(x.start(1001).is_err());
    assert!(x.status.is_none());
    let observe = x.observe().unwrap();
    let r = reply(&x, &observe);
    let s = x.accept(&observe, r, |_| Ok(())).unwrap();
    let r = reply(&x, &q);
    assert_eq!(x.accept(&q, r, |_| Ok(())).unwrap(), s);
    assert!(x.start(21000).is_err());
    let (_f, mut expired) = exchange_fixture();
    assert!(expired.start(21000).is_err());
    assert!(!expired.start_attempted);
}
#[test]
fn forward_exchange_rejects_foreign_or_premature_ready_before_physical_checks() {
    for fault in 0..9 {
        let (_f, mut x) = exchange_fixture();
        let q = x.start(1000).unwrap();
        let mut r = reply(&x, &q);
        if fault == 0 {
            r.keeper_bridge_launch_version = 2;
        } else if fault == 1 {
            r.request_id = Some(uuid::Uuid::new_v4().to_string());
        } else {
            let KeeperBridgeLaunchResult::Status { status } = &mut r.result else {
                unreachable!()
            };
            match fault {
                2 => status.launch_id = uuid::Uuid::new_v4().to_string(),
                3 => status.ticket_sha256 = "0".repeat(64),
                4 => status.expires_at_ms += 1,
                5 => status.phase = KeeperLaunchPhase::ReadyConfirmed,
                6 => status.process = Some(x.binding.worker.clone()),
                7 => status.process.as_mut().unwrap().host_id = "0".repeat(64),
                _ => status.process = None,
            }
        }
        assert!(
            x.accept(&q, r, |_| panic!(
                "Invalid metadata reached physical process query"
            ))
            .is_err(),
            "{fault}"
        );
        assert!(x.status.is_none());
    }
    let (_f, mut x) = exchange_fixture();
    let q = x.start(1000).unwrap();
    let r = reply(&x, &q);
    assert!(x
        .accept(&q, r, |_| Err("Actual process query failed".into()))
        .is_err());
    assert!(x.status.is_none());
    assert!(x.start_attempted);
}
#[cfg(unix)]
#[test]
fn forward_file_pins_detect_same_bytes_rebound_helper_identity() {
    let f = Fixture::new();
    let p = f.prepare();
    let path = p.helper.join("winbridge-update.exe");
    let bytes = fs::read(&path).unwrap();
    fs::rename(&path, p.helper.join("original-retained.exe")).unwrap();
    fs::write(path, bytes).unwrap();
    assert!(p.require_current().is_err());
    f.unchanged();
}

#[test]
fn creator_reply_binds_actual_self_input_images_context_and_original_deadline() {
    let f = Fixture::new();
    let mut p = f.prepare();
    let t = p.write_bootstrap(&f.keeper, None, 1000, || Ok(())).unwrap();
    let e: UpdaterBridgeBootstrap =
        serde_json::from_slice(&fs::read(p.helper.join("bootstrap.json")).unwrap()).unwrap();
    let actual = SupervisorProcess {
        process_id: f.worker.process.process_id + 50_001,
        birth: "123456".into(),
        host_id: f.worker.process.host_id.clone(),
        session_id: f.worker.process.session_id,
    };
    let q = KeeperCreationRequest {
        keeper_creation_version: 1,
        request_id: uuid::Uuid::new_v4().to_string(),
        binding: e.keeper.clone(),
        command: KeeperCreationCommand::Attest {
            session_id: e.session_id.clone(),
            launch_id: e.launch_id.clone(),
            envelope_sha256: t.envelope.sha256.clone(),
            token_sha256: e.token_sha256.clone(),
        },
    };
    let evidence = KeeperCreationEvidence {
        session_id: e.session_id.clone(),
        launch_id: e.launch_id.clone(),
        ticket_sha256: crate::supervisor::keeper_launch::bridge_ticket_sha(&t).unwrap(),
        envelope_sha256: t.envelope.sha256,
        process: actual.clone(),
        expires_at_ms: e.startup_deadline_at_ms,
        image: e.image.clone(),
        config: e.updater_config.clone(),
        excluded_job: e.excluded_job.clone(),
        predecessor: e.predecessor.clone(),
    };
    let reply = KeeperCreationResponse {
        keeper_creation_version: 1,
        request_id: Some(q.request_id.clone()),
        result: KeeperCreationResult::Attested {
            evidence: Box::new(evidence.clone()),
        },
    };
    assert_eq!(
        creation::accept(&q, reply.clone(), &e, &actual).unwrap(),
        evidence
    );
    for fault in 0..11 {
        let mut r = reply.clone();
        if fault == 0 {
            r.request_id = None;
        } else if fault == 1 {
            r.keeper_creation_version = 2;
        } else {
            let KeeperCreationResult::Attested { evidence } = &mut r.result else {
                unreachable!()
            };
            match fault {
                2 => evidence.process.birth = "999".into(),
                3 => evidence.envelope_sha256 = "f".repeat(64),
                4 => evidence.ticket_sha256 = "bad".into(),
                5 => evidence.expires_at_ms += 1,
                6 => evidence.image.sha256 = "f".repeat(64),
                7 => evidence.config.file_identity = "foreign".into(),
                8 => evidence.excluded_job = "foreign".into(),
                9 => evidence.session_id = uuid::Uuid::new_v4().to_string(),
                _ => evidence.predecessor = Some(actual.clone()),
            }
        }
        assert!(creation::accept(&q, r, &e, &actual).is_err(), "{fault}");
    }
    f.unchanged();
}
#[cfg(windows)]
#[test]
fn forward_windows_input_image_config_pins_deny_write_delete_and_allow_output_writer() {
    let f = Fixture::new();
    let mut p = f.prepare();
    p.write_bootstrap(&f.keeper, None, 1000, || Ok(())).unwrap();
    for path in [
        &p.image.evidence.path,
        &p.config.evidence.path,
        &p.worker_config.evidence.path,
        &p.envelope.as_ref().unwrap().evidence.path,
    ] {
        assert!(OpenOptions::new().write(true).open(path).is_err());
        assert!(fs::remove_file(path).is_err());
        assert!(fs::rename(path, p.helper.join("rebound")).is_err());
    }
    let mut output = OpenOptions::new()
        .append(true)
        .open(p.helper.join("stdout.log"))
        .unwrap();
    output.write_all(b"actual output writer").unwrap();
    p.require_current().unwrap();
    f.unchanged();
}

fn authorization_data(
    f: &Fixture,
) -> (
    UpdaterBridgeBootstrap,
    KeeperCreationEvidence,
    WorkerBridgeAuthorizationRequest,
) {
    let mut files = f.prepare();
    let ticket = files
        .write_bootstrap(&f.keeper, None, 1000, || Ok(()))
        .unwrap();
    let input = files.input.as_ref().unwrap().clone();
    let creation = KeeperCreationEvidence {
        session_id: input.session_id.clone(),
        launch_id: input.launch_id.clone(),
        ticket_sha256: crate::supervisor::keeper_launch::bridge_ticket_sha(&ticket).unwrap(),
        envelope_sha256: ticket.envelope.sha256,
        process: SupervisorProcess {
            process_id: f.worker.process.process_id + 50_001,
            birth: "123456".into(),
            host_id: f.worker.process.host_id.clone(),
            session_id: f.worker.process.session_id,
        },
        expires_at_ms: input.startup_deadline_at_ms,
        image: input.image.clone(),
        config: input.updater_config.clone(),
        excluded_job: input.excluded_job.clone(),
        predecessor: input.predecessor.clone(),
    };
    let q = WorkerBridgeAuthorizationRequest {
        worker_bridge_authorization_version: 1,
        request_id: uuid::Uuid::new_v4().to_string(),
        binding: input.worker.clone(),
        creation: creation.clone(),
        token_sha256: input.token_sha256.clone(),
    };
    (input, creation, q)
}
#[test]
fn worker_authorization_binds_original_input_peer_token_and_unrenewed_deadline_without_sql() {
    let f = Fixture::new();
    let (e, c, q) = authorization_data(&f);
    let original =
        validate_worker_bridge_authorization(&e, &c, &q, c.process.process_id, 1000).unwrap();
    assert_eq!(original.keeper_owner_id, e.keeper_owner_id);
    assert_eq!(original.keeper_owner_epoch, e.keeper_owner_epoch);
    assert_eq!(original.original_journal_schema, e.original_journal_schema);
    for fault in 0..12 {
        let mut changed = q.clone();
        let mut peer = c.process.process_id;
        let mut at = 1000;
        match fault {
            0 => changed.worker_bridge_authorization_version = 2,
            1 => changed.request_id = "bad".into(),
            2 => changed.binding.generation = uuid::Uuid::new_v4().to_string(),
            3 => changed.creation.process.birth = "999".into(),
            4 => changed.creation.ticket_sha256 = "f".repeat(64),
            5 => changed.creation.envelope_sha256 = "f".repeat(64),
            6 => changed.token_sha256 = "0".repeat(64),
            7 => peer = e.worker.process.process_id,
            8 => peer = e.keeper.coordinator.process_id,
            9 => at = e.prepared_at_ms - 1,
            10 => at = e.startup_deadline_at_ms,
            _ => changed.creation.expires_at_ms += 1,
        }
        assert!(
            validate_worker_bridge_authorization(&e, &c, &changed, peer, at).is_err(),
            "{fault}"
        );
    }
    f.unchanged();
}
#[test]
fn worker_authorization_response_cannot_rebind_old_owner_or_turn_a_reply_into_handoff() {
    let f = Fixture::new();
    let (e, c, q) = authorization_data(&f);
    let evidence =
        validate_worker_bridge_authorization(&e, &c, &q, c.process.process_id, 1000).unwrap();
    let reply = WorkerBridgeAuthorizationResponse {
        worker_bridge_authorization_version: 1,
        request_id: Some(q.request_id.clone()),
        result: WorkerBridgeAuthorizationResult::Authorized {
            evidence: Box::new(evidence.clone()),
        },
    };
    assert_eq!(
        worker_authorization::accept_response(&e, &c, &q, reply.clone(), 1000).unwrap(),
        evidence
    );
    for fault in 0..9 {
        let mut bad = reply.clone();
        if fault == 0 {
            bad.request_id = Some(uuid::Uuid::new_v4().to_string());
        } else if fault == 1 {
            bad.worker_bridge_authorization_version = 2;
        } else if fault == 2 {
            bad.result = WorkerBridgeAuthorizationResult::Rejected {
                message: "lost original mode".into(),
            };
        } else {
            let WorkerBridgeAuthorizationResult::Authorized { evidence } = &mut bad.result else {
                unreachable!()
            };
            match fault {
                3 => evidence.keeper_owner_id = uuid::Uuid::new_v4().to_string(),
                4 => evidence.keeper_owner_epoch += 1,
                5 => evidence.original_journal_schema += 1,
                6 => evidence.worker.process.birth = "999".into(),
                7 => evidence.creation.image.sha256 = "f".repeat(64),
                _ => evidence.creation.expires_at_ms += 1,
            }
        }
        assert!(
            worker_authorization::accept_response(&e, &c, &q, bad, 1000).is_err(),
            "{fault}"
        );
    }
    let mut raw = serde_json::to_value(&reply).unwrap();
    raw["result"]["handoff"] = true.into();
    assert!(serde_json::from_value::<WorkerBridgeAuthorizationResponse>(raw).is_err());
    let mut raw = serde_json::to_value(&q).unwrap();
    raw["root"] = serde_json::json!({"authority":"saved"});
    assert!(serde_json::from_value::<WorkerBridgeAuthorizationRequest>(raw).is_err());
    let raw = serde_json::to_string(&q).unwrap().replace(
        "\"workerBridgeAuthorizationVersion\":1",
        "\"workerBridgeAuthorizationVersion\":1,\"workerBridgeAuthorizationVersion\":1",
    );
    assert!(serde_json::from_str::<WorkerBridgeAuthorizationRequest>(&raw).is_err());
    f.unchanged();
}

fn ready_data(e: &UpdaterBridgeBootstrap, creation: &KeeperCreationEvidence) -> UpdaterBridgeReady {
    UpdaterBridgeReady {
        bridge_ready_version: 1,
        creation: creation.clone(),
        worker: e.worker.clone(),
        request: e.request.clone(),
        original_owner_id: e.keeper_owner_id.clone(),
        original_owner_epoch: e.keeper_owner_epoch,
        from_schema: e.original_journal_schema,
        to_schema: e.updater_journal_schema,
        owner_id: uuid::Uuid::new_v4().to_string(),
        owner_epoch: e.keeper_owner_epoch
            + if e.original_journal_schema == e.updater_journal_schema {
                1
            } else {
                2
            },
        update_id: uuid::Uuid::new_v4().to_string(),
        admitted_at_ms: 1001,
    }
}
#[test]
fn bridge_ready_binds_actual_creation_owner_migration_request_and_unrenewed_budget_without_sql() {
    let f = Fixture::new();
    let (mut e, c, _) = authorization_data(&f);
    for from in [25, 26] {
        e.original_journal_schema = from;
        let ready = ready_data(&e, &c);
        validate_bridge_ready(&e, &c, &ready, 1002).unwrap();
        for fault in 0..19 {
            let mut changed = ready.clone();
            let mut at = 1002;
            match fault {
                0 => changed.bridge_ready_version = 2,
                1 => changed.creation.process.birth = "999".into(),
                2 => changed.creation.ticket_sha256 = "1".repeat(64),
                3 => changed.creation.envelope_sha256 = "1".repeat(64),
                4 => changed.worker.config_sha256 = "2".repeat(64),
                5 => changed.request.source.source_commit = "3".repeat(40),
                6 => changed.original_owner_id = uuid::Uuid::new_v4().to_string(),
                7 => changed.original_owner_epoch += 1,
                8 => changed.from_schema += 1,
                9 => changed.to_schema += 1,
                10 => changed.owner_id = e.keeper_owner_id.clone(),
                11 => changed.owner_epoch += 1,
                12 => changed.owner_epoch -= 1,
                13 => changed.update_id = e.launch_id.clone(),
                14 => changed.admitted_at_ms = e.prepared_at_ms - 1,
                15 => changed.admitted_at_ms = at + 1,
                16 => at = e.startup_deadline_at_ms,
                17 => changed.creation.expires_at_ms += 1,
                _ => changed.creation.excluded_job = "foreign".into(),
            }
            assert!(
                validate_bridge_ready(&e, &c, &changed, at).is_err(),
                "{from}/{fault}"
            );
        }
    }
    f.unchanged();
}
#[test]
fn bridge_ready_reply_cannot_rebind_nonce_or_deserialize_a_future_root_or_handoff() {
    let f = Fixture::new();
    let (e, c, _) = authorization_data(&f);
    let q = UpdaterBridgeReadyRequest {
        bridge_ready_version: 1,
        request_id: uuid::Uuid::new_v4().to_string(),
        session_id: e.session_id.clone(),
        launch_id: e.launch_id.clone(),
        token_sha256: e.token_sha256.clone(),
    };
    let response = UpdaterBridgeReadyResponse {
        bridge_ready_version: 1,
        request_id: Some(q.request_id.clone()),
        result: UpdaterBridgeReadyResult::Ready {
            evidence: Box::new(ready_data(&e, &c)),
        },
    };
    ready::accept_ready(&e, &c, &q, response.clone(), 1002).unwrap();
    for fault in 0..8 {
        let (mut query, mut r) = (q.clone(), response.clone());
        match fault {
            0 => query.bridge_ready_version = 2,
            1 => query.session_id = uuid::Uuid::new_v4().to_string(),
            2 => query.launch_id = uuid::Uuid::new_v4().to_string(),
            3 => query.token_sha256 = "0".repeat(64),
            4 => r.bridge_ready_version = 2,
            5 => r.request_id = None,
            6 => {
                query.request_id = "bad".into();
                r.request_id = Some("bad".into());
            }
            _ => {
                r.result = UpdaterBridgeReadyResult::Rejected {
                    message: "not admitted".into(),
                }
            }
        }
        assert!(
            ready::accept_ready(&e, &c, &query, r, 1002).is_err(),
            "{fault}"
        );
    }
    let mut raw = serde_json::to_value(&response).unwrap();
    raw["result"]["evidence"]["root"] = serde_json::json!({"phase":"ready"});
    assert!(serde_json::from_value::<UpdaterBridgeReadyResponse>(raw).is_err());
    let mut raw = serde_json::to_value(&q).unwrap();
    raw["handoff"] = true.into();
    assert!(serde_json::from_value::<UpdaterBridgeReadyRequest>(raw).is_err());
    let raw = serde_json::to_string(&q)
        .unwrap()
        .replacen("{", "{\"bridgeReadyVersion\":1,", 1);
    assert!(serde_json::from_str::<UpdaterBridgeReadyRequest>(&raw).is_err());
    f.unchanged();
}
#[test]
fn bridge_ready_confirmation_unknown_ack_only_observes_same_child_without_regression_or_new_start()
{
    let (_f, mut x) = exchange_fixture();
    let start = x.start(1000).unwrap();
    let r = reply(&x, &start);
    let status = x.accept(&start, r, |_| Ok(())).unwrap();
    let process = status.process.as_ref().unwrap();
    let confirm = x.confirm(process, 1002).unwrap(); // Its ACK is deliberately not accepted.
    assert!(x.confirm(process, 1003).is_err());
    assert!(x.start(1003).is_err());
    let observe = x.observe().unwrap();
    let mut r = reply(&x, &observe);
    let KeeperBridgeLaunchResult::Status { status } = &mut r.result else {
        unreachable!()
    };
    status.phase = KeeperLaunchPhase::ReadyConfirmed;
    let mut physical_checks = 0;
    let ready = x
        .accept(&observe, r, |p| {
            assert_eq!(p, process);
            physical_checks += 1;
            Ok(())
        })
        .unwrap();
    assert_eq!(physical_checks, 1);
    assert_eq!(ready.phase, KeeperLaunchPhase::ReadyConfirmed);
    let stale = reply(&x, &start);
    assert!(x
        .accept(&start, stale, |_| panic!(
            "Regression reached physical check"
        ))
        .is_err());
    let stale = reply(&x, &confirm);
    assert!(x
        .accept(&confirm, stale, |_| panic!(
            "Regression reached physical check"
        ))
        .is_err());
    assert_eq!(x.status, Some(ready));
    assert!(x.confirm(process, 21000).is_err());
}

pub(super) fn closing_client_data() -> (KeeperBinding, KeeperBridgeClosingReport) {
    // Independent client metadata uses the existing bootstrap input fixture.
    let (_f, e, envelope, _token) = abort_tests::data();
    let creation = KeeperCreationEvidence {
        session_id: e.session_id.clone(),
        launch_id: e.launch_id.clone(),
        ticket_sha256: "a".repeat(64),
        envelope_sha256: envelope.clone(),
        process: e.keeper.coordinator.clone(),
        expires_at_ms: e.startup_deadline_at_ms,
        image: e.image.clone(),
        config: e.updater_config.clone(),
        excluded_job: e.excluded_job.clone(),
        predecessor: e.predecessor.clone(),
    };
    let r = KeeperBridgeClosingReport {
        closing_id: uuid::Uuid::new_v4().to_string(),
        creation,
        abort: UpdaterBridgeAbortBinding {
            request_id: uuid::Uuid::new_v4().to_string(),
            session_id: e.session_id.clone(),
            launch_id: e.launch_id.clone(),
            envelope_sha256: envelope,
        },
        original_owner_id: e.keeper_owner_id,
        original_owner_epoch: e.keeper_owner_epoch,
        original_journal_schema: e.original_journal_schema,
        token_sha256: e.token_sha256,
        subject: KeeperBridgeClosingSubject::NoSqlAttempt {
            worker_confirmation_sha256: "d".repeat(64),
        },
    };
    (e.keeper, r)
}

pub(super) fn closing_observer_data() -> (
    UpdaterBridgeBootstrap,
    KeeperCreationEvidence,
    UpdaterBridgeAbortBinding,
    UpdaterBridgeAbortCleanupChallenge,
    UpdaterBridgeAbortWorkerConfirmation,
) {
    let (_f, e, c, a, ch, w) = abort_cleanup_tests::data();
    (e, c, a, ch, w)
}

#[test]
fn reentry_wrapper_encoder_writes_v2_once_without_granting_original_scope_or_opening_sql() {
    let f = Fixture::new();
    let mut files = f.prepare();
    let previous = KeeperBridgeClosingBinding {
        session_id: uuid::Uuid::new_v4().to_string(),
        launch_id: uuid::Uuid::new_v4().to_string(),
        abort_request_id: uuid::Uuid::new_v4().to_string(),
        ticket_sha256: "a".repeat(64),
        envelope_sha256: "b".repeat(64),
    };
    let t = files
        .write_bootstrap_encoded(
            &f.keeper,
            None,
            1000,
            || Ok(()),
            |e| {
                let wrapper = UpdaterBridgeReentryBootstrap {
                    reentry_version: 2,
                    original: e.clone(),
                    previous: previous.clone(),
                    previous_report_sha256: "c".repeat(64),
                };
                validate_bridge_reentry_bootstrap(&wrapper)?;
                serde_json::to_vec(&wrapper).map_err(|e| e.to_string())
            },
        )
        .unwrap();
    let path = files.helper.join("bootstrap.json");
    let bytes = fs::read(&path).unwrap();
    let wrapper: UpdaterBridgeReentryBootstrap = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(&wrapper.original, files.input.as_ref().unwrap());
    assert_eq!(wrapper.previous, previous);
    assert_eq!(t.envelope.sha256, crate::sha256(&bytes));
    assert!(serde_json::from_slice::<UpdaterBridgeBootstrap>(&bytes).is_err());
    assert!(files
        .write_bootstrap(&f.keeper, None, 1001, || Ok(()))
        .is_err());
    assert_eq!(fs::read(&path).unwrap(), bytes);
    f.unchanged();
}
#[test]
fn reentry_encoding_failure_keeps_the_same_bind_attempt_without_a_rewrite_or_partial_input() {
    let f = Fixture::new();
    let mut files = f.prepare();
    assert!(files
        .write_bootstrap_encoded(
            &f.keeper,
            None,
            1000,
            || Ok(()),
            |_| Err("Rejected V2 wrapper".into())
        )
        .is_err());
    assert!(files.bind_attempted && files.input.is_some());
    assert!(files.envelope.is_none() && files.ticket.is_none());
    assert!(!files.helper.join("bootstrap.json").exists());
    assert!(files
        .write_bootstrap(&f.keeper, None, 1001, || Ok(()))
        .is_err());
    f.unchanged();
}
