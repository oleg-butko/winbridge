//! Receipts from THIS in-memory operation, not authority from a saved DB row.
use super::*;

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
        serde_json::json!({"initial":self.initial.as_ref().map(Snapshot::data),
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
        let journal = self.journal.as_mut().ok_or_else(|| {
            storage("Original opening writer unavailable; retain original attempt")
        })?;
        let lock = self
            .lock
            .as_ref()
            .ok_or_else(|| storage("Original opening lease unavailable"))?;
        require_lock(&journal.directory, lock)?;
        require_database(
            &journal.directory,
            journal.database_pin.as_ref().or(self.database.as_ref()),
        )?;
        if !journal.connection.is_autocommit() {
            return Err(storage(
                "Original opening transaction still open; no commit or rollback issued",
            ));
        }
        let tx = journal.connection.transaction().map_err(storage)?;
        let info = info(&tx)?;
        if info.active_update_id.is_some() || supervisor::active(&tx)? {
            return Err(storage("Opening observation has an active root/supervisor; use its original admission path"));
        }
        let actual = Snapshot::with_info(&tx, &info)?;
        let outcome = self.progress.require_observation(&actual)?;
        tx.commit().map_err(storage)?;
        require_lock(&journal.directory, lock)?;
        require_database(
            &journal.directory,
            journal.database_pin.as_ref().or(self.database.as_ref()),
        )?;
        let data = serde_json::json!({"outcome":outcome,"snapshot":actual.data(),"leaseRetained":true,
            "writerRetained":true,"retirementAuthorized":false,"nativeAuthorityRestored":false});
        self.progress.remember(actual);
        Ok(data)
    }
}
