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

Local coherent snapshot regression passed. All13 enabled supervisor tests passed
(2 explicit helpers/native scenarios ignored), including both crash paths,
lost handoff ACK, durable uniqueness and retained ownership. Linux all-targets
Clippy with warnings denied and formatting checks passed.

Native updater-dev task `312fca06-9554-4ef9-a4b4-be5fd0c2cfed` succeeded0;
all19 selected stages passed and the frozen report was verified.
Accepted metadata: `.winbridge/updater-dev/20261128-095243-f3a7d11d/accepted-run-info.json`.
Its source is clean b524156566a7726b9e081dafea518a5d476aef92;
archive SHA6aaf02cd8a70463bf95f08f64ace32d584798287a417166c2d179ff0f2879a77,
manifest6428ff878a22a8f1f4aa531347307de8488c846e1f7af91991669d06a9b6fdb1.
No Desktop or runtime installation is part of this component check. Native Windows MSVC all-targets Clippy also passed. The timer fix is merged
into main; the production delivery path is still unproven. This passing component
suite does not confirm an installed update or full Main33.


Command elapsed sum983.121s (overlapping measurement scopes are not added).
Component build65.754s; updater-unit-tests490.705s; worker-control226.708s;
launcher build/tests53.539s plus binding34.954s. Source59→full b524 ZIP review
found exactly supervisor.rs and source-manifest changes; all frontend bytes are
unchanged. Full b524 source includes the4 verified source59 frontend assets,
manifestc3915628c5c46824dae71e1604fdd7e77de0a7c7b251cd6c0847b6855cc30139.
The native updater-dev archive uses manifest6428ff87… without UI. Do not mix the
native component proof with a claim of full Desktop component suite execution.
