# Directory sharing review: completed proof

2026-11-13/.205: **исправление Windows directory sharing завершено и проверено**.
Metadata-only handles не блокировали rename/delete. Общий Rust directory pin и
оба C# helper теперь используют FILE_LIST_DIRECTORY|FILE_READ_ATTRIBUTES с
запретом DELETE sharing. Исправлены ancestor/runtime/state/backup pins, архиватор
тестового runtime и compiler source mirror. Результат подтверждён реальными
Windows rename/DELETE проверками; child writes/listing остаются доступны.

SDK26 source5a5c6e4: full Linux1333/18ignored/140groups + contracts/TS/UI,
MSVC all-target Clippy; full Windows31 files twice, report8bb0114b.
Archive935c963: native15 checks passed; compiler87468cd: native3 checks passed.
Combined87468cd: fresh Windows full31 files twice, report228ff995; same709 Rust
inputs as the Linux-validated source. Public install remains disabled.

**Main33 SDK26 passed**: task7d33f6c4-7f05-43ff-bc2b-469fb31b6dcf,
run20261113-202021-691f3af0, fixed runtime-test-205, A87468cd/B935c963/C5a5c6e4.
Both real5/5 replacements, Ready/StateOwned, actual controller connections,
lifetime/finalization/keeper, second-generation bootstrap and queue conservation
passed.144 report files verified twice;102 graph,15 original-session,10 marker
and7 desktop-publication negative audits passed. ReportSHA
0d52c82f47c4a1de7ff6f1d7599983dca5148ba2894adcb13fa4010c2547c113.
Four original Jobs retired;10-entry runtime archive retained, planSHA6b3a7094.
Windows24572514304→17353924608 bytes; Debian7414202368→7408316416.
Ordinary worker48/gen24c3972c active0 healthy connected unchanged. Aux281877
stopped cleanly; ordinary controller3896/.205:1143 stays running. No test windows.
Old204 contexts untouched; no Windows validation directory cleanup or system /
firewall change. Genuine SDK25/26 guards unchanged, no source metadata override.

This closes the directory-sharing review fix, not the entire updater. Production
admission remains false. SDK27 GUI/desktop image exclusion/keeper/launcher work
stays on its separate branches; mandatory headless disposition and original typed
custody handoff still need implementation and genuine compatibility coverage.

The three Main33 inputs are actual code revisions with identical runtime Rust
source files and distinct genuine source/package identities. The outer A harness
contains both C# fixes. Snapshot ordering is explicit; it is not a claim of
additional runtime behavior between these revisions. Original archive policy and
compiler policy receipts remain separately pinned to935c963 and87468cd.
