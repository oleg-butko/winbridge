# Desktop exit: durable outbox, schema27 и исходное владение

2026-11-12/.205. Отдельная ветка feat/updater-desktop-exit-205 из6388cfa.
Это UNVALIDATED WIP, не готовая функция. Model добавлен в apps/update/src/
desktop_exit.rs; migration/schema27/SQL methods/parent route/GUI dispatch/physical
exit/gates/launcher ещё отсутствуют. Текущая schema по-прежнему26.
PrepareExitContract=null. Никакой runtime/worker config не устанавливался.

Выбранная модель: separate per-update ledger revision, root держится на exact
CandidateVerified revision. Prepared →SaveIssued →[SaveUncertain] →Saved →
ExitIssued →[ExitUncertain] →Exited. Отмена только Prepared; после checked Saved,
но до ExitIssued допустим Abandoned (сохранено, разрешение выхода не выдавалось).
Missing/virtual state file не saved proof: требуется flushed materialized file
identity/bytes/hash и original store freeze. Два single-use permits создаются
только fresh commits; cold rows/duplicate ACK не создают новые dispatch permits.

Нужно реализовать schema27 с additive immutable intent/current/history tables,
consistent VACUUM migration backup и original opening SQL-history exact projection
26→27,25→26→27. Не обходить SDK25 no-SQL foundation/ownership guards. Пока ledger
pending, блокировать unrelated root transitions; Exited требует original held
process/file/launch guards, не только JSON. Cancelled/Abandoned допускают abort,
но не drain/install. Pending unknown outcome не отменять молча и не повторять.
Root fail/abort during uncertain exit требует явного состояния/manual gate.

Дальше: SQL methods +strict replay reader/tests, затем original supervisor route,
соединение broker с intent, UI save/freeze/receipt/exit и physical guard вcutover.
Требуются full и связанные native migration/compatibility/GUI/Main integration;
updater-dev не подменяет их. Main33 schema26 guards не расширять молча.

Parallel predecessor native broker taskb6bcdf47/source290f9bc FAILED: both new
native cases reached assertions, then failed Fixture::stop None supervisor cleanup.
Исправление отдельно в control branch; pending original run не перезапускается.
После его commit надо cherry-pick точный cleanup fix сюда перед native validation.
