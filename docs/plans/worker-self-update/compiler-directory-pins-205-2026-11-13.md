# Compiler source directory pin correction

2026-11-13/.205, follow-up to archive helper935c963 on
fix/windows-archive-pin-sharing-205. WinBridgeCompilerSourcePinsV1.Directory used
the same ineffective READ_ATTRIBUTES-only access with DELETE sharing omitted.
Request LIST_DIRECTORY|READ_ATTRIBUTES (0x81) for directories. File input pins,
READ|WRITE directory sharing, reparse/single-link checks and cache leases remain.

New test-compiler-directory-pins.ps1 uses only a fresh child of its registered
project cwd. It actually renames an empty directory before/after original pin
release and checks the same File ID; tests ancestor exclusion with child writes;
and refuses an already-open foreign DELETE handle before successful acquisition
after that handle closes. The archive helper observes IDs on the compiler's
actual handle; it does not acquire an extra protective directory handle.
All contexts/reports remain on Windows; no recursive cleanup, Cargo, process,
network, runtime or GUI operation is performed by this targeted test.

Execution pending. Source935c963 archive policy is a separately pinned run and
cannot credit this later compiler change. This change also needs a fresh full
Windows compiler/source-mirror run and related Main33 before closure. Runtime
Rust/SDK26 source remains the already separately tested5a5c6e4 code; no schema,
source-custody or genuine compatibility guard is relaxed.

[MS-FSA sharing checks](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fsa/8c0e3f4f-0729-49f4-a14d-7f7add593819).

Completed: original87468cd file-only probe6fdd11f3 passed3; fresh official
Windows full5e8a10e6 passed31 verified files; related Main33 task7d33f6c4
passed144 verified files/two actual runtime exchanges and original retirement.
[Final source/proof receipts](directory-sharing-review-proof-205-2026-11-13.md).
