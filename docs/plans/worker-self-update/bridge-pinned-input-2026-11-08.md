# Parse config and bootstrap from the same pinned files

2026-11-08/.204. Internal input validation fix; updater schema26 unchanged.

Both entry Input::load and shared V1/V2 CreationPins captured a config pin, then
reopened the pathname through load_config for parsing. They now parse the bytes
from that SAME held handle. Existing config schema/absolute path/local disk/
source-runtime overlap/build timeout/worker config checks remain in one shared
config_from_bytes validator; the public pathname loader retains its behavior.
This parser still performs all existing filesystem validation. It is not a
creator/worker/SQL permission. Existing per-checkpoint path/pin freshness checks
remain mandatory and are unchanged.

Pinned::read_verified_bytes centralizes the formerly duplicated bounded bootstrap
read, resets the original handle cursor, verifies single link, original physical
identity/size and complete SHA after reading, and refuses invalid/oversized bounds
before allocating. Config capture now uses its real64KiB limit during pinning,
rather than the256MiB executable limit before a later64KiB parser. Existing
bootstrap JSON remains64KiB. No new path or JSON fields are accepted, no budgets
change. Native file pins and all original scopes remain live as before.

Two artifact regressions cover repeated reads from an EOF cursor/invalid bounds,
and Unix path rebinding plus same-size content mutation: data comes from the held
object, never its replacement, while mutation fails. Windows already denies write/
delete sharing; post-read path freshness is still checked by the original scope.
The existing3 entry tests passed, including token/alias/duplicate field/limit/
hardlink refusal before any SQL. Final targeted Linux/MSVC Clippy passed. Scope
of these portable tests is data/file reads, not actual creator or worker authority.
An actual Windows CLI/direct report/normal-exit pin-release regression is next.

The preceding fa33333 Ready component gate passed613 tests on a different frozen
source. It does not certify this later fix. New native regression must bind its
own exact source/manifest/build and retain original process/Job cleanup evidence.
Future=None/query2=null/public install remains off; actual V2 owner/Ready producer,
Handoff/control/abort/closing and provider phase integration remain open.
