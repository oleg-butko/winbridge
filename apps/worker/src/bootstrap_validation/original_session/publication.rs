//! Publish complete fixture evidence at a new path. Readers use its presence as a barrier.
use std::{fs, io, io::Write, path::Path};
use winbridge_platform::source_files::{move_new, PinnedDirectory};

pub fn publish_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("Fixture evidence directory is missing"))?;
    let directory = PinnedDirectory::acquire(parent, None)?;
    let staged = parent.join(format!(".original-session-{}.part", uuid::Uuid::new_v4()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&staged)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    directory.revalidate()?;
    // Leave failed staging available for diagnostics. A collision must never
    // replace a barrier or an observation from an earlier attempt.
    move_new(&staged, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_barrier_is_complete_on_first_observation_and_never_replaced() {
        let directory = tempfile::tempdir().unwrap();
        let marker = directory.path().join("original-trigger.ready");
        let content = vec![b'a'; 256 * 1024];
        let observed = std::thread::scope(|scope| {
            let writer = scope.spawn(|| publish_new(&marker, &content));
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
            let bytes = loop {
                match fs::read(&marker) {
                    Ok(bytes) => break bytes,
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {
                        assert!(std::time::Instant::now() < deadline, "No marker published");
                        std::thread::yield_now();
                    }
                    Err(error) => panic!("Marker read failed: {error}"),
                }
            };
            writer.join().unwrap().unwrap();
            bytes
        });
        assert_eq!(observed, content);
        assert!(publish_new(&marker, b"different attempt").is_err());
        assert_eq!(fs::read(&marker).unwrap(), content);
    }
}
