# Main33 с original session: native результат

2026-11-06/.205. Task `40460000-7916-4523-aea2-bd4c4b60ebd9`,
run `20261106-091547-06e99520`, succeeded0. Clean base15fef76, worker19/updater25,
explicit full, original6s/20s/240s budgets. Это same-SDK workflow; schema26 здесь нет.

Frozen A `fd0af5cb893e0f42fbfb6c0ce72d80c22a2416cc`,
B `2281a63574f2c1313a99cf6502a350813e67f99b`,
C `ddc4c3c8904b2c610a81a6d1465bf06e3351e284`.
Manifest SHA A `c0f29b71351ffcdd62a76e18889aac57135dce81a95ee94488cebcc04bce13d8`,
B `93ecd6344383df08882ac89c1515051539c43b0719a6ae2f5dd602f51ecb07a1`,
C `5fba39340079776327d7e572f52af9519f03c1369cb59fafa09ab352d2f1f3e9`.

Оба actual workflow/Active/keepers, следующий source-C helper, actual connections,
history/queue/sentinel и original exit прошли. W1 Ready66.411s/StateOwned83.012s;
W2 Ready69.735s/StateOwned89.189s. Actual original session capture/checkpoint
выполнены при SQLITE_BUSY/LOCKED у отдельного updater reader. Duplicate capture
и Windows config writes отклонены; reader lock снят до legacy admission.

Независимый observer bc59de9/clean:143 files twice,102 основных negative audits,
10 marker negatives и15 original-session mutations. `originalSessionProved=true`,
`futureSchemaProved=false`. Report SHA
`919cb02b6ecc79f46ca9a52646f030fee497d00770b7ede9dd5306a1b547fc14`, proof SHA
`7f15f52eca75450b65a019e936a2bc432693d88a230e0ed0add51b47ccf8f94e`.

Original owned exits и leases известны; archive10, plan SHA
`a91d34e00ebd37ec1c4e65eb32a745138ed90258dee60379bd7f7e6be674a0f6`.
Archive: `K:\_proj-26\winbridge\workspaces\snapshot-fixture\workflow-validation\retained-main33-204-20261106-091547-06e99520\shutdown-main-cases\runtime-archive-ae966803-7389-4bd2-8eb0-e0261cf454d8`.
Windows64,908,955,648→62,911,578,112 bytes free. Installed worker0.2.0/source48c834c,
generation47d2d8e3 unchanged/idle0/errors=null. Fixture controller65662 exited0.
Оставлен normal worker и controller8403/.205:1143; окон/desktop для теста не нужно.

Context `.winbridge/update-preparation/main33-204-20261106-091547-06e99520`,
log `.winbridge/main33-original-session-205-2026-11-06/run-observer.log`,
shared reports `WinBridge/workflow-validation/20261106-091547-06e99520`.
Далее [fresh admission/migration](../plans/worker-self-update/fresh-admission-2026-11-06.md),
flat Ready/Handoff/control и genuine mixed-SDK workflow; U2–U4/public install открыты.
