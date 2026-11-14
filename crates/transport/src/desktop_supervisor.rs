//! A separate mailbox of the SAME original supervisor OS process.
use std::{io, path::Path};
pub fn endpoint(directory: &Path, launch_id: &str) -> io::Result<String> {
    let normal = crate::supervisor::endpoint(directory, launch_id)?;
    #[cfg(windows)]
    {
        Ok(format!("{normal}-desktop"))
    }
    #[cfg(unix)]
    {
        use sha2::{Digest, Sha256};
        let _ = normal;
        let hash = format!("{:x}", Sha256::digest(launch_id.as_bytes()));
        Ok(directory
            .join(format!("g-{}.sock", &hash[..24]))
            .to_string_lossy()
            .into_owned())
    }
}
