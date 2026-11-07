//! A fresh observation of original custody, independent of SQLite versions.
use super::*;

pub(in crate::supervisor) fn respond(
    original: Option<&KeeperBinding>,
    q: Option<&KeeperDiscoveryRequest>,
    peer_pid: u32,
    physical: impl FnOnce(u32, &KeeperBinding) -> Result<()>,
) -> KeeperDiscoveryResponse {
    std::hint::black_box(KEEPER_DISCOVERY_MARKER);
    let result = (|| {
        let q = q.ok_or("Invalid keeper discovery frame; no fallback")?;
        if q.keeper_discovery_version != KEEPER_DISCOVERY_CONTRACT
            || q.binding.selection_sha256.is_some()
        {
            return Err("Invalid keeper discovery version or supplied selection".into());
        }
        let original = original.ok_or("Original keeper custody is unavailable")?;
        let mut expected = original.clone();
        expected.selection_sha256 = None;
        if q.binding != expected || peer_pid != original.worker.process_id {
            return Err(
                "Keeper discovery requires the actual original Active child and binding".into(),
            );
        }
        // Reuse the frozen probe's full correlation/binding checks. Selection
        // comes only from the original in-memory custody, never caller/SQL.
        let probe = KeeperProbeRequest {
            keeper_probe_version: KEEPER_PROBE_CONTRACT,
            request_id: q.request_id.clone(),
            binding: original.clone(),
        };
        validate(&probe)?;
        physical(peer_pid, original)?;
        Ok(KeeperProbeResult::Observed {
            binding: Box::new(original.clone()),
            observed_at_ms: clock()?,
        })
    })()
    .unwrap_or_else(|message| KeeperProbeResult::Rejected { message });
    KeeperDiscoveryResponse {
        keeper_discovery_version: KEEPER_DISCOVERY_CONTRACT,
        request_id: q
            .filter(|q| canonical_uuid(&q.request_id))
            .map(|q| q.request_id.clone()),
        result,
    }
}

fn accept(
    q: &KeeperDiscoveryRequest,
    r: KeeperDiscoveryResponse,
    before: u64,
    after: u64,
) -> Result<KeeperBinding> {
    if q.keeper_discovery_version != KEEPER_DISCOVERY_CONTRACT
        || q.binding.selection_sha256.is_some()
        || r.keeper_discovery_version != KEEPER_DISCOVERY_CONTRACT
        || r.request_id.as_ref() != Some(&q.request_id)
    {
        return Err("Keeper discovery changed version, correlation or original nomination".into());
    }
    let KeeperProbeResult::Observed {
        binding,
        observed_at_ms,
    } = r.result
    else {
        return Err("Original keeper refused discovery; no SQL or legacy fallback".into());
    };
    let probe = KeeperProbeRequest {
        keeper_probe_version: KEEPER_PROBE_CONTRACT,
        request_id: q.request_id.clone(),
        binding: (*binding).clone(),
    };
    validate(&probe)?;
    let mut nomination = (*binding).clone();
    nomination.selection_sha256 = None;
    if nomination != q.binding || before > observed_at_ms || observed_at_ms > after {
        return Err("Keeper discovery changed original Active binding or observation clock".into());
    }
    Ok(*binding)
}

/// Only the actual original activated worker can call this. No DB is opened;
/// the returned capture retains the same bounded, exact process/Job checks.
pub async fn discover_original_keeper(
    directory: &Path,
    nomination: &KeeperBinding,
) -> Result<KeeperProbeCapture> {
    let deadline = Instant::now() + CAPTURE_TIMEOUT;
    let before = clock()?;
    if nomination.selection_sha256.is_some() || std::process::id() != nomination.worker.process_id {
        return Err("Only the original activated worker with an unselected nomination may discover its keeper".into());
    }
    let mut capture = KeeperProbeCapture {
        binding: nomination.clone(),
        worker: PinnedProcess::live(&nomination.worker).map_err(error)?,
        keeper: PinnedProcess::live(&nomination.coordinator).map_err(error)?,
        deadline,
    };
    capture.require_current()?;
    let q = KeeperDiscoveryRequest {
        keeper_discovery_version: KEEPER_DISCOVERY_CONTRACT,
        request_id: uuid::Uuid::new_v4().to_string(),
        binding: nomination.clone(),
    };
    let endpoint = ipc::endpoint(directory, &nomination.launch_id).map_err(error)?;
    let r = ipc::call(&endpoint, nomination.coordinator.process_id, &q)
        .await
        .map_err(error)?;
    capture.binding = accept(&q, r, before, clock()?)?;
    capture.require_current()?;
    Ok(capture)
}

#[cfg(test)]
mod tests;
