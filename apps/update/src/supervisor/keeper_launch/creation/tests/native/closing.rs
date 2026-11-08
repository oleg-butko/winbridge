//! Real CLI, named-pipe peer and original child handle. Role/Start/worker
//! confirmation are synthetic. No SQL ownership or mixed-SDK grant is claimed.
use super::*;

pub(super) async fn exercise_closing_worker(
    root: &Path,
    input: &UpdaterBridgeBootstrap,
    creation: &KeeperCreationEvidence,
) {
    let intent: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("abort-intent-checked.json")).unwrap()).unwrap();
    let binding: UpdaterBridgeAbortBinding =
        serde_json::from_value(intent["binding"].clone()).unwrap();
    let endpoint = ipc::endpoint(
        &root.join("runtime/update-state"),
        &updater_bridge_abort_endpoint_id(&input.launch_id),
    )
    .unwrap();
    let mut request = UpdaterBridgeAbortRequest {
        bridge_abort_version: 1,
        binding: binding.clone(),
        token: TOKEN.into(),
        command: UpdaterBridgeAbortCommand::PrepareCleanup {},
    };
    publish(&root.join("closing-prepare.json"), &request);
    let mut prepared: std::result::Result<UpdaterBridgeAbortResponse, _> =
        ipc::call(&endpoint, creation.process.process_id, &request).await;
    let prepare_deadline = Instant::now() + Duration::from_secs(30);
    let challenge = loop {
        match prepared {
            Ok(UpdaterBridgeAbortResponse {
                result: UpdaterBridgeAbortResult::CleanupPrepared { challenge },
                ..
            }) => break challenge,
            Ok(other) => panic!("Unexpected closing preparation: {other:?}"),
            Err(_) => {
                assert!(
                    Instant::now() < prepare_deadline,
                    "Original cleanup preparation remained unconfirmed"
                );
                let observe = UpdaterBridgeAbortRequest {
                    command: UpdaterBridgeAbortCommand::ObserveCleanup {},
                    ..request.clone()
                };
                prepared = ipc::call(&endpoint, creation.process.process_id, &observe).await;
            }
        }
    };
    assert!(matches!(
        challenge.subject,
        UpdaterBridgeAbortCleanupSubject::NoSqlAttempt {}
    ));
    crate::bootstrap::validate_bridge_abort_cleanup_challenge(
        input, creation, &binding, &challenge,
    )
    .unwrap();
    let confirmation = UpdaterBridgeAbortWorkerConfirmation {
        challenge_sha256: updater_bridge_abort_cleanup_sha256(&challenge).unwrap(),
        observation_id: uuid::Uuid::new_v4().to_string(),
        observed_at_ms: now().unwrap(),
        lease: None,
    };
    request.command = UpdaterBridgeAbortCommand::ConfirmWorker {
        confirmation: Box::new(confirmation.clone()),
    };
    publish(&root.join("closing-confirm.json"), &request);
    let confirmed: Option<UpdaterBridgeAbortResponse> =
        ipc::call(&endpoint, creation.process.process_id, &request)
            .await
            .ok();
    if let Some(response) = &confirmed {
        assert_eq!(
            response.result,
            UpdaterBridgeAbortResult::WorkerConfirmed {
                confirmation: Box::new(confirmation.clone())
            }
        );
    }
    let keeper =
        ipc::endpoint(&root.join("runtime/update-state"), &input.keeper.launch_id).unwrap();
    let mut seen: Option<KeeperBridgeClosingObservation> = None;
    let mut relay_rejected = false;
    let deadline = Instant::now() + Duration::from_secs(45);
    let normal = loop {
        let closing = KeeperBridgeClosingBinding {
            session_id: input.session_id.clone(),
            launch_id: input.launch_id.clone(),
            ticket_sha256: creation.ticket_sha256.clone(),
            envelope_sha256: creation.envelope_sha256.clone(),
            abort_request_id: binding.request_id.clone(),
        };
        let q = KeeperBridgeClosingRequest {
            keeper_bridge_closing_version: 1,
            request_id: uuid::Uuid::new_v4().to_string(),
            binding: input.keeper.clone(),
            command: KeeperBridgeClosingCommand::Observe {
                closing,
                report_sha256: seen.as_ref().map(|o| o.report_sha256.clone()),
            },
        };
        let response: KeeperBridgeClosingResponse =
            ipc::call(&keeper, input.keeper.coordinator.process_id, &q)
                .await
                .unwrap();
        assert_eq!(response.request_id.as_ref(), Some(&q.request_id));
        let KeeperBridgeClosingResult::Status { observation } = response.result else {
            panic!("Closing refused: {response:?}")
        };
        if let Some(observation) = observation {
            crate::bootstrap::validate_bridge_closing_observation(
                input,
                creation,
                &binding,
                &challenge,
                &confirmation,
                &observation,
            )
            .unwrap();
            if let Some(old) = &seen {
                assert_eq!(old.report, observation.report);
                assert_eq!(old.report_sha256, observation.report_sha256);
            }
            if !relay_rejected {
                let relay = KeeperBridgeClosingRequest {
                    request_id: uuid::Uuid::new_v4().to_string(),
                    command: KeeperBridgeClosingCommand::Report {
                        report: Box::new(observation.report.clone()),
                    },
                    ..q
                };
                let response: KeeperBridgeClosingResponse =
                    ipc::call(&keeper, input.keeper.coordinator.process_id, &relay)
                        .await
                        .unwrap();
                assert!(matches!(
                    response.result,
                    KeeperBridgeClosingResult::Rejected { .. }
                ));
                publish(
                    &root.join("closing-rogue-request.json"),
                    &(keeper.clone(), input.keeper.coordinator.process_id, relay),
                );
                marker(&root.join("closing-rogue-checked.json")).await;
                relay_rejected = true;
            }
            assert!(observation.reason.is_none());
            if observation.normal_exit_observed {
                break *observation;
            }
            seen = Some(*observation);
        }
        // Wake the original abort endpoint after the lost closing ACK. This is
        // observation only; no second Prepare/Confirm or closing Report.
        request.command = UpdaterBridgeAbortCommand::ObserveCleanup {};
        let _ = ipc::call::<_, UpdaterBridgeAbortResponse>(
            &endpoint,
            creation.process.process_id,
            &request,
        )
        .await;
        assert!(
            Instant::now() < deadline,
            "Original normal exit was not confirmed"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    publish(
        &root.join("closing-worker-checked.json"),
        &serde_json::json!({"observation":normal,"challenge":challenge,"confirmation":confirmation,"workerConfirmAckObserved":confirmed.is_some(),"workerConfirmed":confirmed,"prepareWrites":1,"confirmWrites":1,
        "workerRelayReportRejected":relay_rejected,"siblingReport":serde_json::from_slice::<serde_json::Value>(&fs::read(root.join("closing-rogue-checked.json")).unwrap()).unwrap(),"syntheticWorkerConfirmation":true,"futureUpdaterSqlRead":false}),
    );
}

pub(super) struct Parent<'a> {
    pub root: &'a Path,
    pub runtime: &'a Path,
    pub helper: &'a Path,
    pub config: &'a Path,
    pub input: &'a UpdaterBridgeBootstrap,
    pub binding: &'a KeeperBinding,
    pub actor: &'a mut Actor,
    pub custody: &'a crate::activation::ActivationKeeperCustody,
    pub listener: &'a mut ipc::Listener,
}
impl Parent<'_> {
    pub(super) async fn run(self) -> serde_json::Value {
        let Self {
            root,
            runtime,
            helper,
            config,
            input,
            binding,
            actor,
            custody,
            listener,
        } = self;
        // Deliberately finish AFTER the original startup deadline. Closing does
        // not renew it and cannot enable new admission/Ready/Handoff.
        while now().unwrap() <= input.startup_deadline_at_ms {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        publish(&root.join("closing-proceed.json"), &true);
        let r = SupervisorRecord {
            schema_version: 1,
            spec: SupervisorSpec {
                launch_id: binding.launch_id.clone(),
                update_id: binding.update_id.clone(),
                parent: binding.worker.clone(),
                parent_owner_id: input.keeper_owner_id.clone(),
                parent_epoch: input.keeper_owner_epoch,
                token_sha256: input.token_sha256.clone(),
                config_path: config.to_string_lossy().into_owned(),
                config_sha256: input.updater_config.sha256.clone(),
                runtime_directory: runtime.to_string_lossy().into_owned(),
                image_path: helper
                    .join("winbridge-update.exe")
                    .to_string_lossy()
                    .into_owned(),
                image_sha256: input.image.sha256.clone(),
                image_identity: input.image.file_identity.clone(),
                excluded_domain: Some(input.excluded_job.clone()),
                endpoint: ipc::endpoint(&runtime.join("update-state"), &binding.launch_id).unwrap(),
                accepted_at_ms: input.prepared_at_ms,
                startup_deadline_at_ms: None,
                worker: Some(input.worker.clone()),
            },
            phase: SupervisorPhase::Keeper,
            revision: 4,
            process: Some(binding.coordinator.clone()),
            owner_id: Some(input.keeper_owner_id.clone()),
            owner_epoch: Some(input.keeper_owner_epoch),
            updated_at_ms: input.prepared_at_ms,
            reason: "Synthetic original keeper role, actual custody".into(),
        };
        let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
        let mut trace = Vec::new();
        let mut dropped_ack = false;
        let worker_checked = root.join("closing-worker-checked.json");
        loop {
            let connection = tokio::select! {
                c=listener.accept()=>Some(c.unwrap()),
                _=async { while !worker_checked.exists() { tokio::time::sleep(Duration::from_millis(20)).await; } }=>None,
                _=tokio::time::sleep_until(deadline)=>panic!("Original closing test context did not finish"),
            };
            let Some((mut stream, pid)) = connection else {
                break;
            };
            let q: KeeperBridgeClosingRequest = ipc::read(&mut stream).await.unwrap();
            let reply = actor.handle_closing(&r, custody, &q, pid);
            let lose = matches!(q.command, KeeperBridgeClosingCommand::Report { .. })
                && pid == actor.child.as_ref().unwrap().identity.process_id;
            let row = serde_json::json!({"peerPid":pid,"request":q,"response":reply,"ackLost":lose,"receivedAtMs":now().unwrap()});
            println!("WINBRIDGE_CLOSING_SERVER={row}");
            trace.push(row);
            if lose {
                assert!(!dropped_ack, "Original CLI reissued its closing Report");
                dropped_ack = true;
                assert!(matches!(
                    reply.result,
                    KeeperBridgeClosingResult::Status {
                        observation: Some(_)
                    }
                ));
                drop(stream);
            } else {
                ipc::write(&mut stream, &reply).await.unwrap();
            }
        }
        let status = actor
            .child
            .as_mut()
            .unwrap()
            .try_wait()
            .unwrap()
            .expect("SAME created process must have exited");
        assert_eq!(status.code(), Some(0));
        assert!(dropped_ack);
        assert!(
            !actor.successor_confirmed(),
            "Closing cannot retain a successor-ready retirement grant"
        );
        for path in [config, &helper.join("bootstrap.json")] {
            drop(
                OpenOptions::new()
                    .write(true)
                    .open(path)
                    .expect("Original input pins were not retired before normal exit"),
            );
        }
        let mut next = actor.bridge_ticket.as_ref().unwrap().as_ref().clone();
        next.session_id = uuid::Uuid::new_v4().to_string();
        next.launch_id = uuid::Uuid::new_v4().to_string();
        next.prepared_at_ms = now().unwrap();
        next.startup_deadline_at_ms = next.prepared_at_ms + KEEPER_BRIDGE_LAUNCH_STARTUP_MS;
        assert!(actor
            .machine
            .start_bridge(binding, &next, next.prepared_at_ms, || panic!(
                "V1 cannot recreate after closing"
            ))
            .is_err());
        assert!(!runtime.join("update-state/owner.lock").exists());
        let stderr = fs::read_to_string(helper.join("stderr.log")).unwrap();
        assert!(!stderr.contains(TOKEN));
        let event = stderr
            .lines()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .find(|v| {
                v["kind"] == "winbridge_bridge_owner" && v["phase"] == "sql_and_authority_retired"
            })
            .expect("No actual entry retirement diagnostic");
        assert_eq!(event["state"]["sqlAndAuthorityRetired"], true);
        assert_eq!(event["state"]["closing"]["keeperAcknowledged"], true);
        let worker: serde_json::Value =
            serde_json::from_slice(&fs::read(root.join("closing-worker-checked.json")).unwrap())
                .unwrap();
        serde_json::json!({"trace":trace,"worker":worker,"createdExitCode":status.code(),"closingAckLossInjected":true,
            "lateAfterStartupDeadline":true,"inputPinsReleasedByNormalExit":true,"entryRetirementEvent":event,
            "noCurrentDbOwnerClaim":true,"keeperNextLaunchAllowed":false,"normalEntryExitProved":true})
    }
}

pub(super) async fn wait_for_proceed(root: &Path) {
    let deadline = Instant::now() + Duration::from_secs(40);
    while !root.join("closing-proceed.json").exists() {
        assert!(
            Instant::now() < deadline,
            "Original closing parent did not release its fixture barrier"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

pub(super) async fn exercise_closing_rogue(root: &Path) {
    let deadline = Instant::now() + Duration::from_secs(50);
    while !root.join("closing-rogue-request.json").exists() {
        assert!(
            Instant::now() < deadline,
            "Original closing peer request missing"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let (endpoint, pid, q): (String, u32, KeeperBridgeClosingRequest) =
        serde_json::from_slice(&fs::read(root.join("closing-rogue-request.json")).unwrap())
            .unwrap();
    let r: KeeperBridgeClosingResponse = ipc::call(&endpoint, pid, &q).await.unwrap();
    assert!(matches!(
        r.result,
        KeeperBridgeClosingResult::Rejected { .. }
    ));
    publish(
        &root.join("closing-rogue-checked.json"),
        &serde_json::json!({"process":infrastructure::stamp(std::process::id()).unwrap(),"rejected":true}),
    );
}
