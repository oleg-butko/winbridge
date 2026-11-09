//! Argument data shared by the keeper producer and actual updater CLI tests.
//! Constructing these strings grants no process, creator or SQL authority.

pub const BRIDGE_INTERNAL_OPERATION: &str = "bridge-internal";

/// V1 and V2 use the same entry operation. The pinned complete bootstrap bytes
/// select distinct native creator constructors; never guess a new CLI operation.
pub fn bridge_internal_arguments(
    config: &str,
    session: &str,
    launch: &str,
    token: &str,
) -> Vec<String> {
    vec![
        "--config".into(),
        config.into(),
        BRIDGE_INTERNAL_OPERATION.into(),
        session.into(),
        launch.into(),
        token.into(),
    ]
}
