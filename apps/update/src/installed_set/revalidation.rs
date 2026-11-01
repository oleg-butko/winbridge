//! Four bounded, joined full-content checks. No cached hash or metadata-only
//! shortcut; spawn failure falls back to the same inspection on the caller.
use super::{ImageEvidence, Result, FILES};
use std::{io, path::Path, thread};

pub(super) fn image(expected: &ImageEvidence) -> Result<()> {
    if crate::artifact::inspect_image(Path::new(&expected.path))? != *expected {
        return Err("Installed runtime image identity/content changed".into());
    }
    Ok(())
}
pub(super) fn images(images: &[ImageEvidence]) -> Result<()> {
    inspect_with(images, &image, |_| Ok(()))
}

fn inspect_with(
    images: &[ImageEvidence],
    inspect: &(impl Fn(&ImageEvidence) -> Result<()> + Sync),
    mut before_spawn: impl FnMut(usize) -> io::Result<()>,
) -> Result<()> {
    // The installed-set contract contains exactly these four roles. Refuse
    // malformed observations rather than create unbounded verifier threads.
    if images.len() != FILES.len() {
        return Err("Installed runtime must contain exactly four images".into());
    }
    thread::scope(|scope| {
        let mut jobs = Vec::with_capacity(FILES.len());
        let mut outcomes = vec![None; FILES.len()];
        for (index, expected) in images.iter().enumerate() {
            let launched = before_spawn(index).and_then(|()| {
                thread::Builder::new()
                    .name(format!("winbridge-image-check-{index}"))
                    .spawn_scoped(scope, move || inspect(expected))
            });
            match launched {
                Ok(job) => jobs.push((index, job)),
                Err(_) => outcomes[index] = Some(inspect(expected)),
            }
        }
        // Join EVERY verifier, even after another file failed or a reader
        // panicked. No early return may leave a detached background check.
        for (index, job) in jobs {
            outcomes[index] = Some(job.join().unwrap_or_else(|_| {
                Err("Installed runtime image verifier panicked; verification failed".into())
            }));
        }
        // Report the first failing file in manifest order, independently of
        // scheduling. A successful fallback never turns a failed hash into OK.
        for outcome in outcomes {
            outcome.ok_or("Installed runtime image verification missing")??;
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    fn fixture() -> Vec<ImageEvidence> {
        (0..FILES.len())
            .map(|i| ImageEvidence {
                path: i.to_string(),
                file_identity: format!("fixture-{i}"),
                bytes: 1,
                sha256: "a".repeat(64),
                query_supported: true,
            })
            .collect()
    }
    struct Running<'a>(&'a AtomicUsize);
    impl Drop for Running<'_> {
        fn drop(&mut self) {
            self.0.fetch_sub(1, Ordering::AcqRel);
        }
    }
    #[test]
    fn every_reader_finishes_once_on_success_failure_and_partial_spawn_fallback() {
        for failed_spawn in [None, Some(0), Some(2), Some(3)] {
            for failed_image in [None, Some(0), Some(2)] {
                let images = fixture();
                let calls: [AtomicUsize; 4] = std::array::from_fn(|_| AtomicUsize::new(0));
                let active = AtomicUsize::new(0);
                let result = inspect_with(
                    &images,
                    &|image| {
                        active.fetch_add(1, Ordering::AcqRel);
                        let _running = Running(&active);
                        let i: usize = image.path.parse().unwrap();
                        calls[i].fetch_add(1, Ordering::AcqRel);
                        if i == 3 {
                            thread::sleep(std::time::Duration::from_millis(5));
                        }
                        if failed_image == Some(i) {
                            Err(format!("Unreadable image {i}"))
                        } else {
                            Ok(())
                        }
                    },
                    |i| {
                        if failed_spawn == Some(i) {
                            Err(io::Error::other("fixture spawn failure"))
                        } else {
                            Ok(())
                        }
                    },
                );
                assert_eq!(result.is_err(), failed_image.is_some());
                assert!(calls.iter().all(|c| c.load(Ordering::Acquire) == 1));
                assert_eq!(
                    active.load(Ordering::Acquire),
                    0,
                    "No reader survives the result"
                );
            }
        }
    }
    #[test]
    fn a_panicked_reader_fails_closed_and_all_other_readers_are_joined() {
        let images = fixture();
        let active = AtomicUsize::new(0);
        let done = AtomicUsize::new(0);
        let error = inspect_with(
            &images,
            &|image| {
                active.fetch_add(1, Ordering::AcqRel);
                let _running = Running(&active);
                if image.path == "1" {
                    panic!("fixture verifier panic");
                }
                thread::sleep(std::time::Duration::from_millis(5));
                done.fetch_add(1, Ordering::AcqRel);
                Ok(())
            },
            |_| Ok(()),
        )
        .unwrap_err();
        assert!(error.contains("panicked"));
        assert_eq!(active.load(Ordering::Acquire), 0);
        assert_eq!(done.load(Ordering::Acquire), 3);
    }
    #[test]
    fn malformed_image_count_cannot_start_any_verifier() {
        for size in [0, 3, 5, 100] {
            let images = vec![fixture()[0].clone(); size];
            assert!(
                inspect_with(&images, &|_| panic!("No inspection"), |_| panic!(
                    "No spawn"
                ))
                .is_err()
            );
        }
    }
}
