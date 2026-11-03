# Review main after .203 continuation, 2026-11-02

Pulled main fast-forward from5f6fec4 to303cb8b, clean worktree. Reviewed the
bounded joined runtime/source hashing, known-COMMIT retention, consuming Start,
transaction-local lifetime prefix and coherent startup snapshot. Full content/
identity/path checks and original3s/10s/240s grants remain; cached historical data
does not become a live process/owner. No important production bug identified in
those changes so far. Main32 actual pass is documented separately and is not two
full workflows or production installation.

## Main33 failure confirmed from the original Windows task

The console supplied by the user is
`K:\VMs\shared\WinBridge\history\.203\console-log-2026-11-02(1)`.
Rather than replaying its run, .204 observed original task
068f30f8-4403-471e-a90d-bd1202bc2cf2/run20261102-173114-2e898f30 through its own
connected controller. Sources e4d341a/73e2b68/303cb8b were frozen A/B/C; the
auxiliary endpoint was .203:1144, fixed test slot runtime-test-204.

The first cycle reached Confirmed Active/keeper. Next bootstrap failed before
Start with `Fresh updater is not from the requested clean source/target`.
next_bootstrap.begin copied the first candidate updater built from B but set the
request source to C. FreshUpdater correctly rejects this mismatch. The independent
synthetic graph had not required updaterBuild provenance, so its successful audit
did not cover this real boundary.

Fix direction: prepare/query a fresh helper from requested C in a separate
registered staging project before bootstrap, retaining the strict fresh-source
checks. Do not relabel B as C or relax FreshUpdater. The next coordinator's native
barriers must then be tied to C, while its logical worker/loaded baseline remain B.
Build preparation precedes all bounded admission/startup grants. Implemented in
update_shutdown/bootstrap_helper.rs: create-only verified C archive staging,
existing local target cache with the same exclusive candidate lease, offline
Cargo build, original suspended compiler/Job identity recorded before Resume,
concurrent bounded output draining, known root exit AND empty tree AND joined
readers before cache release. A 900s compiler budget can request cancellation
once; unknown cleanup continues observing that same attempt and blocks archival.
It does not extend the original3s/10s/240s updater grants. Current source/runtime
is not used as C input, and the installed worker is not rebuilt or replaced.

The queried C helper is copied independently before W1's existing FreshUpdater
checks. Six additional public files bind compiler intent/spawn/exit, clean queried
image/build and bounded output. Truncation is declared, never treated as full
compiler output. The full Main33 reader now requires54 factual inputs and101
negative audits; a coherent old B helper and coherently rebound A/B coordinator
barriers are rejected. Main32 legacy selection/defaults remain distinct.

## Failed-before-Start cleanup

retire_runtime unconditionally deserialized report.supervisor even though the
failed no-Start report contained null. This masked the original error and skipped
the original retirement receipt. Added a data-only helper: a typed failed report
with startAttempted=false may have no supervisor; a started/unknown attempt with
no record still refuses cleanup scope. An emitted trigger without an observed
report also keeps the slot blocked. This helper does not create physical custody;
the existing owned guardian/activation/sentinel exit, empty-Job and reader checks
remain mandatory. Successful two-cycle retirement still needs both activation
Jobs and four total Jobs. Existing archive policy already supports failed bodies
with zero, one or two actual activation Jobs.

The PS report now initializes runtimeArchive=null, so a failed pre-archive path
does not throw a missing-property exception before exporting partial diagnostics.
No existing Windows snapshot/report is edited. These fixes apply to future runs.
Three portable regression tests pass, including unknown creation/malformed data.

## Retained evidence and current restriction

Task terminal failed/exit1 confirmed.74 ready files read/verified twice; report
SHA9220ad83cbdc033ad7c2dd42fd677d7dd215c391a325d22c4ce21c0b0876fcc2.
Windows available bytes before23485878272/after21773639680. No next coordinator
was created (startAttempted=false, originalRetained=false, phases empty).

Because the old snapshot panicked during retirement, its report has no native
retirement/archive. Slot reservation06092f1f-293e-4e94-9460-6c524825ea46 stays blocked;
do not reopen the old reservation, synthesize retirement, or automatically reuse
the slot. First preserve/inspect original failed-case evidence and obtain a
concrete recovery route before any new dependent Windows run. Runtime/config/
journal files are retained. Normal installed worker source48/genfa49 remains
healthy, connected to .204; normal controller PID3954 has not been restarted.

