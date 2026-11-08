//! SQL-only retirement of one original opening, never a native closing grant.
//! The native actor must first obtain its worker confirmation and keeper ACK.
use super::*;
use winbridge_protocol::update::KeeperBridgeOpeningReceiptV2;

enum Original {
    Failed(Box<MigratingOwnerFailure>),
    Owned(Box<Owned>),
}
struct Owned {
    journal: Option<UpdateJournal>,
    owner: UpdateAuthority,
}
/// No Deserialize/Clone/reopen. A failed close returns this SAME writer/lease.
/// Success does not retire creator pins, prove normal child exit, or grant a
/// next owner. Those remain the original native coordinator's responsibility.
#[must_use = "Retain the same original SQL writer and owner after any close uncertainty"]
pub struct OriginalOpeningRetirement {
    original: Original,
    spec: BridgeAdmissionSpec,
    parent: BridgeParentExpectation,
    expected: KeeperBridgeOpeningReceiptV2,
    first_error: Option<String>,
    last_error: Option<JournalError>,
}
impl OriginalOpeningRetirement {
    pub fn last_error(&self) -> Option<&JournalError> {
        self.last_error.as_ref()
    }
    pub fn diagnostics(&self) -> serde_json::Value {
        let (writer, lease) = match &self.original {
            Original::Failed(f) => (f.journal.is_some(), f.lease_retained()),
            Original::Owned(o) => (o.journal.is_some(), true),
        };
        serde_json::json!({"originalOpening":self.expected,"writerRetained":writer,"leaseRetained":lease,
            "firstError":self.first_error,"lastError":self.last_error,"nativeRetirementAuthorized":false})
    }
    fn require_current(&mut self) -> Result<()> {
        let actual = match &mut self.original {
            Original::Failed(f) => f.observe_original_opening_receipt(&self.spec, &self.parent)?,
            Original::Owned(owned) => {
                let Owned { journal, owner } = &mut **owned;
                if Arc::strong_count(&owner.lock) != 1
                    || Arc::strong_count(&owner.bridge_abort) != 1
                    || Arc::strong_count(&owner.bridge_action) != 1
                    || owner.bridge_abort_permit.is_some()
                    || owner.bridge_action_permit.is_some()
                    || owner.bridge_abort.lock().map_err(storage)?.is_some()
                    || owner.bridge_action.lock().map_err(storage)?.is_some()
                {
                    return Err(storage("Original no-admission owner has outside attempts/actions/authorities; retain writer and lease"));
                }
                journal
                    .as_mut()
                    .ok_or_else(|| storage("Original opening writer missing"))?
                    .observe_original_opening_receipt(owner, &self.spec, &self.parent)?
            }
        };
        if actual != self.expected {
            return Err(storage(
                "Original opening changed after its acknowledged closing report",
            ));
        }
        Ok(())
    }
    pub fn try_retire(mut self: Box<Self>) -> std::result::Result<(), Box<Self>> {
        if let Err(e) = self.require_current() {
            self.retain_error(e);
            return Err(self);
        }
        let slot = match &mut self.original {
            Original::Failed(f) => &mut f.journal,
            Original::Owned(o) => &mut o.journal,
        };
        let journal = slot.take().expect("Checked SAME original writer");
        if let Err(f) = crate::journal::close::close_sqlite(journal) {
            let (journal, error) = f.into_parts();
            *slot = Some(journal);
            self.retain_error(error);
            return Err(self);
        }
        // No fallible work remains. SQLite and its DB pin closed first; all
        // owner/gate references are now exclusive, or the failed opener still
        // owns its original plain File. Release that SAME OS lease last.
        drop(self);
        Ok(())
    }
    fn retain_error(&mut self, error: JournalError) {
        if self.first_error.is_none() {
            self.first_error = Some(error.to_string().chars().take(1000).collect());
        }
        self.last_error = Some(JournalError {
            code: error.code,
            message: error.message.chars().take(1000).collect(),
        });
    }
}
impl UpdateJournal {
    /// Prepare only after the original native actor's direct closing ACK.
    /// Preparation releases nothing. try_retire checks original opening memory,
    /// full history, absence of this admission, physical identity and exclusivity.
    /// Caller must resolve/drop its SAME admission attempt before retirement.
    pub fn prepare_original_opening_retirement(
        self,
        owner: UpdateAuthority,
        spec: BridgeAdmissionSpec,
        parent: BridgeParentExpectation,
        expected: KeeperBridgeOpeningReceiptV2,
    ) -> Box<OriginalOpeningRetirement> {
        Box::new(OriginalOpeningRetirement {
            original: Original::Owned(Box::new(Owned {
                journal: Some(self),
                owner,
            })),
            spec,
            parent,
            expected,
            first_error: None,
            last_error: None,
        })
    }
}
impl MigratingOwnerFailure {
    /// Failed migration/claim retains its SAME writer, pin, before history and
    /// original OS lease. No current row can substitute for those live objects.
    pub fn prepare_original_opening_retirement(
        self: Box<Self>,
        spec: BridgeAdmissionSpec,
        parent: BridgeParentExpectation,
        expected: KeeperBridgeOpeningReceiptV2,
    ) -> Box<OriginalOpeningRetirement> {
        Box::new(OriginalOpeningRetirement {
            original: Original::Failed(self),
            spec,
            parent,
            expected,
            first_error: None,
            last_error: None,
        })
    }
}
