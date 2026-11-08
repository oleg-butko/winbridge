//! Forward keeper launch shares the legacy slot/child. Never opens updater SQL.
use super::*;

pub(in crate::supervisor) fn rejected(
    q: Option<&KeeperBridgeLaunchRequest>,
    message: impl Into<String>,
) -> KeeperBridgeLaunchResponse {
    std::hint::black_box(KEEPER_BRIDGE_LAUNCH_MARKER);
    KeeperBridgeLaunchResponse {
        keeper_bridge_launch_version: KEEPER_BRIDGE_LAUNCH_CONTRACT,
        request_id: q
            .filter(|q| uuid(&q.request_id))
            .map(|q| q.request_id.clone()),
        result: KeeperBridgeLaunchResult::Rejected {
            message: message.into(),
        },
    }
}

#[cfg(any(windows, test))]
fn validate_request(q: &KeeperBridgeLaunchRequest, slot: Option<LaunchProtocol>) -> Result<()> {
    if q.keeper_bridge_launch_version != KEEPER_BRIDGE_LAUNCH_CONTRACT
        || !uuid(&q.request_id)
        || (!matches!(q.command, KeeperBridgeLaunchCommand::Probe {})
            && slot.is_some_and(|p| p != LaunchProtocol::Bridge(KEEPER_BRIDGE_LAUNCH_CONTRACT)))
    {
        return Err("Keeper bridge launch version/correlation/original protocol rejected".into());
    }
    Ok(())
}

#[cfg(any(windows, test))]
pub(crate) fn validate(t: &KeeperBridgeLaunchTicket, b: &KeeperBinding) -> Result<()> {
    let ids = [
        &t.session_id,
        &t.launch_id,
        &b.update_id,
        &b.launch_id,
        &b.generation,
    ];
    if !ids.iter().all(|s| uuid(s))
        || !(0..ids.len()).all(|i| ((i + 1)..ids.len()).all(|j| ids[i] != ids[j]))
        || !hash(&t.token)
        || !text(&t.excluded_job, 1024)
        || t.excluded_job == b.job_name
        || t.prepared_at_ms
            .checked_add(KEEPER_BRIDGE_LAUNCH_STARTUP_MS)
            != Some(t.startup_deadline_at_ms)
        || winbridge_core::update::keeper_launch_deadline(
            t.prepared_at_ms,
            Some(t.startup_deadline_at_ms),
        )
        .is_err()
        || !text(&t.stdout_identity, 512)
        || !text(&t.stderr_identity, 512)
    {
        return Err("Keeper bridge launch session/domain/budget rejected".into());
    }
    for (f, max) in [
        (&t.image, 256 * 1024 * 1024),
        (&t.config, 65536),
        (&t.envelope, 65536),
    ] {
        if !hash(&f.sha256) || !(1..=max).contains(&f.bytes) || !text(&f.file_identity, 512) {
            return Err("Keeper bridge launch file pin rejected".into());
        }
    }
    let files = [
        &t.image.file_identity,
        &t.config.file_identity,
        &t.envelope.file_identity,
        &t.stdout_identity,
        &t.stderr_identity,
    ];
    if !(0..files.len()).all(|i| ((i + 1)..files.len()).all(|j| files[i] != files[j])) {
        return Err("Keeper bridge launch files alias".into());
    }
    Ok(())
}

#[cfg(any(windows, test))]
pub(crate) fn ticket_sha(t: &KeeperBridgeLaunchTicket) -> Result<String> {
    let mut value = serde_json::to_value(t).map_err(error)?;
    value["token"] = sha256(t.token.as_bytes()).into();
    let mut bytes = b"winbridge.keeper.bridge-launch.v1\n".to_vec();
    bytes.extend(winbridge_protocol::canonical_evidence_json(&value).map_err(error)?);
    Ok(sha256(&bytes))
}

#[cfg(any(windows, test))]
impl Machine {
    fn require_bridge_ready_time(&self, at: u64) -> Result<()> {
        let s = self.slot.as_ref().ok_or("Original bridge launch missing")?;
        let prepared = s
            .expires_at_ms
            .checked_sub(KEEPER_BRIDGE_LAUNCH_STARTUP_MS)
            .ok_or("Original bridge startup counter invalid")?;
        if self.slot_contract != Some(LaunchProtocol::Bridge(KEEPER_BRIDGE_LAUNCH_CONTRACT))
            || at < prepared
            || at >= s.expires_at_ms
        {
            return Err("Original bridge Ready confirmation deadline expired; no renewal".into());
        }
        Ok(())
    }
    pub(super) fn ready_bridge(
        &mut self,
        id: &str,
        fingerprint: &str,
        process: &SupervisorProcess,
        at: u64,
    ) -> Result<KeeperLaunchStatus> {
        self.require_bridge_ready_time(at)?;
        self.ready(id, fingerprint, process)
    }
    pub(super) fn start_bridge(
        &mut self,
        b: &KeeperBinding,
        t: &KeeperBridgeLaunchTicket,
        at: u64,
        create: impl FnOnce() -> std::result::Result<SupervisorProcess, CreationFailure>,
    ) -> Result<KeeperLaunchStatus> {
        validate(t, b)?;
        self.reserve(
            &t.launch_id,
            ticket_sha(t)?,
            LaunchProtocol::Bridge(KEEPER_BRIDGE_LAUNCH_CONTRACT),
            t.prepared_at_ms..t.startup_deadline_at_ms,
            at,
            create,
        )
    }
}