## Readonly Windows inspection and continuation

Task de11e306-3a1b-4f44-8781-d121c9fec5bf succeeded0. Preserved exact original
bootstrap-observed.json (SHA bdd51ef6...), supervisor.json (0bb82b2a...),
sentinel-retired.json (4964d240...) and after-main-guardian-cleanup (427a3ed0...).
The sentinel receipt confirms original exit/empty Job/joined readers. The only
process matching the runtime/case filter was the inspector itself, PID22316,
verified against its accepted TaskRecord. Guardian/sentinel/domain Job opens
returned ERROR_FILE_NOT_FOUND(2): this is UNKNOWN, never a fresh empty-Job proof.
The archive-name string was also picked up by the broad diagnostic string filter;
it is not a Job and is excluded from any cleanup interpretation. No mutation,
termination, runtime move or slot reuse was performed. An earlier readonly
inspection failed on PowerShell FileInfo.Parent under StrictMode; its terminal
failure was retained, corrected to Directory, and a distinct readonly task ran.

Next required Windows integration remains a NEW clean A/B/C Main33 run only after
a separate, reviewed conservation/recovery of the failed activated test slot.
Do not manufacture runtime-retirement.json, replay the old accepted submission,
reopen the closed reservation, apply the unstarted-slot two-file recipe, or
interpret this source-only fix as two successful workflows. Keep the installed
worker running; desktop and test windows are not needed. Production installation,
U2 fault scenarios and later U3/U4 stages remain unproved/closed.

## Validation of this change

- 13 targeted portable worker tests passed (retirement3, generation4, native-support2,
  pipeline-reply2 and real-process queue2).25 updater bootstrap/model/SQL tests passed.
- 37 Python test methods across seven suites passed; full coherent Main33 graph
  includes101 negative audits and required54 raw files.
- Linux worker/tests Clippy and Windows MSVC worker/tests Clippy passed with
  update-validation and -D warnings. The final targeted native-fixture compile also passed after the last
  diagnostic-only adjustment. Cross compilation is not native execution.
- Saved successful Main32 report reread twice: all83 bytes/SHA files verified,
  strengthened bootstrap reader and32 negative audits identical. No task submitted.
- Windows metadata task aded752a-ec5d-474f-8d0c-d7be82d662d5 succeeded0:
  exact four script SHA copies, three parsers, third-source policy and53 export
  mappings;19 checks. Synthetic metadata only, no application processes/runtime effects.
- cargo fmt, git diff --check and scaffold351 Markdown/local links pass.
- Debian free space before targeted builds8.8–8.9GiB; subsequent measurements8.5–8.7GiB.
  No Windows build/cache cleanup or installed runtime mutation in this review.

Evidence stays untracked under .winbridge/review-204-2026-11-02. This review started
with a clean tracked main; no user-modified/unversioned configuration was changed
and no source backup was required. Prior actual Main32 readiness is retained;
Main33 completion/public self-update readiness is NOT asserted.

## Fresh-C Main33 retry: source A frozen

Source A is clean commit 3a1aae87b3b04b5447f91238ca5912b89a595be2, archive
winbridge-20261103T034355Z-3a1aae8-817727f1.zip (SHA 498898768e3f60b03d044394d1d24f910f784a65bc7cbf2682ae7ae47c9f1616,
manifest SHA 25f2fa1e3346fd19da2e9a5bde67ec9edd9d167d97ef57386afb44d800d4e1ae). It includes1077ce0 helper/reader fixes and
the approved manual-conservation completion. This doc-only successor is the
distinct source B baseline, with the same19/25 SDK/code. C will be another
doc-only successor, independently pinned; no same-source relabeling.
Current installed worker/normal controller remain unchanged.

Source B is clean commit 7c11d23ec41ff04a49dc3387a553f878fa9c1ee7, archive
winbridge-20261103T034441Z-7c11d23-fdbacf9a.zip (SHA 3741b6c33a6eda90af96893417a24658a14dbfa8755af2a92a4d4d1098a90743,
manifest SHA a0138685e538ccd75c80681c78aa507a219bcdbb84ba5b7b7986b53fec4cebc0). This next doc-only successor is source C,
whose fresh updater must be built BEFORE W1 bootstrap; W1/baseline remain B.
Both full cycles remain isolated-native-v13 with a separate production-v19
refusal case. No change to production policy/startup budgets/public install.
