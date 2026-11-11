//! V2 keeps the same creator/nonce/SQL actor on the dedicated owner thread.
//! Unsupported post-admission paths retain their original resources; no V1
//! constructor, automatic admission replay or success exit is substituted.
use super::*;
use crate::bootstrap::bridge::{
    begin_reentry_attestation, OriginalReentryAdmission, OriginalReentryAttestation,
};

impl Reporter<'_> {
    fn reentry_attestation(&mut self, attempt: &OriginalReentryAttestation, reason: &str) {
        self.emit(serde_json::json!({"schemaVersion":2,"kind":"winbridge_bridge_reentry_owner",
            "phase":"attestation_unconfirmed","message":reason.chars().take(1000).collect::<String>(),
            "state":attempt.diagnostics(),"ownerThreadName":std::thread::current().name(),
            "originalResourcesRetained":true,"runtimeApplied":false,"publicInstallEnabled":false}));
    }

    fn reentry_state(
        &mut self,
        phase: &str,
        owner: &OriginalReentryAdmission,
        message: Option<&str>,
    ) {
        self.emit(
            serde_json::json!({"schemaVersion":2,"kind":"winbridge_bridge_reentry_owner",
            "phase":phase,"message":message.map(|s|s.chars().take(1000).collect::<String>()),
            "state":owner.diagnostics(),"ownerThreadName":std::thread::current().name(),
            "effectsDispatched":false,"handoffConnected":false,"postAdmissionAbortConnected":false,"originalResourcesRetained":true,
            "runtimeApplied":false,"publicInstallEnabled":false}),
        );
    }
}
pub(super) async fn run(input: Input<UpdaterBridgeReentryBootstrap>, token: &str) -> Result<()> {
    let mut reporter = Reporter {
        token,
        previous: None,
        emitted: None,
    };
    let mut attestation = begin_reentry_attestation(
        &input.config.runtime_directory,
        input.envelope(),
        input.input_sha256(),
        token,
    )?;
    let mut failures = 0;
    let original = loop {
        if let Err(reason) = input.require_unchanged() {
            reporter.reentry_attestation(&attestation, &reason);
            backoff(&mut failures).await;
            continue;
        }
        match attestation.observe().await {
            Ok(original) => break original,
            Err(failure) => {
                let reason = failure.reason.clone();
                attestation = failure.into_original();
                reporter.reentry_attestation(&attestation, &reason);
                backoff(&mut failures).await;
            }
        }
    };
    // Preparation can already own an abort receiver. Keep the SAME opaque
    // attempt on failure instead of dropping it or rebinding a replacement.
    let (authorization, preparation) = match original.begin_worker_authorization() {
        Ok(original) => (original, None),
        Err(failure) => {
            let reason = failure.reason.clone();
            (failure.into_original(), Some(reason))
        }
    };
    let mut owner = authorization.begin_reentry_admission();
    // A late entry-pin failure must not drop the already attested original
    // creator. Keep it on the same actor; no endpoint rebind or SQL is allowed.
    let preparation = preparation.or_else(|| input.require_unchanged().err());
    reporter.reentry_state("binding", &owner, preparation.as_deref());
    let startup = if let Some(reason) = preparation {
        Err(reason)
    } else {
        match owner.bind_startup_endpoints() {
            Ok(()) => owner.admit().await,
            Err(error) => Err(error),
        }
    };
    let mut message = startup.err();
    failures = 0;
    loop {
        let phase = if owner.abort_pending() {
            if owner.original_admission_known() {
                "committed_abort_not_connected"
            } else {
                "abort_pending"
            }
        } else if owner.original_admission_known() {
            "serving_ready"
        } else {
            "admission_unconfirmed"
        };
        reporter.reentry_state(phase, &owner, message.as_deref());
        if let Err(error) = input.require_unchanged() {
            reporter.reentry_state("entry_input_changed", &owner, Some(&error));
            backoff(&mut failures).await;
            continue;
        }
        if owner.original_admission_observation_pending() {
            match owner.observe_original_sql() {
                Ok(true) => reporter.reentry_state("original_admission_observed", &owner, None),
                Ok(false) => {}
                Err(error) => reporter.reentry_state(
                    "admission_observation_unconfirmed",
                    &owner,
                    Some(&error),
                ),
            }
        }
        match owner.progress_original_pre_sql_closing().await {
            Ok(true) => match input.require_unchanged() {
                Ok(()) => {
                    reporter.reentry_state("pre_sql_authority_retired", &owner, None);
                    drop(owner);
                    drop(input);
                    return Ok(());
                }
                Err(error) => reporter.reentry_state(
                    "pre_sql_closing_entry_input_changed",
                    &owner,
                    Some(&error),
                ),
            },
            Ok(false) => {}
            Err(error) => {
                reporter.reentry_state("pre_sql_closing_unconfirmed", &owner, Some(&error))
            }
        }
        match owner.progress_original_opening_closing().await {
            Ok(true) => {
                // Retire independent entry pins only after the original actor's
                // known keeper ACK, actual SQL close and final input check.
                match input.require_unchanged() {
                    Ok(()) => {
                        reporter.reentry_state("sql_and_authority_retired", &owner, None);
                        drop(owner);
                        drop(input);
                        return Ok(());
                    }
                    Err(error) => {
                        reporter.reentry_state("closing_entry_input_changed", &owner, Some(&error))
                    }
                }
            }
            Ok(false) => {}
            Err(error) => {
                reporter.reentry_state("opening_closing_unconfirmed", &owner, Some(&error))
            }
        }
        // Never spin on an expired startup budget. Cleanup/abort observations
        // survive it, while Ready cannot renew the original startup permission.
        let result = if owner.ready_serve_available() {
            owner.serve_ready_once().await
        } else if owner.pre_sql_cleanup_receiver_available() {
            owner.accept_pre_sql_cleanup().await
        } else if owner.opening_cleanup_receiver_bound() {
            owner.accept_opening_cleanup().await
        } else {
            owner.accept_abort().await
        };
        message = result.err();
        if message.is_some() {
            backoff(&mut failures).await;
        } else {
            failures = 0;
        }
    }
}
async fn backoff(failures: &mut u32) {
    *failures = failures.saturating_add(1);
    let seconds = 1u64
        .checked_shl((*failures - 1).min(4))
        .unwrap_or(15)
        .min(15);
    tokio::time::sleep(Duration::from_secs(seconds)).await;
}
