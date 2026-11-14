# Desktop loader exclusion: отдельный Windows component gate

2026-11-12, .205. Код остаётся в экспериментальной
`feat/updater-desktop-gate-205`, `/home/user1/winbridge-desktop-gate-205`;
main содержит только эту сводку. Actual updater save/exit/replacement не завершён.

Cooperating shared presence/exclusive lease не запрещает Windows загрузить EXE
до входа в main. Поэтому проверен отдельный read-sharing guard одного exact PE:
ожидаемые file ID/size/SHA256 проверяются через удерживаемый handle с
FILE_SHARE_DELETE. Новый READ/loader open запрещён, rename того же файла разрешён.
Проверка имени под guard использует только FILE_READ_ATTRIBUTES и сверяет identity.
Guard не удостоверяет уже существующие mappings/process exit и не выдаёт authority.

## Native evidence

Owned disposable probe task0108ec1e-efe9-44d6-afb6-792600576ef5,
casee5005fd5-fc82-4c0d-941e-a0336ddaa789, source451e490, succeeded0:
CreateProcess pattern true/false/false/true, codes0/32/32/0, rename identity та же.
Созданные процессы suspended, ResumeThread не вызывался. Оба original processes
и Jobs завершены;3 report files twice, SHA
f8c7259617718f28667b2315d81631c2e7ab42286db667ac6986598c348c646b.
Предыдущие две диагностические попытки отказали ДО CreateProcess (Cargo hardlink/
изменяемый cache hash); attempts=[] проверено, reports не удалены. Успешная проба
использовала frozen artifact-query/fixture.exe sourcece295a6, не mutable cache.

Rust adapter `crates/platform/src/desktop_image_gate.rs`, source204c607,
clean archive `WinBridge/sources/desktop-image-gate-205-2026-11-12/`
`winbridge-20261112T163915Z-204c607-2076f229.zip`, SHA
4b9ed020cceaadcc308ff76f1c1f8e672c5aac70a555a2dc4755c5a732806a25,
manifest a1e889f26633d32ccbbcb1f5b5777c2025bedf9123785efc9efe70cefba5cf7b.
MSVC platform all-target Clippy и fmt passed,17 Python selection/reader tests
прошли позже вместе с profile для следующего desktop source; frozen204 profile
проверялся своим original составом.

Official `check-updater.py --mode full --platform windows`: task
f79a1b65-a9f7-4321-a46f-36bab1d4e181, run20261112-164623-d3da334a,
terminal succeeded0. Exact frozen selectors и31 report files проверены дважды;
report SHA13b118ac90cdf8a98d51b73147a7b802e2ac335d5c08d08800dc3cbdbc0c86a0.
586 updater/20 journal/5 lease/3 image/34 control/8 abort/3 opening/4 startup/
6 bootstrap/3 fixture cases passed;35+7 deliberate ignored. Desktop build и
4 role image/source/manifest identities проверены. Windows available
31,326,683,136→30,967,726,080 bytes. Full Main33 этим не запускался.

Image tests проверяют actual loader до/после rename и drop original guard;
identity/length/hash failures освобождают handles; hardlinks и identical-byte
name rebinding отвергаются. Управляемые дети никогда не resume; каждый original
owned Job и process exit подтверждается до следующей попытки. Partial evidence
retained даже при ошибке, unknown exit не даёт новый слот/повтор.

## Продолжение

Новый frozen89e5965 подключает early lifetime lease в desktop main и in-process
freeze normal frontend save/quit, но не внешнюю updater authority. Его отдельный
full Windows02889d73/run20261112-170211-74739bff failed на initial guard acquire
code32 после original baseline retirement; native UI не отправлялся. Ни прежний
successful204 proof, ни failure89 не подменяют новый gate. Readonly inspection
4b5df213 подтвердил original retired marker/пустые logs и позже доступный same-image
read exclusion с тем же hash. Test fixc3b0336 ждёт только code32 того же image до10s,
не повторяет baseline процесс. Production acquire и updater deadlines не меняются.
Новый full3a5e31b7/run20261112-171816-3dbd7f14 выполняется, затем native UI наc3b.
Дальше — request/update/scope + actual peer/process/image, подтверждение сохранения
и original process exit, обе image guards + launch gate через replacement.
Обычные artifact read pins конфликтуют с image exclusion: нельзя пропустить
проверку, нужно использовать held-handle evidence в критическом окне. Старый
unsupported desktop требует compatibility policy. Public install остаётся off.


## Исправленный full и native UI c3b0336 закрыты

Full3a5e31b7/run20261112-171816-3dbd7f14 succeeded0,35 files twice,
4 image/5 lease/11 state/3 desktop startup и586 updater/20 journal/34 control,
прочие selected groups passed. ReportSHA
f562ff1b0fe820e7094ce4e958636cdf722fe05a2f9ee08c380289953c5dd443.
Windows free30,617,653,248→27,334,123,520. Observer55729 closed0. Same c3b archive
`winbridge-20261112T171755Z-c3b0336-71090739.zip`, SHA
fb6b07c4cc125f5010c000809b45e074fc646cda4ccccf089cf16a8722156fce,
manifest5db20b2fabbe69e88cec78a1d7dfc3578141f6046b59206d899a058475a95575.

Native UI2fab1a7b/run20261112-123756-e4c21968 (host local run ID) succeeded0,
24 files twice; SHA352c6f9ddb79b541500ac1172024e64444cd97cc8159d793bf1a175d20782659.
Initial/restart/background/duplicate/offline corruption/recovery, native windows
и existing frontend save/quit прошли.5 original captured processes retired,
cleanupErrors=[], worker survives; source48/gen24c… healthy/idle0 после gate.
Observer67018 closed0, тестовые окна закрыты. Original failed89/retained baseline
не переисполнялись и не удалены. Новые guards работают в standalone prototype,
но ещё не включены в authenticated updater request → saved receipt → actual
original old-process exit → replacement под guards → next desktop launch.

Readonly query prototype551b648 проверен отдельно на Linux и Windows parser,
его actual full Windows e04471ca/run20261112-175258-b5912126 пока выполняется.
Он не создаёт exit authority; prepareExitContract=null. Public install остаётся off.


## Query gate завершён, original desktop session ещё впереди

Source551b648 full e04471ca/run20261112-175258-b5912126 succeeded0:
39 files twice, reportSHA4b3aedd5c69a2d75713741c253f3c15f1b97221268e3f0136fe83ed9f170c04f.
Windows actual readonly query bind +7 unchanged images/invalid config traps
проверены, prepareExitContract=null. Legacy actual c3b PE probebf7af7e3 вернулnull
до нового flag/probe, process trace empty и старый artifact-query dir unchanged.
Source helper/legacy брались из verified retained artifact-query copies. Windows
free26,297,638,912 bytes. No GUI/network/install/production runtime updates.

В отдельной feat/updater-desktop-control-205 codecf877d8 добавлены OS peer client
и held process image name, новый two-process native fixture compiled. Его full
b5df7c0b/run20261112-183613-15b46a93 выполняется. Это observations, не command
permission или mapped-file hash. Current scope/owner/epoch authority нужна через
original worker broker; долговечные intent/receipt и UI request ещё не реализованы.
