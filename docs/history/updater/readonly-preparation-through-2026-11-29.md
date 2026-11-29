# История readonly подготовки updater U0

Исторический снимок до сверки29 ноября2026. Утверждения о текущих версиях,
неподключённых функциях, PID и pending относятся к старым этапам.
Актуальные состояние и действия: [handoff](../../handoff.md),
[roadmap](../../roadmap.md).

# Подготовка обновления worker: U0 и первые части U1

Текущий повседневный режим — [updater-dev](../../guides/updater-development.md).
Команды полного комплекта ниже остаются специальными full-сценариями;
они не нужны после каждой правки worker/updater.

2026-10-17. [Подробный план U0–U4](../../plans/worker-self-update/README.md).
**Автоматическая установка пока не реализована.** Эти команды проверяют исходники
и собирают отдельный комплект; рабочие exe, config и journal сохраняются.
Worker может работать, desktop не требуется, UI-окна не открываются.
[U0 Windows gate](../../plans/worker-self-update/windows-preparation-gate-2026-10-17.md)
пройден: 19 native tests, output-link guard и сборка всех четырёх binaries.

## Что уже делает winbridge-update

`winbridge-update` входит в Rust workspace. После `cargo build --workspace --locked`
появляется в `target/debug`; штатный prepare script пока не устанавливает его в runtime.
В U1 добавлены [независимый журнал и проверка ZIP](../../plans/worker-self-update/durable-preparation.md).
В worker добавлена [координация исходников и остановки запусков](../../plans/worker-self-update/worker-coordination.md)
с понятным readonly блоком состояния. Она пока используется только trusted driver/tests;
внешней команды установки нет. [Source transaction](../../plans/worker-self-update/source-transaction.md)
реализована как trusted library driver и прошла [автоматический Windows gate](../../plans/worker-self-update/windows-source-transaction-gate-2026-10-17.md).
Shutdown и установка ещё не реализованы.

```powershell
# SHA берётся из проверенного пакета; путь должен быть абсолютным.
.\target\debug\winbridge-update.exe verify-source K:\path\to\incoming <MANIFEST_SHA256>
.\target\debug\winbridge-update.exe --config K:\path\to\winbridge-update.local.json plan K:\path\to\incoming <MANIFEST_SHA256>
```

Первый вызов проверяет per-file hashes/размеры и точный состав исходников.
Второй сравнивает новую поставку с текущим `src` и предыдущим
`winbridge-source-manifest.json`: показывает Add/Replace/Remove/Keep и blockers.
Локальные правки, локальное удаление, неизвестные source-файлы, case/layout conflicts
не исправляются автоматически. Links/junctions/hardlinks отклоняются.
Dirty packages не подходят для автоматического обновления.
Tauri `apps/desktop/src-tauri/gen`, Python caches и root `release` считаются
генерируемыми данными: они сохраняются и не включаются в source ownership.

Результат — JSON. Exit 0: проверка прошла/нет source blockers. Exit 2: source plan
содержит blockers, их описание в stdout. Exit 1: ошибочный config/manifest/path/hash,
структурированное сообщение в stderr. `runtimeUpdateReady: false` означает, что
перезапуск/установка не реализованы. `canApply: true` относится только к исходникам
и не разрешает shutdown или файловые изменения. Эти две команды ничего не записывают.

Config по умолчанию — `winbridge-update.local.json` рядом с exe; можно указать
абсолютный `--config`. Образец: [windows-update.config.json](../../../examples/windows-update.config.json).
В нём source/runtime roots и фактический worker config path. Существующие файлы
конфигурации не перезаписывать. Incoming — заранее распакованный локальный каталог;
проверка ZIP доступна отдельно. Source-write команды для пользователя/агента пока нет.

```powershell
.\target\debug\winbridge-update.exe verify-archive K:\path\to\source.zip <ZIP_SHA256> <MANIFEST_SHA256>
.\target\debug\winbridge-update.exe --config K:\path\to\winbridge-update.local.json journal init
.\target\debug\winbridge-update.exe --config K:\path\to\winbridge-update.local.json journal status
```

`verify-archive` проверяет SHA архива/manifest, точный состав и actual decompressed
bytes/SHA; распаковки и записи нет. Поддерживаются обычные Stored/Deflate ZIP.
`journal init` создаёт только отдельную БД `runtime\update-state\updates.sqlite`
и installation metadata; worker/config/source/exe не меняются. Повтор сохраняет ID.
Текущая updater schema 4: при наличии schema 1/2/3 init мигрирует её только при свободном
owner lock, предварительно создавая проверенную согласованную SQLite backup.
Schema 1/2/3 остаются доступными через readonly status без миграции;
source-status/source-inspect читают schema 2/3 без обновления.
`journal status [UPDATE_ID]` читает согласованный record, owner epoch и последнюю
sequence, не захватывая владение и не создавая отсутствующую БД. Это диагностика
будущего supervisor; сейчас пользователю не требуется выполнять команды вручную.
Запрос установки и внутренние FSM transitions не открыты через CLI/RPC/MCP.

Диагностика подготовленной библиотечным driver операции:

```powershell
.\target\debug\winbridge-update.exe --config K:\path\to\winbridge-update.local.json journal source-status <UPDATE_ID> 0 100
.\target\debug\winbridge-update.exe --config K:\path\to\winbridge-update.local.json journal source-inspect <UPDATE_ID> 0 100
```

Оба вызова readonly. Первый показывает план/intent/receipt; второй — совпадение
файлов с baseline/target и пути preimages/held. После сбоя повторное применение
запрещено. Даже совпавший target без квитанции не означает успешное обновление.
Не удалять staging и не снимать worker startup guard автоматически.

[Supervisor](../../plans/worker-self-update/supervisor.md) имеет отдельный diagnostic CLI:

