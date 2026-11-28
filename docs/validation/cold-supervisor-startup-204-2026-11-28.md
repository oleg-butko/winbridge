# Initial supervisor Ready budget, .204, 2026-11-28

Production Standard attempt `f170191b-07da-49c6-aa84-7c70f5ac24b3`
stopped before cutover. The original worker14292/de57 and its configuration
remained in place; no updater process remained in the native process inventory.
All942 historical task rows and9287 output rows (14065585 bytes) matched the
outside-queue baseline. New operator/diagnostic tasks are additional history.

The supervisor startup checkpoints showed spawn receipt3.023s, verified source
4.285s, opened journal7.308s, acquired owner10.005s with45ms remaining.
The last checkpoint does not prove that Ready was persisted. Parent observation
ended with `Supervisor Ready timeout`; do not describe this as the earlier
resident connection refusal or as a completed update.

The experiment doubles only initial startup without an incoming bootstrap
from10s to20s. Its matching Ready observation is22s (including the existing2s
observation tail). Explicit incoming keeper deadlines remain unchanged, as do
fresh resident confirmation, post-Ready handoff, and activation deadlines.

Review found that the crash-before-receipt test also needed to allow the new
initial lifetime. Its Ready-without-handoff branch retains its former bound;
the assertion that neither crash path starts effects or replays remains.

This patch is not yet installed in production. The installed cold worker starts
the installed updater, so putting a fixed updater only in the target ZIP does
not fix the first launch of that old installation. Delivery must respect the
installed-set verification; do not replace a single EXE or rewrite manifests.

Local checks and native verification results will be recorded before promotion.
