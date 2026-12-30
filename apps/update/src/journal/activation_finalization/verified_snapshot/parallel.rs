//! Multiple readers may contribute only to a single pinned SQLite snapshot.
//! Any incomplete attempt is discarded before scanning on the original handle.
use super::*;
use std::time::Duration;

const READERS: usize = 4;

// Pin one connection at a time. Exactly one auxiliary serialization buffer
// is live at once. Moving a connection does not end its read transaction.
fn pin(path: &Path, key: &str) -> Option<Connection> {
    let c = connection(path, true).ok()?;
    c.execute_batch("BEGIN").ok()?;
    if fingerprint(&c).as_deref() != Some(key) {
        return None;
    }
    Some(c)
}

fn partitioned<T: Send>(
    original: &Connection,
    ids: &[String],
    mut open: impl FnMut() -> Option<Connection>,
    read: impl Fn(&Connection, &[String]) -> Option<T> + Sync,
) -> Option<Vec<T>> {
    if ids.len() < READERS {
        return None;
    }
    let readers: Vec<_> = (1..READERS).map(|_| open()).collect::<Option<_>>()?;
    let chunk = |i: usize| &ids[i * ids.len() / READERS..(i + 1) * ids.len() / READERS];
    std::thread::scope(|scope| {
        let mut jobs = Vec::with_capacity(READERS - 1);
        for (i, c) in readers.into_iter().enumerate() {
            let part = chunk(i + 1);
            let read = &read;
            let job = std::thread::Builder::new()
                .stack_size(8 * 1024 * 1024)
                .spawn_scoped(scope, move || {
                    let result = read(&c, part)?;
                    c.execute_batch("COMMIT").ok()?;
                    Some(result)
                });
            match job {
                Ok(job) => jobs.push(job),
                Err(_) => break,
            }
        }
        let mut results = vec![if jobs.len() == READERS - 1 {
            read(original, chunk(0))
        } else {
            None
        }];
        // Do not short-circuit while another reader could still hold the WAL.
        for job in jobs {
            results.push(job.join().ok().flatten());
        }
        results.into_iter().collect()
    })
}

fn confirmed(c: &Connection, ids: &[String]) -> Option<Duration> {
    let mut prefix = Duration::ZERO;
    for id in ids {
        let row = super::super::timed_snapshot(c, id, &mut prefix).ok()??;
        if !matches!(
            row.record.state,
            ActivationFinalizationState::Confirmed { .. }
        ) {
            return None;
        }
    }
    Some(prefix)
}

// Limit extra connections and stacks across simultaneous cold reads. Never
// block another admission waiting for the optimisation to become available.
static ACTIVE: Mutex<()> = Mutex::new(());

pub(in crate::journal::activation_finalization) fn all_confirmed(
    original: &Connection,
    key: &str,
) -> Option<(u64, Duration, u8)> {
    if !original.is_readonly(rusqlite::MAIN_DB).ok()? || original.is_autocommit() {
        return None;
    }
    let _slot = ACTIVE.try_lock().ok()?;
    // Bound materialization, including damaged rows. The serial path streams
    // the original UNION on any unsupported size, id or cursor error.
    let mut ids = Vec::new();
    {
        let mut q = original.prepare(super::super::RETAINED_IDS).ok()?;
        let mut rows = q.query([]).ok()?;
        while let Some(row) = rows.next().ok()? {
            let id = row.get_ref(0).ok()?.as_str().ok()?;
            if id.len() != 36 || ids.len() >= 1024 {
                return None;
            }
            ids.push(id.to_owned());
        }
    }
    if ids.len() < READERS * 2 || std::thread::available_parallelism().ok()?.get() < READERS {
        return None;
    }
    let path = Path::new(original.path()?);
    if !path.is_absolute() || path.file_name()? != "updates.sqlite" {
        return None;
    }
    check_files(path.parent()?).ok()?;
    let times = partitioned(original, &ids, || pin(path, key), confirmed)?;
    Some((ids.len() as u64, times.into_iter().sum(), READERS as u8))
}

#[cfg(test)]
mod tests;
