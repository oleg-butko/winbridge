//! Offline experiment on a pinned, closed, single-file backup only.
//! Each reader opens its own transaction. No owner, delivery or cache reuse.
use super::*;
use std::{cell::RefCell, collections::BTreeMap, time::Instant};

type Samples = BTreeMap<&'static str, Duration>;
thread_local! {
    static SAMPLES: RefCell<Option<Samples>> = const { RefCell::new(None) };
}

pub(super) struct Span(&'static str, Instant);
pub(super) fn span(name: &'static str) -> Option<Span> {
    SAMPLES.with_borrow(|s| s.is_some().then(|| Span(name, Instant::now())))
}
impl Drop for Span {
    fn drop(&mut self) {
        SAMPLES.with_borrow_mut(|s| {
            *s.as_mut().unwrap().entry(self.0).or_default() += self.1.elapsed();
        });
    }
}

fn check_copy(path: &Path, digest: &str) {
    let directory = path.parent().unwrap();
    assert_eq!(directory.file_name().unwrap(), "journal-read-copy");
    check_files(directory).unwrap();
    assert_eq!(fs::read_dir(directory).unwrap().count(), 1);
    assert_eq!(
        crate::sha256(&crate::read(path, 64 * 1024 * 1024).unwrap()),
        digest
    );
}

fn reader(
    path: &Path,
    digest: &str,
    ids: &[String],
) -> (
    Samples,
    Vec<activation_finalization::RetainedFinalizationSnapshot>,
) {
    let mut c = connection(path, true).unwrap();
    let tx = c.transaction().unwrap();
    assert_eq!(schema(&tx).unwrap(), UPDATE_SCHEMA_VERSION);
    // The backup must use rollback journaling, without separate WAL pages.
    assert_eq!(
        crate::sha256(&tx.serialize(rusqlite::MAIN_DB).unwrap()),
        digest
    );
    SAMPLES.set(Some(Samples::new()));
    let rows = ids
        .iter()
        .map(|id| {
            let row = activation_finalization::snapshot(&tx, id).unwrap().unwrap();
            assert!(matches!(
                row.record.state,
                crate::activation::finalization::ActivationFinalizationState::Confirmed { .. }
            ));
            row
        })
        .collect();
    tx.commit().unwrap();
    (SAMPLES.take().unwrap(), rows)
}

#[test]
#[ignore = "Requires a pinned, closed journal-read-copy of a completed installation"]
fn compare_retained_reads() {
    let directory = PathBuf::from(std::env::var_os("WINBRIDGE_HISTORY_COPY").unwrap());
    let path = directory.join("updates.sqlite");
    let digest = std::env::var("WINBRIDGE_HISTORY_SHA256").unwrap();
    check_copy(&path, &digest);
    let ids = {
        let mut c = connection(&path, true).unwrap();
        let tx = c.transaction().unwrap();
        assert_eq!(schema(&tx).unwrap(), UPDATE_SCHEMA_VERSION);
        assert_eq!(
            crate::sha256(&tx.serialize(rusqlite::MAIN_DB).unwrap()),
            digest
        );
        assert!(installation_info(&tx).unwrap().active_update_id.is_none());
        // Include the production orphan and missing-finalization checks.
        let (blocking, scan) = activation_finalization::timed_blocking(&tx).unwrap();
        assert!(blocking.is_none());
        let ids: Vec<String> = tx
            .prepare("SELECT id FROM activation_finalization_records ORDER BY id")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        let scan = scan.unwrap();
        assert_eq!(scan.rows, ids.len() as u64);
        assert!(ids.len() >= 4);
        println!("history baseline {}", serde_json::to_string(&scan).unwrap());
        ids
    };
    let mut reference = None;
    for threads in [1usize, 2, 4, 4, 2, 1] {
        let start = Instant::now();
        let parts = std::thread::scope(|scope| {
            let jobs: Vec<_> = (0..threads)
                .map(|index| {
                    let chunk =
                        &ids[index * ids.len() / threads..(index + 1) * ids.len() / threads];
                    let (path, digest) = (&path, &digest);
                    std::thread::Builder::new()
                        .stack_size(8 * 1024 * 1024)
                        .spawn_scoped(scope, move || reader(path, digest, chunk))
                        .unwrap()
                })
                .collect();
            assert_eq!(jobs.len(), threads);
            jobs.into_iter()
                .map(|job| job.join().unwrap())
                .collect::<Vec<_>>()
        });
        let wall = start.elapsed();
        let mut totals = Samples::new();
        let mut hashes = Vec::new();
        for (times, rows) in parts {
            for (name, elapsed) in times {
                *totals.entry(name).or_default() += elapsed;
            }
            for row in rows {
                let g = row.lifetime.controller;
                hashes.push(crate::sha256(
                    &serde_json::to_vec(&(
                        row.intent,
                        row.record,
                        row.shutdown,
                        row.lifetime.lifetime,
                        g.physical,
                        g.writer,
                        g.service,
                        g.local,
                        g.controller,
                    ))
                    .unwrap(),
                ));
            }
        }
        assert_eq!(hashes.len(), ids.len());
        assert_eq!(reference.get_or_insert_with(|| hashes.clone()), &hashes);
        let elapsed: BTreeMap<_, _> = totals.iter().map(|(k, v)| (*k, v.as_millis())).collect();
        println!(
            "history sample {}",
            serde_json::json!({
                "threads":threads,"rows":ids.len(),"wallMs":wall.as_millis(),"sumMs":elapsed,
                "resultSha256":crate::sha256(&serde_json::to_vec(&hashes).unwrap())
            })
        );
        check_copy(&path, &digest);
    }
}
