//! At most four joined readers, each streaming the complete file. No cached
//! digests, metadata shortcut, detached work or policy change on spawn failure.
use super::*;
use sha2::{Digest, Sha256};
use std::{io, thread};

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
    inspect(inputs, &digest, |_| Ok(()))
}

fn inspect(
    inputs: &[(usize, PathBuf)],
    read: &(impl Fn(&Path) -> Result<String> + Sync),
    mut before_spawn: impl FnMut(usize) -> io::Result<()>,
) -> Result<Vec<(usize, String)>> {
    if inputs.is_empty() {
        return Ok(Vec::new());
    }
    let chunk_size = inputs.len().div_ceil(4);
    thread::scope(|scope| {
        let mut jobs = Vec::with_capacity(4);
        let mut outcomes = Vec::with_capacity(4);
        for (index, chunk) in inputs.chunks(chunk_size).enumerate() {
            // Preserve every outcome, including after another file fails. The
            // caller cannot receive a partial successful source inventory.
            let inspect_chunk = move || {
                chunk
                    .iter()
                    .map(|(index, path)| read(path).map(|hash| (*index, hash)))
                    .collect::<Vec<_>>()
            };
            let launched = before_spawn(index).and_then(|()| {
                thread::Builder::new()
                    .name(format!("winbridge-source-check-{index}"))
                    .spawn_scoped(scope, inspect_chunk)
            });
            match launched {
                Ok(job) => {
                    outcomes.push(None);
                    jobs.push((index, job));
                }
                Err(_) => outcomes.push(Some(Ok(inspect_chunk()))),
            }
        }
        for (index, job) in jobs {
            outcomes[index] =
                Some(job.join().map_err(|_| {
                    "Source reader panicked; complete verification failed".to_string()
                }));
        }
        let mut complete = Vec::with_capacity(inputs.len());
        for outcome in outcomes {
            for file in outcome.ok_or("Source verification missing")?? {
                complete.push(file?);
            }
        }
        Ok(complete)
    })
}

#[cfg(test)]
mod tests;