#[cfg(windows)]
impl Actor {
    pub(in crate::supervisor) fn handle_bridge(
        &mut self,
        r: &SupervisorRecord,
        c: &crate::activation::ActivationKeeperCustody,
        q: &KeeperBridgeLaunchRequest,
        pid: u32,
    ) -> KeeperBridgeLaunchResponse {
        std::hint::black_box(KEEPER_BRIDGE_LAUNCH_MARKER);
        let outcome = (|| -> Result<KeeperBridgeLaunchResult> {
            validate_request(q, self.machine.slot_contract)?;
            c.require_bootstrap_peer(pid, &q.binding)?;
            // Probe/invalid observation cannot create or replace a slot/child.
            if matches!(q.command, KeeperBridgeLaunchCommand::Probe {}) {
                return Ok(KeeperBridgeLaunchResult::Available {
                    predecessor: c.bootstrap_predecessor(),
                });
            }
            if let Some(child) = self.child.as_mut() {
                if child.exited().map_err(error)? {
                    if let Some(s) = self.machine.slot.as_mut() {
                        s.phase = KeeperLaunchPhase::Exited;
                        s.reason = Some("Created coordinator exited; no replay".into());
                    }
                }
            }
            let status = match &q.command {
                KeeperBridgeLaunchCommand::Probe {} => unreachable!(),
                KeeperBridgeLaunchCommand::Start { ticket } => {
                    let original = self.machine.slot.is_none();
                    let child = &mut self.child;
                    let excluded = &mut self.excluded_job;
                    let retained_ticket = &mut self.bridge_ticket;
                    let status = self.machine.start_bridge(&q.binding, ticket, now()?, || {
                        // Same slot, before any create/query. A failed/unknown
                        // create keeps this ticket but cannot attest a child.
                        *retained_ticket = Some(ticket.clone());
                        let made = create(r, c, &q.binding, ticket, pid)?;
                        let p = made.identity.clone();
                        *child = Some(made);
                        *excluded = Some(ticket.excluded_job.clone());
                        Ok(p)
                    })?;
                    if original {
                        eprintln!(
                            "WinBridge keeper {}",
                            serde_json::json!({
                                "event":"coordinator_bridge_launch_attempt","keeperPid":std::process::id(),
                                "workerPid":pid,"sessionId":ticket.session_id,"launchId":status.launch_id,
                                "ticketSha256":status.ticket_sha256,"phase":status.phase,"process":status.process,
                                "expiresAtMs":status.expires_at_ms,"reason":status.reason
                            })
                        );
                    }
                    status
                }
                KeeperBridgeLaunchCommand::Observe {
                    launch_id,
                    ticket_sha256,
                } => self.machine.observe(launch_id, ticket_sha256)?,
                KeeperBridgeLaunchCommand::ConfirmReady {
                    launch_id,
                    ticket_sha256,
                    process,
                } => {
                    self.machine.require_bridge_ready_time(now()?)?;
                    let saved = self.machine.observe(launch_id, ticket_sha256)?;
                    if saved.process.as_ref() != Some(process)
                        || self.child.as_ref().map(|c| &c.identity) != Some(process)
                    {
                        return Err("Bridge Ready changed original created process".into());
                    }
                    let pin = infrastructure::PinnedProcess::live(process).map_err(error)?;
                    pin.require_outside_job(&q.binding.job_name)
                        .map_err(error)?;
                    pin.require_outside_job(
                        self.excluded_job
                            .as_deref()
                            .ok_or("Original excluded domain missing")?,
                    )
                    .map_err(error)?;
                    self.machine
                        .ready_bridge(launch_id, ticket_sha256, process, now()?)?
                }
            };
            Ok(KeeperBridgeLaunchResult::Status {
                status: Box::new(status),
            })
        })();
        match outcome {
            Ok(result) => KeeperBridgeLaunchResponse {
                keeper_bridge_launch_version: KEEPER_BRIDGE_LAUNCH_CONTRACT,
                request_id: Some(q.request_id.clone()),
                result,
            },
            Err(e) => rejected(Some(q), e),
        }
    }
}

