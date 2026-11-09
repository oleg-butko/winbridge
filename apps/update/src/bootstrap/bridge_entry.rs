//! Fixed internal entry only. Loading saved data grants no authority; native
//! creator/worker attestation must precede every SQL admission attempt.
use super::*;
use std::path::Path;

fn arguments(session: &str, launch: &str, token: &str) -> Result<()> {
    need(
        uuid(session) && uuid(launch) && session != launch && hash(token, 64),
        "Invalid internal bridge identities/token; no configuration or SQL opened",
    )
}

pub fn run_internal(config: &Path, session: &str, launch: &str, token: &str) -> Result<()> {
    arguments(session, launch, token)?;
    #[cfg(not(windows))]
    {
        let _ = config;
        Err("Internal bridge owner requires Windows; no configuration or SQL opened".into())
    }
    #[cfg(windows)]
    {
        let (config, session, launch, secret) = (
            config.to_owned(),
            session.to_owned(),
            launch.to_owned(),
            token.to_owned(),
        );
        std::thread::Builder::new()
            .name("winbridge-bridge-owner".into())
            .stack_size(8 * 1024 * 1024)
            .spawn(move || {
                tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|e| e.to_string())?
                    .block_on(native::run(&config, &session, &launch, &secret))
            })
            .map_err(|_| "Cannot create original bridge owner thread".to_owned())?
            .join()
            .map_err(|_| {
                "Original bridge owner thread failed; preserve journal/barrier".to_owned()
            })?
            .map_err(|message| message.replace(token, "[redacted]"))
    }
}

#[cfg(any(windows, test))]
pub(in crate::bootstrap) mod input;
#[cfg(windows)]
mod native;
#[cfg(windows)]
use input::Entry;
#[cfg(any(windows, test))]
pub(super) use input::Input;
