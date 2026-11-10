//! Scenario lineage policy only; native owners still validate every receipt.
use serde::{Deserialize, Serialize};
use winbridge_protocol::update::{
    KeeperBridgeClosingSubject, KeeperBridgeOpeningPhaseV2, KeeperBridgeOpeningReceiptV2,
};
/// Fixture-only scenario selection. Metadata never grants a native action.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FirstMode {
    #[default]
    NoSqlAttempt,
    AdmittedBeforeSource,
}
impl FirstMode {
    /// Keep the old receiver's exact request shape until a new scenario is
    /// explicitly selected. Existing or non-object fields are never rewritten.
    #[cfg(test)]
    pub fn add_to_trigger(self, value: &mut serde_json::Value) -> Result<(), String> {
        let object = value.as_object_mut().ok_or("Trigger object required")?;
        if object.contains_key("firstMode") {
            return Err("First mode already supplied".into());
        }
        if self == Self::AdmittedBeforeSource {
            object.insert(
                "firstMode".into(),
                serde_json::to_value(self).map_err(|e| e.to_string())?,
            );
        }
        Ok(())
    }
    pub fn matches_first_subject(
        self,
        subject: &KeeperBridgeClosingSubject,
        original: &str,
    ) -> bool {
        match (self, subject) {
            (Self::NoSqlAttempt, KeeperBridgeClosingSubject::NoSqlAttempt { .. }) => true,
            (
                Self::AdmittedBeforeSource,
                KeeperBridgeClosingSubject::BeforeSourceAborted {
                    owner_id,
                    owner_epoch: 7,
                    updater_journal_schema: 26,
                    ..
                },
            ) => !owner_id.is_empty() && owner_id != original,
            _ => false,
        }
    }
    pub fn matches_opening(self, opening: &KeeperBridgeOpeningReceiptV2) -> bool {
        let (before_epoch, before_schema, current_epoch) = match self {
            Self::NoSqlAttempt => (5, 25, 7),
            Self::AdmittedBeforeSource => (7, 26, 8),
        };
        opening.phase == KeeperBridgeOpeningPhaseV2::Claimed
            && opening.before.owner_epoch == before_epoch
            && opening.before.journal_schema == before_schema
            && opening.current.owner_epoch == current_epoch
            && opening.current.journal_schema == 26
            && opening.current.owner_id != opening.before.owner_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenario_selection_preserves_legacy_trigger_and_rejects_overwrite() {
        let legacy = serde_json::json!({"kind":"original", "nested":{"kept":true}});
        let mut trigger = legacy.clone();
        FirstMode::NoSqlAttempt
            .add_to_trigger(&mut trigger)
            .unwrap();
        assert_eq!(trigger, legacy);
        FirstMode::AdmittedBeforeSource
            .add_to_trigger(&mut trigger)
            .unwrap();
        assert_eq!(trigger["firstMode"], "admitted_before_source");
        let selected = trigger.clone();
        for mode in [FirstMode::NoSqlAttempt, FirstMode::AdmittedBeforeSource] {
            assert!(mode.add_to_trigger(&mut trigger).is_err());
            assert_eq!(trigger, selected);
            assert!(mode.add_to_trigger(&mut serde_json::Value::Null).is_err());
        }
    }
}
