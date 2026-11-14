//! Real distinct pipe peers, retained original child/Job, no network or GUI.
use super::*;
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Write},
    time::{Duration, Instant},
};
use winbridge_platform::{ManagedChild, OutputReader};

#[tokio::test]
#[ignore = "Original owned local peer child only; requires a fresh explicit fixture cwd"]
async fn client_peer_helper() {
    let root = std::env::current_dir().unwrap();
    assert!(root
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with("winbridge-retained-desktop-peer-"));
    assert_eq!(
        std::fs::read(root.join("probe-kind")).unwrap(),
        b"WinBridge desktop peer direction probe v1"
    );
    let input: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("input.json")).unwrap()).unwrap();
    let address = input["endpoint"].as_str().unwrap();
    let expected = u32::try_from(input["serverPid"].as_u64().unwrap()).unwrap();
    let mut pipe = crate::supervisor::connect(address, expected).await.unwrap();
    let peer = pipe.local_peer().unwrap();
    // A dishonest payload is deliberately independent of the real pipe peer.
    crate::write_frame(
        &mut pipe,
        &serde_json::to_vec(&serde_json::json!({
            "serverPidFromOs":peer.process_id(),"clientPid":std::process::id(),"advertisedPeerPid":1
        }))
        .unwrap(),
    )
    .await
    .unwrap();
    assert_eq!(
        crate::read_frame(&mut pipe).await.unwrap(),
        b"peer observed"
    );
}

fn capture(mut reader: OutputReader) -> std::thread::JoinHandle<io::Result<Vec<u8>>> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes)?;
        Ok(bytes)
    })
}

#[tokio::test]
async fn both_pipe_directions_observe_distinct_original_processes_despite_payload_pid() {
    let root = tempfile::Builder::new()
        .prefix("winbridge-retained-desktop-peer-")
        .tempdir()
        .unwrap()
        .keep();
    std::fs::write(root.join("README.storage.txt"), b"WinBridge retained desktop peer probe. Preserve original PID/Job/input/hash and partial logs. Unknown exit never authorizes replay or cleanup.\n").unwrap();
    std::fs::write(
        root.join("probe-kind"),
        b"WinBridge desktop peer direction probe v1",
    )
    .unwrap();
    let address = format!(
        r"\\.\pipe\WinBridge-peer-direction-{}-{}",
        std::process::id(),
        root.file_name().unwrap().to_string_lossy()
    );
    let mut server = crate::create_pipe(&address, true).unwrap();
    std::fs::write(
        root.join("input.json"),
        serde_json::to_vec(&serde_json::json!({"endpoint":address,"serverPid":std::process::id()}))
            .unwrap(),
    )
    .unwrap();
    let image = root.join("client.exe");
    std::fs::copy(std::env::current_exe().unwrap(), &image).unwrap();
    let image_sha256 = format!("{:x}", Sha256::digest(std::fs::read(&image).unwrap()));
    let job = format!(
        "WinBridge-peer-direction-{}-{}",
        std::process::id(),
        root.file_name().unwrap().to_string_lossy()
    );
    let command = winbridge_protocol::ResolvedCommand {
        executable: image.to_string_lossy().into(),
        arguments: vec![
            "--exact".into(),
            "local_peer::process_tests::client_peer_helper".into(),
            "--ignored".into(),
            "--nocapture".into(),
        ],
        working_directory: root.to_string_lossy().into(),
        timeout_ms: 10000,
    };
    std::fs::write(root.join("intent.json"),serde_json::to_vec(&serde_json::json!({"command":command,"jobName":job,"imageSha256":image_sha256,"processReplay":false})).unwrap()).unwrap();
    let (mut child, out, err) = ManagedChild::prepare_atomic_executable(&command, Some(&job), None)
        .unwrap_or_else(|error| panic!("Spawn failed; retain {}: {error}", root.display()));
    let pid = child.id();
    eprintln!(
        "Original peer child PID {pid}, Job {job}; retained {}",
        root.display()
    );
    let context = std::fs::write(root.join("original-process.json"),serde_json::to_vec(&serde_json::json!({"pid":pid,"identity":child.identity(),"jobName":job,"imageSha256":image_sha256})).unwrap());
    let stdout = capture(out);
    let stderr = capture(err);
    let observed = if context.is_ok() {
        match child.resume() {
            Ok(()) => tokio::time::timeout(Duration::from_secs(5), async {
                server.connect().await?;
                let peer = server.local_peer()?;
                if peer.process_id() != pid {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "Foreign pipe peer; original child retained",
                    ));
                }
                let bytes = crate::read_frame(&mut server).await?;
                let value: serde_json::Value = serde_json::from_slice(&bytes)?;
                crate::write_frame(&mut server, b"peer observed").await?;
                Ok::<_, io::Error>((peer.process_id(), value))
            })
            .await
            .map_err(|_| io::Error::other("Original pipe peer observation expired"))
            .and_then(|value| value),
            Err(error) => Err(error),
        }
    } else {
        Err(io::Error::other(
            "Original process context could not be retained; no resume",
        ))
    };
    let stopped = child.terminate_tree();
    let until = Instant::now() + Duration::from_secs(10);
    let closed = loop {
        if matches!(child.try_wait(), Ok(Some(_))) && child.tree_is_empty().unwrap_or(false) {
            break true;
        }
        if Instant::now() >= until {
            break false;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    if !closed {
        child.close_unconfirmed();
        panic!(
            "Original peer child/Job exit unconfirmed; retain {}",
            root.display()
        );
    }
    let until = Instant::now() + Duration::from_secs(5);
    while !(stdout.is_finished() && stderr.is_finished()) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        stdout.is_finished() && stderr.is_finished(),
        "Original peer capture unconfirmed; retain {}",
        root.display()
    );
    std::fs::write(root.join("stdout.log"), stdout.join().unwrap().unwrap()).unwrap();
    std::fs::write(root.join("stderr.log"), stderr.join().unwrap().unwrap()).unwrap();
    File::create_new(root.join("original-exit-job-empty"))
        .unwrap()
        .write_all(b"original process exited; original Job empty; output drained")
        .unwrap();
    stopped.unwrap();
    context.unwrap();
    let (actual_client, value) = observed.unwrap_or_else(|error| {
        panic!(
            "Peer observation failed; retain {}: {error}",
            root.display()
        )
    });
    assert_eq!(actual_client, pid);
    assert_eq!(value["clientPid"], pid);
    assert_eq!(value["serverPidFromOs"], std::process::id());
    assert_ne!(pid, std::process::id());
    assert_eq!(value["advertisedPeerPid"], 1);
    assert_ne!(actual_client, 1);
    std::fs::write(root.join("report.json"),serde_json::to_vec(&serde_json::json!({"passed":true,"serverPid":std::process::id(),"clientPid":pid,"observed":value,"originalExitVerified":true,"jobEmpty":true,"processReplay":false,"networkStarted":false})).unwrap()).unwrap();
}
