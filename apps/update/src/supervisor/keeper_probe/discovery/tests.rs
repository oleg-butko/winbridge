use super::*;

fn query() -> (KeeperBinding, KeeperDiscoveryRequest) {
    let original = crate::bootstrap::tests::fixture().previous;
    let mut nomination = original.clone();
    nomination.selection_sha256 = None;
    let q = KeeperDiscoveryRequest {
        keeper_discovery_version: 1,
        request_id: uuid::Uuid::new_v4().to_string(),
        binding: nomination,
    };
    (original, q)
}

#[test]
fn discovery_requires_current_custody_and_original_peer_before_physical_checks() {
    let (original, q) = query();
    for fault in 0..13 {
        let mut q = q.clone();
        let mut peer = original.worker.process_id;
        match fault {
            0 => peer = original.coordinator.process_id,
            1 => q.keeper_discovery_version = 2,
            2 => q.request_id = "invalid".into(),
            3 => q.binding.selection_sha256 = original.selection_sha256.clone(),
            4 => q.binding.generation = uuid::Uuid::new_v4().to_string(),
            5 => q.binding.worker.birth.push('1'),
            6 => q.binding.coordinator.birth.push('1'),
            7 => q.binding.job_name.push_str("-foreign"),
            8 => q.binding.context.instance_id.push_str("-foreign"),
            9 => q.binding.finalization_command_sha256 = "0".repeat(64),
            10 => q.binding.worker.host_id = "0".repeat(64),
            11 => q.binding.context.journal_incarnation = uuid::Uuid::new_v4().to_string(),
            _ => q.binding.launch_id = uuid::Uuid::new_v4().to_string(),
        }
        let r = respond(Some(&original), Some(&q), peer, |_, _| {
            panic!("Untrusted discovery reached physical queries")
        });
        assert!(
            matches!(r.result, KeeperProbeResult::Rejected { .. }),
            "fault {fault}"
        );
    }
    for (original, q) in [(None, Some(&q)), (Some(&original), None)] {
        let r = respond(original, q, 1, |_, _| panic!("Missing custody/frame"));
        assert!(matches!(r.result, KeeperProbeResult::Rejected { .. }));
    }
}

#[test]
fn discovered_selection_requires_physical_confirmation_and_frozen_response_scope() {
    let (original, q) = query();
    let mut calls = 0;
    let r = respond(
        Some(&original),
        Some(&q),
        original.worker.process_id,
        |pid, b| {
            calls += 1;
            assert_eq!(pid, original.worker.process_id);
            assert_eq!(b, &original);
            Ok(())
        },
    );
    assert_eq!(calls, 1);
    assert_eq!(
        accept(&q, r.clone(), 0, clock().unwrap()).unwrap(),
        original
    );
    for fault in 0..9 {
        let mut bad = r.clone();
        match fault {
            0 => bad.keeper_discovery_version = 2,
            1 => bad.request_id = None,
            2 => bad.request_id = Some(uuid::Uuid::new_v4().to_string()),
            _ => {
                if let KeeperProbeResult::Observed {
                    binding,
                    observed_at_ms,
                } = &mut bad.result
                {
                    match fault {
                        3 => binding.selection_sha256 = None,
                        4 => binding.selection_sha256 = Some("invalid".into()),
                        5 => binding.worker.birth.push('1'),
                        6 => binding.finalization_command_id = uuid::Uuid::new_v4().to_string(),
                        7 => *observed_at_ms = u64::MAX,
                        _ => binding.coordinator.process_id += 1,
                    }
                }
            }
        }
        assert!(
            accept(&q, bad, 0, clock().unwrap()).is_err(),
            "fault {fault}"
        );
    }
    assert!(accept(&q, r, clock().unwrap() + 1, clock().unwrap()).is_err());
    let r = respond(
        Some(&original),
        Some(&q),
        original.worker.process_id,
        |_, _| Err("Exact process/Job query failed".into()),
    );
    assert!(accept(&q, r, 0, clock().unwrap()).is_err());
}

#[test]
fn discovery_wire_is_distinct_strict_and_never_deserializes_legacy_probe() {
    let (_, q) = query();
    let raw = serde_json::to_string(&q).unwrap();
    let decoded: KeeperDiscoveryRequest = serde_json::from_str(&raw).unwrap();
    assert_eq!(decoded, q);
    assert!(serde_json::from_str::<KeeperProbeRequest>(&raw).is_err());
    for extra in [
        "\"keeperProbeVersion\":1,",
        "\"keeperDiscoveryVersion\":1,",
        "\"token\":\"secret\",",
    ] {
        let bad = raw.replacen('{', &format!("{{{extra}"), 1);
        assert!(serde_json::from_str::<KeeperDiscoveryRequest>(&bad).is_err());
    }
}

#[tokio::test]
async fn discovery_cannot_contact_keeper_from_another_process_or_selected_data() {
    let (original, q) = query();
    let dir = tempfile::tempdir().unwrap();
    for binding in [original, q.binding] {
        let error = discover_original_keeper(dir.path(), &binding)
            .await
            .err()
            .unwrap();
        assert!(error.contains("Only the original activated worker"));
    }
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[cfg(windows)]
mod native;
