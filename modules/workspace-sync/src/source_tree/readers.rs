//! At most four joined readers. Every result is retained, including after an
//! error or spawn failure. Hash and metadata phases use this pool sequentially.
use super::*;
use std::{io, thread};

pub(super) fn inspect<T: Send>(
    inputs: &[(usize, PathBuf)],
    read: &(impl Fn(usize, &Path) -> Result<T> + Sync),
    mut before_spawn: impl FnMut(usize) -> io::Result<()>,
) -> Result<Vec<(usize, T)>> {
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
                    .map(|(index, path)| read(*index, path).map(|hash| (*index, hash)))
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
