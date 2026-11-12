# Cargo сохранял stale Git identity после коммита

2026-11-12/.205. Исправление изолировано в fix/build-identity-git-watch-205.
Ошибка обнаружена во время SDK27 full: actual compiled schema27, но descriptor
ещё cached a4a4cff/dirty=true после00c73e1. Runtime/config не менялись.

Build script следил за bytes исходников, но не Git metadata. Если сначала
собрать dirty source, а затем закоммитить те же bytes, Cargo не перезапускал
script: executable оставался с прежним commit/dirty/buildId. Это P2 ошибка
provenance, не подтверждение неправильной schema или запуска другого runtime.

Fix добавляет watch own HEAD/index, shared refs/packed-refs и .git pointer
worktree. Отсутствующие paths не регистрируются: иначе Cargo становится dirty
на каждом вызове. Existing refs directories обнаруживают создание/удаление loose
refs при pack-refs. Imported generation не наследует Git parent: require own
checkout сохранён; manifest branch source-identity contract не менялся.

Проверки: existing Git identity/hidden-index tests + новый private/shared paths
case passed, all-target build-identity Clippy-Dwarnings и fmt passed.
Actual Cargo regression scripts/test-build-identity-cargo.py создаёт owned Git
repo/worktree и минимальный probe с ACTUAL build.rs. Baseline00c73e1 воспроизвёл
stale identity после commit тех же bytes. Fixed script перешёл oldCommit/dirty=true
→newCommit/dirty=false/newBuildId; docs-only commit и pack-refs сохранили exact
code identity. Прямой Cargo, offline/locked, один common target, без runtime,
сети или системной настройки. Debian6,843,826,176→6,833,082,368 bytes.
Report здесь .winbridge/git-identity-205-20261112/cargo-regression/report.json.
Он не подменяет full updater/native/GUI/compatibility validation.

Fix можно переносить в main независимо от schema27/outbox: production diff
только crates/build-identity/build.rs; новый Python сценарий диагностический.
После переноса сверить actual compiled descriptor нового checkout. Остальные
изменения экспериментальной SDK27 ветки в main этим не переносятся.


## Отдельный общий protocol cache после перехода main→SDK27

Второй full d3ce932 остановился на build/E0432 за1.132s: transport source
импортирует DesktopSessionHello/Reply, которые есть в текущем protocol source,
но Cargo выбрал cached main26 artifact. WINBRIDGE_BUILD_WORKSPACE уже был exact
SDK27 path; env до этого обрабатывали только external runtime build scripts.
Добавлен такой же явный env/source watch в protocol — общую зависимость runtime
crates. Это не изменение DTO/протокола или обход missing contract. Новый marker
должен инвалидировать зависимые artifacts при смене checkout с общим target;
проверить actual main26→SDK27 compile/query на SAME target после переноса.
Исходные schema/Main33/authority guards не меняются.
