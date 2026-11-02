//! Owned only by the fixture parent, outside the updater's targeted Jobs. This
//! IPC-only fixture image is copied outside runtime so it cannot lock cutover.
use super::*;
use winbridge_platform::{
    infrastructure::{self, PinnedProcess},
    process_identity::{observe_process, ProcessIdentity, ProcessObservation},
    ManagedChild,
};

pub(super) struct Sentinel {
    child: ManagedChild,
    pin: PinnedProcess,
    image: winbridge_update::artifact::ImageEvidence,
    identity: ProcessIdentity,
    output: (
        std::thread::JoinHandle<Vec<u8>>,
        std::thread::JoinHandle<Vec<u8>>,
    ),
}
impl Sentinel {
    pub(super) fn start(root: &FixtureLayout, main_job: &str) -> Self {
        let directory = root.join("sentinel-fixture");
        fs::create_dir(&directory).unwrap();
        let source = root.runtime().join("winbridge-fixture.exe");
        let path = directory.join("winbridge-fixture.exe");
        // create_new protects a previous attempt's image/evidence.
        let mut target = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        std::io::copy(&mut fs::File::open(&source).unwrap(), &mut target).unwrap();
        target.sync_all().unwrap();
        drop(target);
        let image = inspect_image(&path).unwrap();
        assert_eq!(image.sha256, inspect_image(&source).unwrap().sha256);
        let command = ResolvedCommand {
            executable: path.to_str().unwrap().into(),
            arguments: vec!["long".into()],
            working_directory: directory.to_str().unwrap().into(),
            timeout_ms: 5_400_000,
        };
        let name = format!(
            "WinBridge-shutdown-sentinel-validation-{}",
            uuid::Uuid::new_v4()
        );
        let (mut child, out, err) =
            ManagedChild::prepare_atomic_executable(&command, Some(&name), None).unwrap();
        let output = (capture(out), capture(err));
        let identity = child.identity().unwrap().clone();
        let stamp = infrastructure::stamp(child.id()).unwrap();
        assert_eq!(stamp.process_id, identity.process_id);
        assert_eq!(stamp.birth, identity.creation_time.to_string());
        assert_eq!(stamp.host_id, identity.host_id);
        assert_eq!(stamp.session_id, identity.session_id);
        let pin = PinnedProcess::live(&stamp).unwrap();
        pin.require_job_membership(&name).unwrap();
        pin.require_outside_job(main_job).unwrap();
        // Record exact original custody before execution, never reopen by PID
        // or deserialize a report to obtain a process termination capability.
        write(
            &root.join("sentinel-before-resume.json"),
            &json!({
                "schemaVersion":1,"image":image,"identity":identity,"process":stamp,
                "mainJob":main_job,"outsideMainJob":true,"command":command
            }),
        );
        child.resume().unwrap();
        let sentinel = Self {
            child,
            pin,
            image,
            identity,
            output,
        };
        let until = Instant::now() + Duration::from_secs(10);
        let expected = format!("{} long", sentinel.identity.process_id);
        loop {
            sentinel.pin.require_live().unwrap();
            if fs::read_to_string(directory.join("runs.log"))
                .ok()
                .is_some_and(|s| s.lines().eq([expected.as_str()]))
            {
                break;
            }
            assert!(
                Instant::now() < until,
                "Observe original sentinel startup; never respawn"
            );
            std::thread::sleep(Duration::from_millis(25));
        }
        sentinel.observe(root, "started", &[main_job]);
        sentinel
    }

    pub(super) fn observe(
        &self,
        root: &FixtureLayout,
        stage: &str,
        excluded_jobs: &[&str],
    ) -> serde_json::Value {
        self.pin.require_live().unwrap();
        self.pin
            .require_job_membership(&self.identity.job_name)
            .unwrap();
        assert_eq!(
            inspect_image(Path::new(&self.image.path)).unwrap(),
            self.image
        );
        for job in excluded_jobs {
            self.pin.require_outside_job(job).unwrap();
        }
        let view = json!({"schemaVersion":1,"stage":stage,"process":self.pin.identity(),"identity":self.identity,"image":self.image,"alive":true,"ownJobMembership":true,"outsideJobs":excluded_jobs});
        write(&root.join(format!("sentinel-{stage}.json")), &view);
        view
    }

    pub(super) fn finish(mut self, root: &FixtureLayout, main_job: &str) -> serde_json::Value {
        let survived = self.observe(root, "after-main-guardian-cleanup", &[main_job]);
        self.child.terminate_tree().unwrap();
        let until = Instant::now() + Duration::from_secs(10);
        loop {
            if self.child.try_wait().unwrap().is_some() && self.child.tree_is_empty().unwrap() {
                break;
            }
            assert!(
                Instant::now() < until,
                "Original sentinel cleanup unknown; preserve same attempt and slot"
            );
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(self.pin.exited().unwrap());
        assert!(matches!(
            observe_process(&self.identity),
            ProcessObservation::Empty(_)
        ));
        fs::write(
            root.join("sentinel-stdout.log"),
            self.output.0.join().unwrap(),
        )
        .unwrap();
        fs::write(
            root.join("sentinel-stderr.log"),
            self.output.1.join().unwrap(),
        )
        .unwrap();
        let proof = json!({"schemaVersion":1,"survived":survived,"identity":self.identity,"processExited":true,"jobEmpty":true,"readersFinished":true,"originalOwnerCleanupOnly":true});
        write(&root.join("sentinel-retired.json"), &proof);
        proof
    }
}
