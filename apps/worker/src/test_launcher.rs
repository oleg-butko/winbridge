//! Explicit test installations, separate from the working runtime and each other.
use winbridge_core::config::WorkerConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestSlot {
    Agent203,
    Agent204,
    Agent205,
}

impl TestSlot {
    pub const ALL: [Self; 3] = [Self::Agent203, Self::Agent204, Self::Agent205];

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|slot| slot.name() == value)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Agent203 => "203",
            Self::Agent204 => "204",
            Self::Agent205 => "205",
        }
    }

    pub fn runtime_name(self) -> &'static str {
        match self {
            Self::Agent203 => "runtime-test",
            Self::Agent204 => "runtime-test-204",
            Self::Agent205 => "runtime-test-205",
        }
    }

    pub fn controller_url(self) -> String {
        format!("ws://192.168.44.{}:1144", self.name())
    }

    pub fn namespace(self) -> String {
        format!("test-launcher-{}", self.name())
    }

    pub fn matches(self, config: &WorkerConfig) -> bool {
        config.instance_id == format!("installed-update-test-{}", self.name())
            && config.node_id == format!("win{}-updater-test", self.name())
            && config.worker.controller_url.as_deref() == Some(self.controller_url().as_str())
            && config.worker.controller_topology.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_require_the_complete_matching_test_binding() {
        let mut config: WorkerConfig =
            serde_json::from_str(include_str!("../../../examples/worker.config.json"))
                .expect("example config");
        for slot in TestSlot::ALL {
            config.instance_id = format!("installed-update-test-{}", slot.name());
            config.node_id = format!("win{}-updater-test", slot.name());
            config.worker.controller_url = Some(slot.controller_url());
            config.worker.controller_topology = None;
            for other in TestSlot::ALL {
                assert_eq!(other.matches(&config), other == slot);
            }
            config.worker.controller_url = Some(slot.controller_url().replace(":1144", ":1143"));
            assert!(!slot.matches(&config));
            config.worker.controller_url = Some(slot.controller_url());
            config.instance_id = "local-development".into();
            assert!(!slot.matches(&config));
        }
        for invalid in ["", "206", "../204", "runtime", "0204"] {
            assert!(TestSlot::parse(invalid).is_none());
        }
    }
}
