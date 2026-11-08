# Retire the original attempt when migration succeeded before admission

2026-11-08/.204. Open implementation requirement, no completed recovery claim.
Future=None/query2=null/install off. This is ordinary remaining code work, not
an external blocker. Original goal includes all provider phases/native mixed
workflow; do not replace that goal with this component.

The genuine SDK25 parent5→26 migration/admission7/abort/reentry8 component passed.
First admission takes10.994s with a trivial fixture scope callback; real native
scope checks additionally revalidate actual pins and must retain the20s original
startup budget. A deadline/scope/IO failure can occur after migration advanced
owner5→6 or after claim7, BEFORE a new admission root is acknowledged/created.
Current FreshBridgeAdmission retains open_failure/lease or journal/owner and
refuses NoSqlAttempt closing whenever SQL was attempted. Its SQL closing only
supports a known admission with completed before-source abort. Thus this branch
safely holds resources but cannot yet finish normal cleanup/reentry. Do not
advertise V2 or treat retention alone as complete updater recovery.

Relevant code: journal/migrating_owner.rs captures expected post-migration stamp
only in a local variable before after_migration; the acknowledged claim tuple
also remains local before owner_claimed callback. Failure box currently retains
error/journal/database pin/OS lock/possible backup, not a typed expected own-write
receipt. Failure inside open_under_lock can occur before UpdateJournal is moved
into that box, so connection lifetime and uncertain migration COMMIT need an
explicit audit too. Native abort/cleanup::original_closing_subject refuses any
open_failure and every attempted-SQL/no-admission case.

Implement and test one original retained operation with explicit phase/expected
own migration/claim receipts captured BEFORE COMMIT or later fallible checks.
Observe unknown outcomes through that SAME scope/lease/expected receipt; never
adopt an arbitrary current DB owner, reopen migration or claim a replacement.
Keep the writer across uncertain COMMIT where possible; any read-only resolution
of a closed writer must still use the unbroken original lease/pin/expected
operation, not a cold row constructor. Foreign current6 is still a refusal.
Capture exact current6 or7 only if this original attempt actually established
it, distinguish unchanged known owner, and verify no new admission/root/effects.
If admission COMMIT may exist, observe it first and use its existing SQL abort
path; do not report no-row from an unknown outcome.

Only after exact verification and direct actual original-keeper report/ACK retire
the SAME writer/database pin/OS lease/all native input pins in order and observe
normal original child exit0. Failed close/report/ACK retains original resources.
Historical parent5/schema25 remains immutable. Keeper25 never opens future26 DB.
No-row recovery must not invent a post-deadline admission/root just to reuse the
existing abort type. V1 wire/NoSqlAttempt meanings stay frozen. Use an explicitly
versioned V2 closing/current-owner representation for genuine migration/claim
without admission; preserve the last genuine SQL receipt across later no-SQL
attempts. Typed native proof comes from the actual scope, never from a saved row.

Cover failure before open, before migration, real migration with scope expiry,
claim known/lost return, admission issued/not issued/unknown, foreign same-epoch
owner replacement, failed SQL close, lost direct report ACK and normal exit.
Use the complete genuine SDK25 prefix5 for a native SQL component, distinct from
live original-peer proof. Keep the old genuine cold6 refusal fixture immutable.
Then connect the sealed V1/V2 retained owner actor, SAME early V2 abort receiver/
latch/nonce, actual current-owner SQL entry, Ready producer, typed Handoff/control/
abort/closing and all effectful provider families with actual cleanup. Current
forward action enum implements RuntimeBaseline only. Run genuine mixed native
U2–U4 before discovery/install enablement; no guard or startup-budget relaxation.
