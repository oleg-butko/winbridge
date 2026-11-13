# Actual GUI save/exit fixture

2026-11-13/.205, feat/updater-desktop-native-205. Base47c6934 has independent
full component proof (65 files twice); this new source has no native proof yet.

Separate feature-gated worker Main hook and explicit Tauri validation scenarios
exercise original-parent authorization, real DOM form queues, a held save ACK,
frontend admission closure and visible backend Saved. The supervisor issues one
Save, then a separate Exit, observes the original GUI kernel handle and retains
its exclusive launch gate. Foreground/background relaunch must fail until the
original supervisor exits; reopened forms must match the saved Unicode state.
Normal quit must leave the isolated worker alive, with no submitted tasks.

The fixture uses an exact clean source archive for baseline and candidate. Its
real candidate build/helpers reach CandidateVerified; it never installs runtime,
starts network, changes firewall, or claims genuine SDK25/26 compatibility. All
four baseline roles have exact archive provenance and verified image copies.
Main33 inputs and schema26 ownership guards remain unchanged.

Native script requires the SAME source's successful full component report before
opening any GUI. A separate ignored integration target is linked by full profile,
then executed only by explicit scripts/validate-desktop-prepare-native.py. Root,
worker, supervisor and GUI process identities/Jobs/logs are retained. Unknown
cleanup holds the original handles and forbids automatic namespace reuse. Public
report whitelist excludes the local private original-parent nonce file.

Current checks: updater/worker MSVC all-target Clippy passed before final fixture
runner additions; TS/UI build passed. New full local/Windows and actual GUI gate
are still required. prepareExitContract=null and public install remain disabled.
After this gate: explicit headless disposition; continuous image-exclusion and
read-pin custody through cutover; keeper/launcher handoff; genuine SDK25/26 gates.
