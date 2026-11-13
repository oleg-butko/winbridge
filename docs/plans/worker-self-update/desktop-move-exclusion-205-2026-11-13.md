# Desktop image move owner

2026-11-13/.205, feat/updater-desktop-move-exclusion-205. Base682f39f contains
actual ffdae15 GUI Save/Exit/reopen proof (39 public files twice, report62710f18),
and ffdae15 full component proof (67 files twice, reporte61b73c5). This new source
has not executed on Windows yet and is not credited by those earlier gates.

OwnedDesktopImage holds one READ+DELETE file handle without read/write/delete sharing,
excluding new data/loader opens while retaining the existing one-use handle
rename implementation. Revalidation hashes that same original data handle and
uses an attributes-only open to prove current name/File ID; single links and
non-reparse input remain mandatory. Source directory remains pinned. An error
retains the owner; a foreign rebound name is never adopted. Both old and candidate
images can remain excluded through their respective retire/place operations.

Default OwnedRuntimeFile::acquire retains its existing sharing behavior.
Excluded mode is private behind OwnedDesktopImage. Generic into_read_pin refuses
it without closing the owner or running a transfer callback: a future explicit
original launch transfer must implement that lifecycle. This is file custody,
not GUI exit/headless proof, root authority, admission or a spawn permission.

New full-profile selector runtime_files:: covers original move/read-handoff
regressions plus exact image/hash rejection, old/new loader denial across moves,
occupied destination/no replay, retained exclusion on failed generic handoff and
foreign DELETE/open/rename refusal. Loader probes use actual disposable PE copies
and owned atomic suspended Jobs; no process is resumed. Cleanup must confirm the
same parent handle and empty Job. All new Windows contexts/logs are retained;
there is no listener, GUI or installed-runtime change.

MSVC all-target Clippy platform/updater/worker passed before final extra rebind
case; final Clippy/full/native pending. Runtime replacement/keeper guards stay
blocked for opted-in desktop until typed custody transfer is implemented.
Mandatory headless disposition, launcher, genuine SDK25/26 compatibility and
public installation remain unfinished. No prepareExitContract advertising.

API references: [CreateFileW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew),
[SetFileInformationByHandle](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-setfileinformationbyhandle).
The implementation requests DELETE for the existing handle rename, and performs
its full-content check through the retained original handle; metadata is not a
substitute for hashing. Native behavior still requires the new Windows tests.

Final source review selected share_mode(0) for the new owner: unlike the separate
readonly image-exclusion primitive, this object already owns DELETE access and
can rename via that original handle. It need not admit a foreign DELETE open.
Metadata-only name observation must still coexist; actual native tests cover
this and the same-handle rename. Default move/read-sharing mode is unchanged.

Final strict-mode all-target MSVC Clippy and24 profile tests passed. TypeScript
and UI build passed. Each real loader attempt persists actual PID/birth/Job,
expected image hash and partial output context before any possible resume
(the fixture never requests resume). Context paths are emitted to native logs.
New full local/Windows checks are next; no OS behavior is credited yet.

2026-11-13/.205: **4e70d16 move-exclusion full component gate passed**.
Native task444533d1-b743-49be-9067-54f4ae46ce10/run20261113-191615-47e95de0
succeeded0;69 files verified twice, reportSHAe26b4ca5a166bc0b64f501269d87a8373c892aeeb3edbfda06a4757746b9a8fc.
Actual runtime_files13 passed, including6 new suspended loader/move/custody
regressions. Every original owned child/Job cleanup was confirmed. No GUI,
network listener or runtime installation. Ordinary worker48/gen24c3972c active0
healthy connected unchanged after full. Windows26720587776→26162491392 bytes.
Local1391/19ignored/143groups plus contracts/TS/UI passed;
Debian7664967680→7462780928. This proves the tested source only, not the later
review fix: metadata-only directory pins do not enforce no-delete sharing.
Correction is WIP on fix/windows-directory-pin-sharing-205/b86d6a6 with new
full local/native task89c55689/run20261113-193302-d6d40f8d pending. Do not credit
this gate to that source or to typed desktop/keeper/launcher cutover handoff.
