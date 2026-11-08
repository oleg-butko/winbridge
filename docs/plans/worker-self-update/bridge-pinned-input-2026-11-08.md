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

## Actual Windows CLI regression PASSED

Codeaeea7ba137146cae3b6742f384ff030cad4b028d committed/pushed in main.
Clean archive winbridge-20261108T162444Z-aeea7ba-089b290f.zip,
SHAda82d1292fed7a631897abd33818f553e49fca46608225a0ef27f6b21bb9df73.
Task8755bbcc-b9e0-4d31-9371-c2344535c7ab/run20261108-162454-a7a86746
PASSED. Actual updater CLI/direct original-child report, lost ACK, normal exit0
and input pin release proved; role/Start/worker confirmation are synthetic.
No SQL/application abort/mixed session is claimed. All5 report files verified
twice;28 negative mutations passed. Report SHA
 e778baa8a4bafad5cea1a356859b811c73dcc4251c458e8c9e77112aa09517af;
proof SHA4bdbb17a5c0d25b543a6c22be9b7f399dbe950188c6e58e1ef0d480f0a94d211.
Build42.502s, native command125.011s (includes linking/test); Windows48.46→48.38GB.
Context .winbridge/update-preparation/bridge-closing-20261108-162454-a7a86746/;
observer/log .winbridge/bridge-reentry-sql-204-2026-11-08/pinned-input-native-closing.log.
Fresh installed health source48/gen47d2d8e3 unchanged/connected/idle0/errors=null.
No windows to close; leave ordinary worker/controller running. No native run active.
Next work must handle retained migration-without-admission before enabling V2;
see [recovery gap and invariants](bridge-migration-without-admission-2026-11-08.md).