#[cfg(windows)]
fn create(
    r: &SupervisorRecord,
    c: &crate::activation::ActivationKeeperCustody,
    b: &KeeperBinding,
    t: &KeeperBridgeLaunchTicket,
    pid: u32,
) -> std::result::Result<InfrastructureChild, CreationFailure> {
    create_mode(r, c, b, t, pid, None)
}
#[cfg(windows)]
pub(super) fn create_reentry(
    r: &SupervisorRecord,
    c: &crate::activation::ActivationKeeperCustody,
    b: &KeeperBinding,
    t: &KeeperBridgeLaunchTicket,
    pid: u32,
    current_schema: u32,
) -> std::result::Result<InfrastructureChild, CreationFailure> {
    create_mode(r, c, b, t, pid, Some(current_schema))
}
#[cfg(windows)]
fn create_mode(
    r: &SupervisorRecord,
    c: &crate::activation::ActivationKeeperCustody,
    b: &KeeperBinding,
    t: &KeeperBridgeLaunchTicket,
    pid: u32,
    reentry_schema: Option<u32>,
) -> std::result::Result<InfrastructureChild, CreationFailure> {
    let prepared = (|| -> Result<_> {
        c.require_bootstrap_peer(pid, b)?;
        c.require_predecessor_exited(t.predecessor.as_ref())?;
        let runtime = local(Path::new(&r.spec.runtime_directory))?;
        let helper = runtime
            .join("update-bridge")
            .join(&t.session_id)
            .join("supervisor");
        let pin = |path: &Path, wanted: &KeeperLaunchFile| -> Result<crate::artifact::Pinned> {
            let p = crate::artifact::pin(path)?;
            winbridge_platform::require_single_link_handle(&p.file).map_err(error)?;
            if p.evidence.sha256 != wanted.sha256
                || p.evidence.bytes != wanted.bytes
                || p.evidence.file_identity != wanted.file_identity
            {
                return Err("Keeper bridge file changed from original ticket".into());
            }
            Ok(p)
        };
        let image = pin(&helper.join("winbridge-update.exe"), &t.image)?;
        let config = pin(&runtime.join("winbridge-update.local.json"), &t.config)?;
        let envelope = pin(&helper.join("bootstrap.json"), &t.envelope)?;
        // Never guess an internal flag on an older/unsupported executable.
        let descriptor = crate::artifact::query_image(
            Path::new(&image.evidence.path),
            winbridge_protocol::ArtifactRole::Updater,
        )?;
        if descriptor.image != image.evidence || !descriptor.cleanup_verified {
            return Err("Keeper bridge image descriptor changed".into());
        }
        if let Some(current_schema) = reentry_schema {
            let support =
                crate::bootstrap_support::inspect_reentry(&image.evidence, &descriptor.descriptor)?
                    .ok_or("Fresh updater has no V2 reentry query marker; no flag fallback")?;
            if support.reentry_contract != Some(KEEPER_BRIDGE_REENTRY_CONTRACT)
                || support.updater_journal_schema < current_schema
            {
                return Err(
                    "Fresh updater does not implement complete V2 reentry; no coordinator created"
                        .into(),
                );
            }
        } else {
            let support =
                crate::bootstrap_support::inspect(&image.evidence, &descriptor.descriptor)?
                    .ok_or("Keeper bridge updater has no bootstrap marker; no flag fallback")?;
            if support.support.future_schema_bridge_contract != Some(1) {
                return Err("Fresh updater does not implement bridge1; no process created".into());
            }
        }
        let output = |name: &str, id: &str| -> Result<File> {
            let path = helper.join(name);
            winbridge_platform::require_safe_path(&path).map_err(error)?;
            use std::os::windows::fs::OpenOptionsExt;
            use windows_sys::Win32::Storage::FileSystem::{FILE_SHARE_READ, FILE_SHARE_WRITE};
            let f = OpenOptions::new()
                .append(true)
                .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
                .open(path)
                .map_err(error)?;
            winbridge_platform::require_single_link_handle(&f).map_err(error)?;
            if winbridge_platform::file_identity(&f).map_err(error)? != id {
                return Err("Keeper bridge output changed".into());
            }
            Ok(f)
        };
        let outputs = [
            output("stdout.log", &t.stdout_identity)?,
            output("stderr.log", &t.stderr_identity)?,
        ];
        let parent = infrastructure::PinnedProcess::live(&b.coordinator).map_err(error)?;
        startup_remaining(t.prepared_at_ms, Some(t.startup_deadline_at_ms), now()?)?;
        c.require_bootstrap_peer(pid, b)?;
        c.require_predecessor_exited(t.predecessor.as_ref())?;
        Ok((runtime, image, config, envelope, outputs, parent))
    })()
    .map_err(|reason| CreationFailure {
        reason,
        may_have_created: false,
    })?;
    let (runtime, image, config, _envelope, outputs, parent) = prepared;
    let args = vec![
        "--config".into(),
        config.evidence.path.clone(),
        if reentry_schema.is_some() {
            "bridge-reentry-internal"
        } else {
            "bridge-internal"
        }
        .into(),
        t.session_id.clone(),
        t.launch_id.clone(),
        t.token.clone(),
    ];
    let mut child = InfrastructureChild::spawn_excluding_jobs(
        &parent,
        [&b.job_name, &t.excluded_job],
        Path::new(&image.evidence.path),
        &args,
        &runtime,
        outputs,
    )
    .map_err(|e| CreationFailure {
        reason: format!("Keeper bridge creation unconfirmed; no replay: {e}"),
        may_have_created: true,
    })?;
    child.detached();
    Ok(child)
}

#[cfg(test)]
pub(super) mod tests;
