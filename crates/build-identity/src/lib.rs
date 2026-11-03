//! Executable provenance is deliberately outside shared DTO/runtime dependencies.
//! A process installs its compiled identity before serving any requests. No
//! environment/config/RPC payload can select another identity at runtime.
pub fn build_identity() -> winbridge_protocol::BuildIdentity {
    let optional = |v: &str| (!v.is_empty()).then(|| v.to_owned());
    let identity = winbridge_protocol::BuildIdentity {
        version: env!("CARGO_PKG_VERSION").into(),
        source_commit: optional(env!("WINBRIDGE_SOURCE_COMMIT")),
        source_dirty: env!("WINBRIDGE_SOURCE_DIRTY") == "true",
        source_manifest_sha256: optional(env!("WINBRIDGE_SOURCE_MANIFEST_SHA256")),
        build_id: env!("WINBRIDGE_BUILD_ID").into(),
    };
    winbridge_protocol::install_build_identity(identity.clone())
        .expect("Process build identity cannot change after initialization");
    identity
}
pub fn artifact_descriptor(
    role: winbridge_protocol::ArtifactRole,
) -> winbridge_protocol::ArtifactDescriptor {
    build_identity();
    winbridge_protocol::artifact_descriptor(role)
}

#[cfg(test)]
mod tests {
    #[test]
    fn compiled_identity_cannot_be_replaced_by_another_process_claim() {
        let identity = super::build_identity();
        let descriptor = super::artifact_descriptor(winbridge_protocol::ArtifactRole::Updater);
        assert_eq!(descriptor.build, identity);
        let mut foreign = identity.clone();
        foreign.build_id.push_str("-foreign");
        assert!(winbridge_protocol::install_build_identity(foreign).is_err());
        assert_eq!(super::build_identity(), identity);
    }
}
