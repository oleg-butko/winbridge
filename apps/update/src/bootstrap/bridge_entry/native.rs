//! One dedicated owner thread keeps the actual original objects on its stack.
//! No reconstruction/retry from diagnostics, no transaction across foreign IPC.
use super::*;
use crate::bootstrap::bridge::{attest_current_bridge_creation, FreshBridgeAdmission};
use std::time::{Duration, Instant};

struct Reporter<'a> {
    token: &'a str,
    previous: Option<String>,
    emitted: Option<Instant>,
}
impl Reporter<'_> {
    fn state(
        &mut self,
        phase: &str,
        owner: &FreshBridgeAdmission,
        message: Option<&str>,
        attempted: bool,
    ) {
        let message: Option<String> = message.map(|s| s.chars().take(1000).collect());
        let value = serde_json::json!({"schemaVersion":1,"kind":"winbridge_bridge_owner",
            "phase":phase,"message":message,"state":owner.diagnostics(),
            "ownerThreadName":std::thread::current().name(),
            "baselineDispatchAttempted":attempted,"originalResourcesRetained":true,
            "runtimeApplied":false,"publicInstallEnabled":false});
        self.emit(value);
    }
    fn emit(&mut self, value: serde_json::Value) {
        let line = value.to_string().replace(self.token, "[redacted]");
        if self.previous.as_ref() != Some(&line)
            || self
                .emitted
                .is_none_or(|at| at.elapsed() >= Duration::from_secs(15))
        {
            eprintln!("{line}");
            self.previous = Some(line);
            self.emitted = Some(Instant::now());
        }
    }
}

pub(super) async fn run(config: &Path, session: &str, launch: &str, token: &str) -> Result<()> {
    match Entry::load(config, session, launch, token)? {
        Entry::Initial(input) => run_initial(*input, token).await,
        Entry::Reentry(input) => reentry::run(*input, token).await,
    }
}
async fn run_initial(input: Input, token: &str) -> Result<()> {
    let original = attest_current_bridge_creation(
        &input.config.runtime_directory,
        input.envelope(),
        input.input_sha256(),
        token,
    )
    .await?;
    input.require_unchanged()?;
    let authorization = original.begin_worker_authorization()?;
    let mut owner = authorization.begin_bridge_admission();
    let mut reporter = Reporter {
        token,
        previous: None,
        emitted: None,
    };
    reporter.state("binding", &owner, None, false);
    let startup = match owner.bind_ready_endpoint() {
        Ok(()) => owner.admit().await,
        Err(message) => Err(message),
    };
    if let Err(message) = startup {
        // SQL may have committed. Do not return/drop the original actor or
        // automatically refresh/reopen/reissue migration or admission.
        loop {
            reporter.state(
                if owner.abort_pending() {
                    "abort_pending"
                } else {
                    "admission_unconfirmed"
                },
                &owner,
                Some(&message),
                false,
            );
            if owner.admission_observation_pending() {
                match owner.observe_original_admission() {
                    Ok(true) => {
                        reporter.state("original_admission_observed", &owner, None, false);
                        break;
                    }
                    Ok(false) => {}
                    Err(error) => reporter.state(
                        "admission_observation_unconfirmed",
                        &owner,
                        Some(&error),
                        false,
                    ),
                }
            }
            let intent = owner.drive_original_abort_intent();
            if let Err(error) = intent {
                reporter.state("abort_intent_unconfirmed", &owner, Some(&error), false);
            }
            match input.require_unchanged() {
                Ok(()) => match owner.progress_original_closing().await {
                    Ok(true) => {
                        reporter.state("sql_and_authority_retired", &owner, None, false);
                        drop(owner); // Original creator/file pins after every SQL/lease reference.
                        drop(input); // Independent entry read pins are retired as well.
                        return Ok(());
                    }
                    Ok(false) => {}
                    Err(error) => {
                        reporter.state("closing_unconfirmed", &owner, Some(&error), false)
                    }
                },
                Err(error) => reporter.state("closing_input_changed", &owner, Some(&error), false),
            }
            let abort = owner.serve_abort_once().await;
            if owner.abort_pending() {
                reporter.state(
                    "abort_pending",
                    &owner,
                    abort.as_ref().err().map(String::as_str),
                    false,
                );
            }
            if abort.is_err() {
                tokio::time::sleep(Duration::from_millis(250)).await;
            }
        }
    }
    let mut capture_attempted = false;
    reporter.state(
        if owner.abort_pending() {
            "abort_pending"
        } else {
            "serving"
        },
        &owner,
        None,
        capture_attempted,
    );
    loop {
        // This immutable input is held even after creator attestation hands
        // its own independent original read pins to the retained admission.
        let intent = owner.drive_original_abort_intent();
        if let Err(error) = intent {
            reporter.state(
                "abort_intent_unconfirmed",
                &owner,
                Some(&error),
                capture_attempted,
            );
        }
        match input.require_unchanged() {
            Ok(()) => match owner.progress_original_closing().await {
                Ok(true) => {
                    reporter.state("sql_and_authority_retired", &owner, None, capture_attempted);
                    drop(owner);
                    drop(input);
                    return Ok(());
                }
                Ok(false) => {}
                Err(error) => reporter.state(
                    "closing_unconfirmed",
                    &owner,
                    Some(&error),
                    capture_attempted,
                ),
            },
            Err(error) => reporter.state(
                "closing_input_changed",
                &owner,
                Some(&error),
                capture_attempted,
            ),
        }
        let result = match input.require_unchanged() {
            Ok(()) => owner.serve_next().await,
            Err(message) => Err(message),
        };
        reporter.state(
            if owner.abort_pending() {
                "abort_pending"
            } else {
                "serving"
            },
            &owner,
            result.as_ref().err().map(String::as_str),
            capture_attempted,
        );
        if !capture_attempted && owner.baseline_capture_pending() {
            // BEFORE the synchronous physical driver, including preflight
            // failure. Lost approval ACK still owns the same accepted work.
            capture_attempted = true;
            reporter.state("capturing_baseline", &owner, None, capture_attempted);
            let capture = owner.capture_authorized_baseline();
            reporter.state(
                if capture.is_ok() {
                    "baseline_captured"
                } else {
                    "baseline_unconfirmed"
                },
                &owner,
                capture.as_ref().err().map(String::as_str),
                capture_attempted,
            );
        }
        if result.is_err() {
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }
}

mod reentry;
