//! Receipts from THIS in-memory operation, not authority from a saved DB row.
use super::*;
use winbridge_protocol::update::{
    KeeperBridgeOpeningPhaseV2, KeeperBridgeOpeningReceiptV2, KeeperBridgeOwnerStampV2,
};
struct Observation {
    data: serde_json::Value,
    receipt: Option<KeeperBridgeOpeningReceiptV2>,
}
fn stamp(snapshot: &Snapshot) -> KeeperBridgeOwnerStampV2 {
    KeeperBridgeOwnerStampV2 {
        owner_id: snapshot.owner_id.clone(),
        owner_epoch: snapshot.info.owner_epoch,
        journal_schema: snapshot.info.schema_version,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::journal) struct Snapshot {
    pub(in crate::journal) info: UpdateJournalInfo,
    pub(in crate::journal) owner_id: String,
}
impl Snapshot {
    pub(in crate::journal) fn with_info(c: &Connection, info: &UpdateJournalInfo) -> Result<Self> {
        // Legacy ordinary opens did not require the old owner's string to be a
        // UUID. Native admission still applies owner_stamp at its existing fence.
        let (owner_id, epoch): (String, i64) = c
            .query_row(
                "SELECT owner,epoch FROM installation WHERE singleton=1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(storage)?;
        let epoch = counter(epoch)?;
        if epoch != info.owner_epoch {
            return Err(storage("Opening owner/info snapshot changed"));
        }
        Ok(Self {
            info: info.clone(),
            owner_id,
        })
    }
    fn data(&self) -> serde_json::Value {
        serde_json::json!({"info":self.info,"ownerId":self.owner_id})
    }
}

pub(in crate::journal) struct Write {
    pub(in crate::journal) before: Snapshot,
    pub(in crate::journal) expected: Snapshot,
    pub(in crate::journal) acknowledged: bool,
}
impl Write {
    /// Captured BEFORE the first owner write, including its new random UUID.
    pub(in crate::journal) fn prepare(
        before: Snapshot,
        schema: u32,
        epoch: u64,
        owner: &str,
    ) -> Self {
        let mut expected = before.clone();
        expected.info.schema_version = schema;
        expected.info.owner_epoch = epoch;
        expected.owner_id = owner.into();
        Self {
            before,
            expected,
            acknowledged: false,
        }
    }
    fn data(&self) -> serde_json::Value {
        serde_json::json!({"before":self.before.data(),"expected":self.expected.data(),"acknowledged":self.acknowledged})
    }
}

#[derive(Default)]
pub(in crate::journal) struct Progress {
    pub(super) history: Option<History>,
    pub(in crate::journal) initial: Option<Snapshot>,
    pub(in crate::journal) migration: Option<Write>,
    pub(in crate::journal) claim: Option<Write>,
    observed: Option<Snapshot>,
}
impl Progress {
    pub(in crate::journal) fn initial(&mut self, snapshot: Snapshot) -> Result<()> {
        if self
            .initial
            .as_ref()
            .is_some_and(|first| first != &snapshot)
        {
            return Err(storage(
                "Original opening snapshot changed before migration",
            ));
        }
        self.initial = Some(snapshot);
        Ok(())
    }
    pub(in crate::journal) fn require_observation(
        &self,
        actual: &Snapshot,
    ) -> Result<&'static str> {
        let result = if let Some(write) = self.claim.as_ref().or(self.migration.as_ref()) {
            if actual == &write.expected {
                if self.claim.is_some() {
                    "claim_observed"
                } else {
                    "migration_observed"
                }
            } else if !write.acknowledged && actual == &write.before {
                if self.claim.is_some() {
                    "claim_not_committed"
                } else {
                    "migration_not_committed"
                }
            } else {
                return Err(storage(
                    "Original opening outcome differs from its own expected write",
                ));
            }
        } else if self.initial.as_ref() == Some(actual) {
            "unchanged"
        } else {
            return Err(storage("Original opening snapshot missing or changed"));
        };
        if self.observed.as_ref().is_some_and(|first| first != actual) {
            return Err(storage(
                "Original opening observation changed after resolution",
            ));
        }
        Ok(result)
    }
    pub(in crate::journal) fn remember(&mut self, actual: Snapshot) {
        self.observed = Some(actual);
    }
    pub(in crate::journal) fn data(&self) -> serde_json::Value {
        serde_json::json!({"historyRetained":self.history.is_some(),"initial":self.initial.as_ref().map(Snapshot::data),
            "migration":self.migration.as_ref().map(Write::data),"claim":self.claim.as_ref().map(Write::data),
            "observed":self.observed.as_ref().map(Snapshot::data)})
    }
}

impl MigratingOwnerFailure {
    #[cfg(all(test, windows))]
    pub(in crate::journal) fn fixture_journal(&self) -> &UpdateJournal {
        self.journal
            .as_ref()
            .expect("Original fixture writer retained")
    }
    /// Diagnostics only. These serialized values cannot restore a native scope,
    /// retire this writer, claim an owner or authorize a keeper closing report.
    pub fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"leaseRetained":self.lease_retained(),"writerRetained":self.journal.is_some(),
            "databasePinRetained":self.database.is_some() || self.journal.as_ref().is_some_and(|j|j.database_pin.is_some()),
            "possibleBackup":self.backup,"progress":self.progress.data(),"retirementAuthorized":false})
    }

    /// Resolve only THIS held operation. No reopen, migration, claim, SQL write,
    /// lease release or reconstruction from caller-supplied owner metadata.
    pub fn observe_without_admission(&mut self) -> Result<serde_json::Value> {
        self.observe_opening(false, None).map(|o| o.data)
    }
    /// Full original pre-effect history, still diagnostic data only. Native
    /// closing additionally requires its own immutable session/parent and peers.
    pub fn observe_original_history(&mut self) -> Result<serde_json::Value> {
        self.observe_opening(true, None).map(|o| o.data)
    }
    #[cfg(all(test, windows))]
    pub(crate) fn observe_pre_effects_without_admission(
        &mut self,
        spec: &BridgeAdmissionSpec,
        parent: &BridgeParentExpectation,
    ) -> Result<serde_json::Value> {
        self.observe_opening(true, Some((spec, parent)))
            .map(|o| o.data)
    }
    #[cfg(test)]
    pub(in crate::journal) fn opening_receipt_fixture(
        &mut self,
    ) -> Result<KeeperBridgeOpeningReceiptV2> {
        self.observe_opening(true, None)?
            .receipt
            .ok_or_else(|| storage("Original fixture receipt missing"))
    }
    pub(crate) fn observe_original_opening_receipt(
        &mut self,
        spec: &BridgeAdmissionSpec,
        parent: &BridgeParentExpectation,
    ) -> Result<KeeperBridgeOpeningReceiptV2> {
        self.observe_opening(true, Some((spec, parent)))?
            .receipt
            .ok_or_else(|| storage("Original opening history receipt missing"))
    }
    fn observe_opening(
        &mut self,
        history: bool,
        scope: Option<(&BridgeAdmissionSpec, &BridgeParentExpectation)>,
    ) -> Result<Observation> {
        let journal = self.journal.as_mut().ok_or_else(|| {
            storage("Original opening writer unavailable; retain original attempt")
        })?;
        let lock = self
            .lock
            .as_ref()
            .ok_or_else(|| storage("Original opening lease unavailable"))?;
        observe(
            Writer {
                connection: &mut journal.connection,
                directory: &journal.directory,
                database: journal.database_pin.as_ref().or(self.database.as_ref()),
                authority: None,
            },
            lock,
            &mut self.progress,
            history,
            scope,
        )
    }
}
struct Writer<'a> {
    connection: &'a mut Connection,
    directory: &'a Path,
    database: Option<&'a File>,
    authority: Option<&'a UpdateAuthority>,
}
fn no_admission(
    c: &Connection,
    spec: &BridgeAdmissionSpec,
    parent: &BridgeParentExpectation,
) -> Result<()> {
    spec.validate()?;
    parent.validate()?;
    let installed = installation_info(c)?;
    if installed.installation_id != spec.request.expected.installation_id
        || installed.scope_sha256 != spec.request.expected.scope_sha256
    {
        return Err(storage("Original opening installation/scope changed"));
    }
    bridge_preflight::validate_parent_role(c, spec, parent)?;
    // A pre-existing terminal root with the same idempotency key is not ours.
    // The complete before/actual history match proves no root was added/changed;
    // refusing that unchanged root here would strand an ordinary duplicate.

    if bridge_admission::read(c, &spec.session_id)?.is_some()
        || bridge_admission::read(c, &spec.launch_id)?.is_some()
    {
        return Err(storage("Original opening has an admission for this session/launch; use its original admission attempt"));
    }
    Ok(())
}
fn observe(
    w: Writer<'_>,
    lock: &File,
    progress: &mut Progress,
    history: bool,
    scope: Option<(&BridgeAdmissionSpec, &BridgeParentExpectation)>,
) -> Result<Observation> {
    require_lock(w.directory, lock)?;
    require_database(w.directory, w.database)?;
    if !w.connection.is_autocommit() {
        return Err(storage(
            "Original opening transaction still open; no commit or rollback issued",
        ));
    }
    let tx = w.connection.transaction().map_err(storage)?;
    if let Some(owner) = w.authority {
        check_authority(&tx, owner)?;
    }
    let info = info(&tx)?;
    if info.active_update_id.is_some() || supervisor::active(&tx)? {
        return Err(storage(
            "Opening observation has an active root/supervisor; use its original admission path",
        ));
    }
    let actual = Snapshot::with_info(&tx, &info)?;
    let outcome = progress.require_observation(&actual)?;
    let digest = if history {
        let before = progress
            .initial
            .as_ref()
            .ok_or_else(|| storage("Original opening before snapshot missing"))?;
        Some(
            progress
                .history
                .as_ref()
                .ok_or_else(|| {
                    storage("Original pre-effect history unavailable; no replacement snapshot")
                })?
                .require(&tx, before.info.schema_version, actual.info.schema_version)?,
        )
    } else {
        None
    };
    if let Some((spec, parent)) = scope {
        no_admission(&tx, spec, parent)?;
    }
    tx.commit().map_err(storage)?;
    require_lock(w.directory, lock)?;
    require_database(w.directory, w.database)?;
    let mut data = serde_json::json!({"outcome":outcome,"snapshot":actual.data(),"leaseRetained":true,
        "writerRetained":true,"retirementAuthorized":false,"nativeAuthorityRestored":false});
    let receipt = if let Some(digest) = digest {
        data["historyVerified"] = true.into();
        data["historySha256"] = digest.clone().into();
        let before = progress.initial.as_ref().expect("Checked original history");
        let phase = if progress
            .claim
            .as_ref()
            .is_some_and(|w| w.expected == actual)
        {
            KeeperBridgeOpeningPhaseV2::Claimed
        } else if progress
            .migration
            .as_ref()
            .is_some_and(|w| w.expected == actual)
        {
            KeeperBridgeOpeningPhaseV2::Migrated
        } else if before == &actual {
            KeeperBridgeOpeningPhaseV2::Unchanged
        } else {
            return Err(storage(
                "Original opening phase is not one of its own writes",
            ));
        };
        Some(KeeperBridgeOpeningReceiptV2 {
            installation_id: actual.info.installation_id.clone(),
            scope_sha256: actual.info.scope_sha256.clone(),
            before: stamp(before),
            current: stamp(&actual),
            phase,
            before_history_sha256: progress
                .history
                .as_ref()
                .expect("Checked original history")
                .sha256()?,
            current_history_sha256: digest,
        })
    } else {
        None
    };
    if let Some((spec, _)) = scope {
        data["sessionId"] = spec.session_id.clone().into();
        data["launchId"] = spec.launch_id.clone().into();
        data["admissionAbsent"] = true.into();
    }
    progress.remember(actual);
    Ok(Observation { data, receipt })
}
impl UpdateJournal {
    /// Data observation of THIS successful opening only. A cold owner, a
    /// cloned string/row or another lock cannot reconstruct its before state.
    pub fn observe_original_opening(
        &mut self,
        owner: &UpdateAuthority,
    ) -> Result<serde_json::Value> {
        self.observe_opening_history(owner, None).map(|o| o.data)
    }
    #[cfg(all(test, windows))]
    pub(crate) fn observe_pre_effects_without_admission(
        &mut self,
        owner: &UpdateAuthority,
        spec: &BridgeAdmissionSpec,
        parent: &BridgeParentExpectation,
    ) -> Result<serde_json::Value> {
        self.observe_opening_history(owner, Some((spec, parent)))
            .map(|o| o.data)
    }
    pub(crate) fn observe_original_opening_receipt(
        &mut self,
        owner: &UpdateAuthority,
        spec: &BridgeAdmissionSpec,
        parent: &BridgeParentExpectation,
    ) -> Result<KeeperBridgeOpeningReceiptV2> {
        self.observe_opening_history(owner, Some((spec, parent)))?
            .receipt
            .ok_or_else(|| storage("Original opening history receipt missing"))
    }
    fn observe_opening_history(
        &mut self,
        owner: &UpdateAuthority,
        scope: Option<(&BridgeAdmissionSpec, &BridgeParentExpectation)>,
    ) -> Result<Observation> {
        self.check_directory(owner)?;
        let opening = self.original_opening.as_mut().ok_or_else(|| {
            storage("Original successful opening unavailable; no cold reconstruction")
        })?;
        if !std::sync::Weak::ptr_eq(&opening.lease, &Arc::downgrade(&owner.lock)) {
            return Err(storage("Original opening physical authority changed"));
        }
        observe(
            Writer {
                connection: &mut self.connection,
                directory: &self.directory,
                database: self.database_pin.as_ref(),
                authority: Some(owner),
            },
            &owner.lock,
            &mut opening.progress,
            true,
            scope,
        )
    }
}
