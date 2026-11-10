//! Explicit validation image for the joined original-session fixture.
//! Only discovery responses are stubbed. The bridge owner is the actual runtime;
//! normal winbridge-update discovery remains disabled until the full workflow is ready.
use std::{path::Path, process::ExitCode};
use winbridge_protocol::{update::UpdaterBuildFlavor, ArtifactRole};

fn json(value: &impl serde::Serialize) -> Result<(), String> {
    println!(
        "{}",
        serde_json::to_string(value).map_err(|e| e.to_string())?
    );
    Ok(())
}
fn run(args: &[String]) -> Result<(), String> {
    let current = winbridge_update::bootstrap_support::current()?;
    if current.build_flavor != UpdaterBuildFlavor::Validation
        || current.updater_journal_schema != 26
    {
        return Err("Bridge fixture requires validation flavor and SDK26; no work executed".into());
    }
    match args {
        [op] if op == "--fixture-scope" => json(&serde_json::json!({
            "schemaVersion":1,"fixtureContract":1,"kind":"winbridge_bridge_opening_fixture",
            "discoveryStubbed":true,"actualBridgeOwner":true,
            "updaterJournalSchema":current.updater_journal_schema,
            "fullWorkflowProved":false,"publicInstallEnabled":false
        })),
        [op] if op == "--artifact-info" => json(&winbridge_build_identity::artifact_descriptor(
            ArtifactRole::Updater,
        )),
        [op] if op == "--bootstrap-support" => {
            let mut support = current;
            support.future_schema_bridge_contract = Some(1);
            json(&support)
        }
        [op] if op == "--bridge-reentry-support" => {
            let mut support = winbridge_update::bootstrap_support::current_reentry()?;
            support.reentry_contract = Some(2);
            json(&support)
        }
        [op] if op == "--pre-sql-cleanup-support" => {
            let mut support = winbridge_update::bootstrap_support::current_pre_sql_cleanup()?;
            support.pre_sql_cleanup_contract = Some(2);
            json(&support)
        }
        [config_flag, config, op, session, launch, token]
            if config_flag == "--config"
                && op == winbridge_update::bootstrap::BRIDGE_INTERNAL_OPERATION =>
        {
            winbridge_update::bootstrap::run_bridge_internal(
                Path::new(config),
                session,
                launch,
                token,
            )
        }
        _ => Err("Unsupported bridge fixture arguments; no work executed".into()),
    }
}
fn main() -> ExitCode {
    winbridge_build_identity::build_identity();
    match run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