```powershell
.\target\debug\winbridge-update.exe --config K:\path\to\winbridge-update.local.json journal supervisor-status <UPDATE_ID_OR_LAUNCH_ID>
```

Он показывает согласованный parent/launch snapshot, epoch и отдельное наблюдение
процесса. Active supervisor означает владение инфраструктурой; source/install в этом
блоке отключены. Запрос запуска через worker/CLI/MCP ещё не подключён, вручную
вызывать внутренний supervisor mode не требуется.
[Native gate](../../plans/worker-self-update/windows-supervisor-gate-2026-10-17.md):
76 tests и полный candidate build прошли; installed runtime не обновлялся.

### Диагностика compiler attempt

Trusted [compiler driver](../../plans/worker-self-update/compiler-driver.md) сохраняет
intent, PID/Job, output и cleanup отдельно от worker journal. Public build/update
команда пока не включена. Saved phase не означает живой процесс или готовность
установки; readonly inspection показывает их отдельно и не делает replay:

```powershell
.\target\debug\winbridge-update.exe --config K:\path\to\winbridge-update.local.json journal build-status <UPDATE_ID_OR_ATTEMPT_ID>
```

`attemptId` — ID попытки процесса, `buildId` в BuildIdentity — версия бинарника.
Не удаляйте guard/journals и не повторяйте compiler после Running/Indeterminate.
Координированный abort/release и автоматический supervisor driver ещё в работе.

## Сборка кандидата без остановки worker

```powershell
.\scripts\build-windows-update.ps1 `
  -SourceDirectory K:\_proj-26\winbridge\src `
  -ManifestSha256 <MANIFEST_SHA256> `
  -StagingDirectory K:\_proj-26\winbridge\runtime\update\<NEW_UPDATE_ID> `
  -VerifierExecutable K:\path\to\verified\winbridge-update.exe
```

Нужны установленный проверенный verifier и clean source manifest. Путь staging
должен быть новым, вне `src`. Скрипт измеряет свободное место, проверяет source,
собирает Rust workspace с bundled SQLite и desktop с `custom-protocol`. При
наличии verified built UI он переиспользуется; иначе выполняются npm ci/build:ui.
Основной build cache остаётся в `src/target`, desktop cache — в его обычном target.
После сборки source проверяется ещё раз, actual worker identity сверяется с manifest.

В staging создаются четыре exe в `payload`, логи и `candidate-report.json`:
`status: built` подтверждает сборку и hashes; `candidateVerified: false` означает,
что health/contract gate будущего installed runtime ещё не выполнялся.
`runtimeApplied: false` подтверждает отсутствие установки. Ошибка останавливает
сценарий, имеющиеся файлы staging сохраняются для диагностики.

Это отдельный build-only сценарий. `prepare-windows-snapshot.ps1 -PrepareOnly`
по-прежнему может копировать binaries в runtime и не является его заменой.

## Автоматическая проверка разработчиком

`scripts/test-update-stage.ps1` проверяет create-only staging и неизменность
тестового runtime на PowerShell. Rust tests проверяют CLI, ownership/path guards
и Update FSM. `scripts/validate-workflow-native.py --update-preparation-only`
запускает native tests журнала/ZIP/source transaction/FSM, проверку actual source ZIP и полную сборку кандидата через работающий worker в отдельном
каталоге зарегистрированного fixture-проекта; installed source/runtime не меняются.
Нужен clean source ZIP с built UI и явные ссылки на прежние exe:
`--update-reference-worker <schema-14 worker>` и
`--update-reference-updater <schema-3 updater> --update-reference-updater-sha256 <SHA>`.
Они копируются в тестовый каталог и используются только с новой тестовой БД
для проверки отказа старой версии. Путь/hash updater берутся из проверенного
предыдущего candidate report. Это не самообновление; production shutdown и
замена файлов появятся после U1–U3 gates и первоначального bootstrap.

Для повтора developer gate есть `--update-preparation-reuse-run <run ID>`:
проверяются checksums прежнего отчёта и terminal task с успешными native groups,
затем переиспользуются только native-test/Rust/desktop compiler caches под exclusive leases.
Source, test state, staging и итоговый отчёт всегда новые. Default build script
по-прежнему использует caches в постоянном `src`; test-only
`ValidationCacheDirectory` не меняет расположение installed runtime.


### Подготовка исходников через internal supervisor v2

[Source actor](../../plans/worker-self-update/source-actor.md) умеет связать pinned ZIP,
worker source grant и применение исходников. Config schema 2 содержит
sourcePackagesDirectory ([пример](../../../examples/windows-update.config.json)).
Обычный запуск worker/CLI/MCP пока не включает эту функцию. Schema 1 продолжает
обслуживать прежние readonly/source-control сценарии; переписывать установленный
config перед bootstrap не требуется.

View показывает сохранённые parent/source/build phases, file receipts, время,
состояние driver и ошибку отдельно. Preparing/Building не означают установленное
обновление. При source failure сохраняются journals/preimages/worker guard;
повтор того же запроса не продолжает файловые действия. Coordinated abort/release,
compiler orchestration и runtime install — следующие шаги.


### Версия файлов candidate

В новой версии `winbridge-update --build-info` и `winbridge-fixture --build-info`
выводят тот же BuildIdentity JSON, что worker/desktop. Запрос не читает local config,
не создаёт journal и не выполняет fixture. Это позволяет будущему artifact verifier
сравнить source commit/manifest/build ID до установки. Сам запрос не проверяет
полный binary set и не подтверждает работу нового worker.

Два новых readonly CLI checks и прежние preflight/coordination checks прошли на
Debian; Windows cross-check/Clippy прошёл. Native checks входят в следующий rollup.
