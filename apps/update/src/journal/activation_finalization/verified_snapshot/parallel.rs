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

mod tests;
