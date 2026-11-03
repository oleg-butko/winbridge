//! At most four joined readers, each streaming the complete file. No cached
//! digests, metadata shortcut, detached work or policy change on spawn failure.
use super::*;
use sha2::{Digest, Sha256};

fn digest(path: &Path) -> Result<String> {
    winbridge_platform::require_safe_path(path).map_err(error)?;
    let mut input = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !input.metadata().map_err(error)?.is_file() {
        return Err("Expected a regular file".into());
    }
    let mut hash = Sha256::new();
    let mut bytes = 0u64;
    let mut buffer = [0u8; 65536];
    loop {
        let n = input.read(&mut buffer).map_err(error)?;
        if n == 0 {
            break;
        }
        bytes += n as u64;
        if bytes > MAX_SOURCE_FILE_BYTES {
            return Err(format!("{} exceeds byte limit", path.display()));
        }
        hash.update(&buffer[..n]);
    }
    Ok(format!("{:x}", hash.finalize()))
}

pub(super) fn files(inputs: &[(usize, PathBuf)]) -> Result<Vec<(usize, String)>> {
    super::readers::inspect(inputs, &|_, path| digest(path), |_| Ok(()))
}

#[cfg(test)]
mod tests;
