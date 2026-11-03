//! Prepare the requested helper before any bounded bootstrap grant. The native
//! harness owns the compiler Job; the Active worker still performs its own
//! FreshUpdater query and all original admission/Start checks afterward.
use super::*;

pub(super) fn prepare(input: &GateInput, root: &FixtureLayout) -> PathBuf {
    let next = input
        .second_target
        .as_ref()
        .expect("Explicit source C required");
    assert_eq!(std::env::var("CARGO_INCREMENTAL").as_deref(), Ok("0"));
    let project = root.join("bootstrap-fixture");
    let work = project.join("tmp-fresh-helper");
    let archive = winbridge_update::archive::stage_archive(&next.archive, &next.source, &work)
        .expect("Create-only verified helper source C staging");
    let source = work.join("source");
    winbridge_platform::require_safe_path(&input.validation_cache).unwrap();
    let cache = input.validation_cache.canonicalize().unwrap();
    let cache_layout = winbridge_update::build_cache::validation_compiler_cache(&cache).unwrap();
    let target = cache_layout.workspace_target;
    for path in [
        &cache,
        &target,
        &target.join("debug"),
        &target.join("debug/deps"),
        &target.join("debug/build"),
        &target.join("debug/.fingerprint"),
    ] {
        winbridge_platform::require_safe_path(path).unwrap();
        winbridge_platform::require_local_disk(path).unwrap();
    }
    let available_before = fs2::available_space(&cache).unwrap();
    assert!(
        available_before >= 6 * 1024 * 1024 * 1024,
        "Less than 6 GiB before fresh helper build"
    );
    // Same lease as the candidate builder. Its lifetime encloses the compiler,
    // positive tree exit, output joins and the verified copy of its result.
    let lease_path = cache_layout.candidate_lock;
    winbridge_platform::require_safe_path(&lease_path).unwrap();
    let _lease = winbridge_update::build_cache::RuntimeCompilerLease::acquire(&cache).unwrap();
    let compiler_source = _lease
        .mirror(&source, &next.source.manifest_sha256)
        .unwrap();
    let cargo = PathBuf::from(std::env::var_os("CARGO").unwrap_or_else(|| env!("CARGO").into()));
    winbridge_platform::require_local_path_prefix(&cargo).unwrap();
    winbridge_platform::require_safe_path(&cargo).unwrap();
    assert!(cargo.is_file());
    let command = ResolvedCommand {
        executable: cargo.to_string_lossy().into_owned(),
        arguments: vec![
            "build".into(),
            "-p".into(),
            "winbridge-update".into(),
            "--bin".into(),
            "winbridge-update".into(),
            "--features".into(),
            "bundled-sqlite,update-validation".into(),
            "--locked".into(),
            "--offline".into(),
            "--target-dir".into(),
            target.to_string_lossy().into_owned(),
        ],
        working_directory: compiler_source.source.to_string_lossy().into_owned(),
        timeout_ms: 900_000,
    };
    let job = format!("WinBridge-main33-helper-build-{}", uuid::Uuid::new_v4());
    let command_sha = winbridge_update::sha256(&serde_json::to_vec(&command).unwrap());
    write(
        &root.join("helper-preparation-started.json"),
        &json!({
            "schemaVersion":1,"source":next.source,"command":command,"commandSha256":command_sha,
            "jobName":job,"state":"before_create","runtimeApplied":false,"coordinatorCreated":false
        }),
    );
    eprintln!("Main33: preparing fresh updater from requested C; compiler {command:?}");
    let (mut child, stdout, stderr) =
        winbridge_platform::ManagedChild::prepare(&command, Some(&job))
            .expect("Fresh helper creation failed; preserve pending cleanup evidence");
    let identity = child
        .identity()
        .expect("Original named compiler Job required")
        .clone();
    write(
        &root.join("helper-preparation-spawned.json"),
        &json!({
            "schemaVersion":1,"commandSha256":command_sha,"identity":identity
        }),
    );
    let readers = (capture(stdout), capture(stderr));
    let mut failure = child.resume().err().map(|e| e.to_string());
    let started = Instant::now();
    let mut progress = Instant::now();
    let mut termination_attempted = false;
    let mut status = None;
    loop {
        match child.try_wait() {
            Ok(Some(done)) => status = Some(done),
            Ok(None) => {}
            Err(reason) => {
                failure.get_or_insert_with(|| reason.to_string());
            }
        }
        if status.is_some() && child.tree_is_empty().unwrap_or(false) {
            break;
        }
        if !termination_attempted
            && (failure.is_some() || started.elapsed() >= Duration::from_secs(900))
        {
            termination_attempted = true;
            let result = child.terminate_tree();
            failure = Some(format!(
                "Owned helper build cancelled at {}ms; original error={failure:?}; terminate={result:?}; original cleanup still required",
                started.elapsed().as_millis()
            ));
        }
        if progress.elapsed() >= Duration::from_secs(15) {
            eprintln!(
                "Main33: same helper compiler/Job; elapsedMs={}; exitKnown={}; cleanup={failure:?}",
                started.elapsed().as_millis(),
                status.is_some()
            );
            progress = Instant::now();
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    // A successful root exit alone never proves tree cleanup. Do not release
    // cache/pins or return to bootstrap while any original reader is pending.
    while !readers.0.is_finished() || !readers.1.is_finished() {
        std::thread::sleep(Duration::from_millis(100));
    }
    let stdout = readers.0.join().unwrap();
    let stderr = readers.1.join().unwrap();
    fs::write(root.join("helper-build-stdout.bin"), &stdout).unwrap();
    fs::write(root.join("helper-build-stderr.bin"), &stderr).unwrap();
    let status = status.unwrap();
    let cleanup = json!({"schemaVersion":1,"commandSha256":command_sha,"identity":identity,
        "processExited":true,"jobEmpty":true,"readersJoined":true,"exitCode":status.code(),
        "terminationAttempted":termination_attempted,"error":failure});
    write(&root.join("helper-preparation-exited.json"), &cleanup);
    eprintln!(
        "Main33 helper compiler stdout:\n{}",
        String::from_utf8_lossy(&stdout)
    );
    eprintln!(
        "Main33 helper compiler stderr:\n{}",
        String::from_utf8_lossy(&stderr)
    );
    assert!(
        status.success() && failure.is_none() && !termination_attempted,
        "Fresh helper build failed: {cleanup}"
    );
    winbridge_update::verify_source(&source, &next.source.manifest_sha256).unwrap();
    winbridge_update::verify_source(&compiler_source.source, &next.source.manifest_sha256).unwrap();
    let cached = target.join("debug/winbridge-update.exe");
    let image = work.join("winbridge-update.exe");
    assert!(!image.exists());
    fs::copy(&cached, &image).unwrap();
    let query = query_image(&image, ArtifactRole::Updater).unwrap();
    let build = &query.descriptor.build;
    assert!(query.cleanup_verified && !build.source_dirty);
    assert_eq!(
        build.source_commit.as_ref(),
        Some(&next.source.source_commit)
    );
    assert_eq!(
        build.source_manifest_sha256.as_ref(),
        Some(&next.source.manifest_sha256)
    );
    assert_eq!(query.image.sha256, cached_build_sha256(&cached));
    let proof = json!({"schemaVersion":1,"kind":"main33_fresh_helper_preparation","passed":true,
        "source":next.source,"archive":archive,"compilerSourceMirror":compiler_source,"compilerCacheDirectory":cache,"command":command,"commandSha256":command_sha,
        "cleanup":cleanup,"image":query.image,"descriptor":query.descriptor,
        "storage":{"availableBytesBefore":available_before,"availableBytesAfter":fs2::available_space(&cache).unwrap()},
        "stdoutSha256":winbridge_update::sha256(&stdout),"stderrSha256":winbridge_update::sha256(&stderr),
        "outputCaptureLimitBytes":2*1024*1024,"outputMayBeTruncated":stdout.len()==2*1024*1024 || stderr.len()==2*1024*1024,
        "runtimeApplied":false,"coordinatorCreated":false});
    write(&root.join("helper-preparation.json"), &proof);
    image
}

pub(super) fn require_cleanup(root: &FixtureLayout) {
    if root.join("helper-preparation-started.json").is_file() {
        let started: serde_json::Value = serde_json::from_slice(
            &fs::read(root.join("helper-preparation-started.json")).unwrap(),
        )
        .unwrap();
        let spawned: serde_json::Value = serde_json::from_slice(
            &fs::read(root.join("helper-preparation-spawned.json"))
                .expect("Original helper creation remains unconfirmed; preserve slot"),
        )
        .unwrap();
        let exited: serde_json::Value = serde_json::from_slice(
            &fs::read(root.join("helper-preparation-exited.json"))
                .expect("Original helper cleanup remains unconfirmed; preserve slot"),
        )
        .unwrap();
        assert_eq!(started["commandSha256"], spawned["commandSha256"]);
        assert_eq!(spawned["commandSha256"], exited["commandSha256"]);
        assert_eq!(spawned["identity"], exited["identity"]);
        for key in ["processExited", "jobEmpty", "readersJoined"] {
            assert_eq!(exited[key], true);
        }
    }
}
