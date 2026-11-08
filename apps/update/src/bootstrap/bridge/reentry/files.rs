//! V2 file preparation only. No original session, SQL or Start authority.
use super::*;

pub struct ForwardReentryUpdater {
    image: Pinned,
    descriptor: ArtifactDescriptor,
    source: UpdateSourcePin,
    schema: u32,
    flavor: UpdaterBuildFlavor,
}
impl ForwardReentryUpdater {
    /// File/provenance information only, never an original-session grant.
    pub fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"image":self.image.evidence,"descriptor":self.descriptor,"source":self.source,
            "updaterJournalSchema":self.schema,"buildFlavor":self.flavor,"originalAuthority":false})
    }

    pub fn from_managed_build(
        project: &Path,
        image: &Path,
        source: &UpdateSourcePin,
    ) -> Result<Self> {
        let root = local(project)?;
        let path = local(image)?;
        need(
            root.is_dir() && path != root && path.starts_with(&root),
            "Reentry updater is outside managed project scope",
        )?;
        let image = artifact::pin(&path)?;
        let queried = artifact::query_image(&path, ArtifactRole::Updater)?;
        verify_build(&queried.descriptor, source)?;
        need(
            queried.image == image.evidence && queried.cleanup_verified,
            "Reentry managed image/provenance/cleanup changed",
        )?;
        let support =
            crate::bootstrap_support::inspect_reentry(&image.evidence, &queried.descriptor)?
                .ok_or("Managed updater has no V2 reentry query; no flag fallback")?;
        need(
            support.reentry_contract == Some(KEEPER_BRIDGE_REENTRY_CONTRACT)
                && (crate::journal::UPDATE_SCHEMA_VERSION..=i32::MAX as u32)
                    .contains(&support.updater_journal_schema)
                && (support.build_flavor != UpdaterBuildFlavor::Validation
                    || cfg!(feature = "update-validation")),
            "Managed updater does not implement complete V2 reentry/schema/flavor",
        )?;
        Ok(Self {
            image,
            descriptor: queried.descriptor,
            source: source.clone(),
            schema: support.updater_journal_schema,
            flavor: support.build_flavor,
        })
    }
}
#[must_use = "Retain write-once V2 files and original worker/closing custody after a partial bind"]
pub struct PreparedReentryFiles {
    pub(super) base: Box<PreparedBridgeFiles>,
    pub(super) input: Option<UpdaterBridgeReentryBootstrap>,
    pub(super) ticket: Option<KeeperBridgeReentryTicket>,
}
impl PreparedReentryFiles {
    #[cfg(windows)]
    pub fn prepare(
        c: BridgeFileContext<'_>,
        fresh: ForwardReentryUpdater,
        previous: &OriginalBridgeClosingWitness<'_>,
        mut original: impl FnMut() -> Result<()>,
        copy_guard: impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        previous.require_current()?;
        original()?;
        let old = previous.input();
        let cfg = c.configurations.updater_evidence();
        let worker_cfg = c.configurations.worker_evidence();
        need(
            cfg.sha256 == old.updater_config.sha256
                && cfg.bytes == old.updater_config.bytes
                && cfg.file_identity == old.updater_config.file_identity
                && worker_cfg.sha256 == old.worker_config.sha256
                && worker_cfg.bytes == old.worker_config.bytes
                && worker_cfg.file_identity == old.worker_config.file_identity,
            "Reentry changed the actual original configuration files",
        )?;

        need(c.request.expected==old.request.expected && c.worker==&old.worker && c.keeper_owner_id==old.keeper_owner_id
            && c.keeper_owner_epoch==old.keeper_owner_epoch && c.request.idempotency_key!=old.request.idempotency_key,
            "Reentry files changed original Active/worker/historical parent or reused the old request")?;
        let from = match &previous.observation().report.subject {
            KeeperBridgeClosingSubject::NoSqlAttempt { .. } => old.original_journal_schema,
            KeeperBridgeClosingSubject::BeforeSourceAborted {
                updater_journal_schema,
                ..
            } => *updater_journal_schema,
        };
        need(
            fresh.schema >= from,
            "Reentry updater would downgrade the known closing schema",
        )?;
        // Reuse physical staging only. Neither this private conversion nor its
        // nested V1 metadata is exposed as a V1 original-session permission.
        let fresh = ForwardUpdater {
            image: fresh.image,
            descriptor: fresh.descriptor,
            source: fresh.source,
            schema: fresh.schema,
            flavor: fresh.flavor,
        };
        let base = PreparedBridgeFiles::prepare(
            c,
            fresh,
            || {
                original()?;
                previous.require_current()
            },
            copy_guard,
        )?;
        Ok(Self {
            base: Box::new(base),
            input: None,
            ticket: None,
        })
    }
    pub fn require_current(&self) -> Result<()> {
        self.base.require_current()
    }
    #[cfg(windows)]
    pub fn write_bootstrap(
        &mut self,
        previous: &OriginalBridgeClosingWitness<'_>,
        predecessor: Option<SupervisorProcess>,
        at: u64,
        mut original: impl FnMut() -> Result<()>,
    ) -> Result<KeeperBridgeReentryTicket> {
        previous.require_current()?;
        let old = previous.input();
        let previous_binding = previous.observation().report.binding();
        let previous_sha = previous.observation().report_sha256.clone();
        let (base, input) = (&mut self.base, &mut self.input);
        let ticket = base.write_bootstrap_encoded(
            &old.keeper,
            predecessor,
            at,
            || {
                original()?;
                previous.require_current()
            },
            |inner| {
                let e = UpdaterBridgeReentryBootstrap {
                    reentry_version: KEEPER_BRIDGE_REENTRY_CONTRACT,
                    original: inner.clone(),
                    previous: previous_binding.clone(),
                    previous_report_sha256: previous_sha.clone(),
                };
                validate_bridge_reentry_bootstrap(&e)?;
                let bytes = serde_json::to_vec(&e).map_err(|e| e.to_string())?;
                *input = Some(e);
                Ok(bytes)
            },
        )?;
        let ticket = KeeperBridgeReentryTicket {
            launch: ticket,
            previous: previous_binding,
            previous_report_sha256: previous_sha,
        };
        self.ticket = Some(ticket.clone());
        Ok(ticket)
    }
    pub fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"files":self.base.diagnostics(),"reentryInputHeld":self.input.is_some(),"reentryTicketHeld":self.ticket.is_some(),
            "originalAuthority":false,"updaterJournalRead":false,"startAttempted":false})
    }
}
