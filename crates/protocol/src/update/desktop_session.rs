//! A live desktop's compiled session. Discovery is never a save/exit grant.
use super::SupervisorProcess;
use crate::ArtifactDescriptor;
use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopSessionHello {
    pub contract_version: u16,
    pub challenge: String,
}
impl DesktopSessionHello {
    pub fn valid(&self) -> bool {
        self.contract_version == 1 && canonical_id(&self.challenge)
    }
}

pub(super) fn canonical_id(value: &str) -> bool {
    value.len() == 36
        && value.bytes().enumerate().all(|(i, byte)| {
            if [8, 13, 18, 23].contains(&i) {
                byte == b'-'
            } else {
                byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)
            }
        })
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopSessionBinding {
    pub session_id: String,
    pub process: SupervisorProcess,
    pub descriptor: ArtifactDescriptor,
    pub runtime_directory: String,
    pub runtime_identity: String,
}
impl DesktopSessionBinding {
    pub fn valid_id(&self) -> bool {
        canonical_id(&self.session_id)
    }
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopSessionReply {
    pub contract_version: u16,
    pub challenge: String,
    pub session: DesktopSessionBinding,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desktop_hello_refuses_commands_duplicate_fields_and_noncanonical_challenges() {
        let id = "ab234567-89ab-4cde-8f01-23456789abcd";
        assert!(DesktopSessionHello {
            contract_version: 1,
            challenge: id.into()
        }
        .valid());
        for value in [
            String::new(),
            id.to_uppercase(),
            id.replace('-', ""),
            "../runtime".into(),
        ] {
            assert!(!DesktopSessionHello {
                contract_version: 1,
                challenge: value
            }
            .valid());
        }
        assert!(!DesktopSessionHello {
            contract_version: 2,
            challenge: id.into()
        }
        .valid());
        for json in [
            r#"{"contractVersion":1,"challenge":"ab234567-89ab-4cde-8f01-23456789abcd","command":"prepare_exit"}"#,
            r#"{"contractVersion":1,"contractVersion":1,"challenge":"ab234567-89ab-4cde-8f01-23456789abcd"}"#,
            r#"{"contractVersion":true,"challenge":"ab234567-89ab-4cde-8f01-23456789abcd"}"#,
        ] {
            assert!(serde_json::from_str::<DesktopSessionHello>(json).is_err());
        }
    }
}
