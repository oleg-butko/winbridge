# WinBridge

**Апдейтер,29 ноября:** последний headless TEST переход5a→26 подтверждён,
история сохранена. Рабочая установка остаётся на source62; новый Save/Exit
и восстановление ACK ещё требуют native проверки.
[Актуальное состояние и следующие шаги](docs/handoff.md),
[подробный итог](docs/validation/updater-progress-204-2026-11-29.md).

**Основная ветка — main.** Multi-controller слит после [ревью](docs/analysis/multi-controller-merge-review-2026-10-27.md).
Реализованы
[прямые сессии до четырёх Debian controller к одному worker](docs/plans/multi-controller-runtime.md).
Worker0.2.0 установлен пользователем; [оба Debian одновременно подключены](docs/releases/controller-0.2.0-debian204-2026-10-27.md).
Обычное обновление Standard реализовано в `main` и ранее проверено на рабочей Windows-установке;
приёмка последних изменений описана в актуальном checkpoint выше.
Сетевой runtime новой функции подключён в main и проверен на Debian;
Windows gate с4 отдельными controller процессами на.204 пройден; actual deployment
.203+.204 затем подтверждён через новый readonly connections query.
Добавлены отдельная readonly диагностика всех соединений и desktop панель с
primary, ошибками и RPC counters; проверены на Debian с настоящим worker и Chromium.
Source journal schema19 сохраняет автора первоначального запроса, наследует его
в workflow children и показывает в task detail. Legacy history остаётся unknown;
Инициатор первой принятой отмены хранится отдельно, с передачей дочерним операциям.
Linux migrations17/18→19, retry/restart и UI проверены; Windows cold17→19 и
четыре controller также проверены. [Main25 на source19](docs/plans/worker-self-update/main25-after-multi-controller-2026-10-27.md)
подтверждён отдельно:140 native tests/52 files twice,24+10 negative audits.
Для агентов добавлены [три readonly CLI/MCP запроса](docs/guides/mcp.md#readonly-диагностика-нескольких-controller):
все соединения, автор операции и инициатор отмены. Сценарии с2,3 и4 controller
проверены на Linux; один общий runtime, очередь и история.

Слияние сохраняет shared startup и readonly
local-service границ updater. Добавлены [явные Main25 schema profiles](docs/plans/main25-schema-profiles-2026-10-27.md);
на момент подготовки этих profiles production worker0.1.1 оставался прежним.
Сейчас установлен0.2.0; дальнейшие native проверки updater выполняются изолированно.

Локальный проект для связи Debian VM и Windows host: выполнять команды в зарегистрированных проектах, доставлять исходники, собирать и запускать приложения, читать логи и показывать пользователю ход работы.

Название выбрано пользователем. Репозиторий отделён от Netwatch. Rust отвечает за runtime, React/Mantine — за UI, Tauri — за native WebView shell и tray. Node.js нужен для сборки UI, а не для runtime.

## Повседневная разработка апдейтера

`python3 scripts/check-updater.py` по умолчанию использует **updater-dev**:
worker, updater, fixture и связанные тесты; desktop/frontend/Windows controller
не собираются. Windows updater-dev поддерживает `--parallel-tests`: две готовые
тестовые группы выполняются одновременно после последовательной компиляции.
`--mode full` включает расширенную проверку. Полный Main33
запускается отдельно и требует явный `--mode full`.
[Команды, ограничения и условия перехода на full](docs/guides/updater-development.md).
Standard в `main` поддерживает обычное обновление через worker CLI. На Windows
проверены последовательные обновления, сохранение истории и Save/Exit открытого
Desktop. В отдельном тестовом слоте готовится сквозная проверка фонового tray.
Обычное обновление рабочей установки также подтверждено: сохранены прежние задачи
и вывод, новая задача выполнена; Desktop запускается с `--background`, звук выключен.
[Команды установки](docs/guides/installed-updates.md) и [текущая точка](docs/handoff.md).

## Что готово

- Собирающийся Rust workspace: общие DTO, core entry point и отдельные binaries controller/worker.
- Worker CLI: config validation, serve, submit/get/list/output/cancel через local IPC. Controller CLI передаёт запросы по локальному ws:// и читает результаты worker.
- Controller записывает адреса сетевой активности в JSONL с ротацией; блокировки по IP в текущей локальной разработке нет.
- Snapshot runtime: точный Git commit, verified HGFS package, durable import, общий project lease и explicit build из локального поколения. Native UI: manifest/mapping/progress/history/cancel. [Формат](docs/reference/snapshot-format.md); [Windows runtime gate пройден](docs/done/stage0-7/stage3/windows-snapshot-gate-2026-10-06.md); UI исправления приняты пользователем, этап 3 завершён.
- Workflow import/build/start/stdout readiness/log, frozen профиль и step IDs, отдельный registry приложений, byte cursor с rotation/truncation. [Описание](docs/guides/workflows.md); [автоматические Windows проверки](docs/validation/windows-workflow-validation.md), [37 native tests пройдены](docs/done/stage0-7/stage4/windows-workflow-gate-2026-10-06.md).
- SQLite task/output journal с сохранением до ACK, дедупликацией и indeterminate recovery; одна команда на project, независимые stdout/stderr и квота.
- Этап 6 завершён: [delta/local source cache](docs/guides/snapshot-delta.md), [пакетный output](docs/done/stage0-7/stage6/windows-output-gate-2026-10-10.md) и [resume больших payload](docs/done/stage0-7/stage6/windows-resume-gate-2026-10-10.md) проверены автоматически. UI хранит ограниченный Unicode tail и отрисовывает до 28 строк output; полный журнал остаётся у worker.
- Windows process adapter с suspended launch → Job Object → resume, timeout/cancel дерева; Unix development adapter проверен реальным исполнением.
- User SID + instance named pipe с явным DACL; Unix socket для локальной разработки. Tauri shell и UI adapter подключают журнал и отправку задач.
- Тесты контракта команд: Windows пути и отдельные аргументы, отклонение неизвестных режимов и полей.
- Connected UI: форма команды, recent tasks, timeline, output/exit code, cancel и независимая свежесть соединения. Browser: явно помеченная демонстрация и просмотр сохранённого отчёта worker.
- Архитектура, поэтапный roadmap, UX требования, ADR, примеры конфигурации и инструкции следующему агенту.
- Этап 5: читаемый PowerShell EncodedCommand и долговечный журнал внимания с task/workflow/application links, dedup и явным подтверждением. [Что реализовано и что дальше](docs/guides/attention.md); [tray/popup/sound](docs/guides/companion.md) прошли автоматический Windows gate.

**Этап 1 завершён 2026-10-05:** десять Windows runtime checks и пять native UI шагов подтверждены. [Доказательства](docs/done/stage0-7/stage1/windows-gate-2026-10-05.md). **Windows runtime gate этапа 2 пройден:** Debian отправляет реальные Windows команды, получает output, отменяет дерево и восстанавливает ту же task/PID после reconnect. [Отчёт](docs/done/stage0-7/stage2/windows-session-gate-2026-10-05.md); все три новых native UI наблюдения подтверждены пользователем. Этап 2 завершён 2026-10-05. Desktop сохраняет форму рядом с exe. Snapshot runtime прошёл 19 Windows checks 2026-10-06; package select/delivery form restore приняты пользователем без нового ручного gate; workflow/log tail реализованы на fixture; Named profiles, output filters, artifact catalog и отдельный Netwatch IPC probe добавлены; полный Windows Netwatch сценарий прошёл автоматически: 41 native test и desktop check, этап 4 завершён. Этап 5 начат с журнала внимания; tray/popup/sound прошли автоматический native gate; workflow/app attention прошли автоматический native gate; [история/диагностика](docs/guides/history-diagnostics.md) реализованы, [Windows gate](docs/done/stage0-7/stage5/windows-history-gate-2026-10-08.md) пройден; [MCP](docs/guides/mcp.md) прошёл автоматический Windows gate; [настройки/retention](docs/guides/settings-retention.md) прошли [Windows gate](docs/done/stage0-7/stage5/windows-settings-retention-gate-2026-10-09.md); этап 5 завершён. Browser сам команды не выполняет.

## Принятые решения

- Работа только внутри локальной пары Windows ↔ Debian VM. Команды/события через plain WebSocket `ws://`, без TLS и сертификатов.
- `/mnt/hgfs/shared` в Debian соответствует `K:\VMs\shared` на Windows. Готовые снимки доставляются через общий каталог; сборка идёт в отдельной папке Windows.
- Разрешены рецепты и произвольные команды в зарегистрированной папке проекта.
- Windows worker хранит фактические результаты и продолжает принятые задачи после разрыва соединения или закрытия UI.
- Каждая функция включает понятный UI, полный журнал действий и обработку сбоев.

## Структура

```text
apps/
  controller/       Debian coordinator; ws:// listener и CLI submit/get/cancel/watch
  worker/           Local execution authority, CLI, SQLite, fixture executable
  update/           Проверка ZIP и исходников, журнал и supervisor установленного updater
  desktop/          Tauri shell с worker IPC bridge, отдельный Cargo package
crates/
  protocol/         Общие wire DTO и версия протокола
  core/             Логика задач, policy и interfaces модулей
  transport/        Bounded local IPC/WebSocket, handshake, heartbeat и deadlines
  platform/         Process tree/Job Object и local disk adapters
modules/
  workspace-sync/   Снимки, manifest, импорт из shared папки
  runner/           Раскрытие recipe/direct и path policy; процессы у worker
  log-reader/       Чтение и tail зарегистрированных логов
  attention/        События внимания, popup, звук
ui/src/
  app/              Компоновка приложения
  features/tasks/   Task workbench
  fixtures/         Явно демонстрационные данные
examples/           Образцы будущей конфигурации
scripts/            Проверки подготовки проекта
tests/fixtures/     Локальные fixtures для следующих этапов
docs/               Архитектура, UX, roadmap, ADR и handoff
```

`transport` и `platform` входят в workspace. Desktop — отдельный package в `apps/desktop/src-tauri` со своим lockfile, чтобы workspace проверки не требовали GUI SDK. Worker владеет journal/queue/processes; runner, workspace-sync и log-reader реализованы отдельными modules. Core и protocol не зависят от Tauri, конкретной VM или соседнего Netwatch repository.

## Проверка и запуск

Windows worker **0.2.0: пакет для ручной установки готов**. Один worker подключается
к `.203` и `.204`, поддерживается до четырёх controller.
[ZIP, проверка сумм, сохранение прежнего EXE и настройка двух адресов](docs/releases/worker-0.2.0.md).
Это проверенный native image source48c834c, normal worker code equivalent main591b471;
пользователь затем установил пакет, controller.204 обновлён до0.2.0, обе связи connected.
Updater развивается отдельно.

Windows worker **0.1.1 выпущен**: снижена нагрузка CPU в простое, добавлена
диагностика версии, запуска и планировщика. [ZIP, проверки и установка](docs/releases/worker-0.1.1.md).
Сетевые тесты используют постоянный каталог `runtime-test` и ждут разрешения
файервола до 15 минут; рабочая версия устанавливается отдельно в `runtime`.

Актуальная точка updater: [bootstrap следующего координатора](docs/plans/worker-self-update/next-keeper-bootstrap-2026-10-30.md),
[keeper retirement/Main31](docs/plans/worker-self-update/keeper-runtime-2026-10-30.md)
и [план U0–U4](docs/plans/worker-self-update/README.md).
Development source worker19/updater26: [fresh migration/admission SQL](docs/plans/worker-self-update/fresh-admission-2026-11-06.md)
проверены на Windows вместе с actual SDK25 refusal. Frozen Main33 остаётся SDK25;
[original-session Main33](docs/analysis/updater-main33-original-session-205-2026-11-06.md)
также прошёл. Actual mixed-SDK bridge ещё не подключён.
Finalization/release/Active и продолжение исходного keeper
после закрытия SQLite writer подтверждены на Windows. Keeper сохраняет тот же
child/Job/readers; новый owner действительно получает OS-lock при живом worker.
Main32 подтвердил actual следующий bootstrap/Ready/Handoff и explicit Stop на
Windows. [Main33](docs/plans/worker-self-update/two-generations-native-plan-2026-11-01.md)
соединяет два изолированных цикла через native v13 с отдельным production-v19
refusal; source wiring/readers проверены, metadata-only Windows gate пройден.
[Полный Main33 подтверждён независимым аудитом](docs/analysis/updater-main33-completed-205-2026-11-05.md)
2026-11-05: два actual обновления,102 negative audits/10 marker negatives,
143 files twice. Future-SDK bridge и production admission остаются впереди.
U2–U4 не завершены.
Public install выключен; самообновление целиком ещё не готово.
Installed worker0.2.0/source48c834c и оба controller0.2.0 работают на1143;
этот source checkpoint рабочие binaries не заменяет.

**После распаковки обновления на Windows:** закрыть desktop, остановить прежний worker
через Ctrl+C и из папки исходников выполнить `.\scripts\prepare-windows-snapshot.ps1`.
Сценарий соберёт и обновит постоянный runtime, сохранит настройки/журнал и запустит
worker/desktop. `test-windows-workflow.ps1` предназначен для автоматических тестов;
[назначение сценариев и параметры](docs/validation/windows-workflow-validation.md).

После перезапуска Debian controller нужно снова запустить. Для уже подготовленной
snapshot-конфигурации команда в Debian:

```bash
./target/debug/winbridge-controller --config .winbridge/controller-snapshot.local.json serve
```

Работающий Windows worker подключится сам. Desktop нужен для просмотра состояния;
для команд агента достаточно оставить worker запущенным. Крестик desktop скрывает
окно в tray; «Завершить интерфейс» полностью закрывает companion и сохраняет формы.

```bash
cargo test --workspace --locked
cargo check --workspace --locked
cargo fmt --all -- --check
python3 scripts/test-export-source.py
cargo run -p winbridge-controller --locked -- --describe
cargo run -p winbridge-worker --locked -- --help
npm ci
npm run check:scaffold
npm run check:contracts
npm run typecheck
npm run build:ui
npm run dev:ui
```

UI dev server слушает только `127.0.0.1`; сборка в `web-dist/`. Windows сборка и проверка этапа 1: [сценарий](docs/validation/windows-validation.md). Этап 2: [локальная сессия Debian ↔ Windows](docs/validation/windows-session-validation.md). Snapshot gate завершён; новые runtime проверки: [автоматический workflow сценарий](docs/validation/windows-workflow-validation.md). Её runtime по умолчанию — постоянный `K:\_proj-26\winbridge\runtime`, задаваемый локальным runtimeDirectory; повторная подготовка сохраняет configs, форму и journal. Worker не устанавливается как service; явный `--config PATH serve` запускает его в пользовательском процессе.

Реальные проверки Unix development adapter (сначала `cargo build --workspace --locked`):

```bash
python3 scripts/validate-local.py
python3 scripts/validate-session.py
npm run test:ui
cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
```

UI integration test использует headless Chromium с sandbox и временный транспортный shim к настоящему Unix worker. Он требует `/usr/bin/chromium`, `WINBRIDGE_BROWSER` или установленный Playwright Chromium. Сам browser UI не получает command endpoint. [Скриншот реального Linux результата](docs/screenshots/local-worker-linux.png).

Пример интерфейса: [task workbench](docs/screenshots/task-workbench.png). Результаты подготовки: [validation](docs/done/stage0-7/stage0/validation.md).

В этой Debian среде при отсутствии инструментов в PATH:

```bash
export PATH=/home/user1/.nvm/versions/node/v24.19.0/bin:/home/user1/.local/bin:$PATH
```

Это установка PATH только для текущей оболочки. Для Windows использовать установленный Rust/MSVC toolchain и подходящий Node.js.

## Навигация

Для пользователя: [краткое руководство v1](docs/user-friendly-guide-v1/README.md) — готовые возможности, интерфейс и состояния, подключение проектов и MCP.

Все разделы собраны в [оглавлении документации](docs/README.md). Для продолжения разработки читать [handoff](docs/handoff.md) и [инструкции агента](AGENTS.md). Промежуточные планы, ревью и отчёты находятся в [архиве этапов 0–7](docs/done/stage0-7/README.md).

Предыдущее предложение из Netwatch перенесено в [исторический контекст](docs/context/README.md); оно не определяет текущие решения.

Этап 4: [изолированный Netwatch cycle](docs/validation/netwatch-validation.md), editable profiles/drafts рядом с desktop, результаты сборки с SHA-256/source commit, фильтрация stdout/stderr/log и build identity worker/desktop. Принятый workflow остаётся frozen в journal; редактирование или восстановление профиля не запускает команду.

Этап 5: [настройки проектов/соединения и output retention](docs/guides/settings-retention.md).
Desktop различает действующий config и сохранённый файл; изменения применяются
после ручного restart worker. Очистка только старого stdout/stderr, с preview и
защитой active/unknown/pending attention. Automatic policy включается явно;
history/dedup/snapshots/reports сохраняются. [Единый native gate](docs/done/stage0-7/stage5/windows-settings-retention-gate-2026-10-09.md)
пройден: 36 backend tests, два UI запуска, 19 artifacts; этап 5 завершён.

Этап 6: [автоматический baseline](docs/validation/performance-baseline.md) существующей
Git/ZIP/HGFS доставки, Windows import/build и output/journal. Измерения выполняются
через работающий worker; desktop и обновление installed runtime не требуются.
Baseline (59 Windows operations) и [Git batch capture](docs/done/stage0-7/stage6/performance-capture-gate-2026-10-09.md)
завершены: 13.58× ускорение capture в matched comparison, hashes прежние,
21 новая Windows операция прошла.
[Delta](docs/done/stage0-7/stage6/windows-delta-gate-2026-10-09.md), [output batching/virtualization](docs/done/stage0-7/stage6/windows-output-gate-2026-10-10.md) и [pinned chunk resume](docs/done/stage0-7/stage6/windows-resume-gate-2026-10-10.md) прошли automatic gates. Этап 6 завершён; interfaces/profiles этапа 7 также завершены.

Delta этапа 6: [формат, публикация, импорт и автоматическая проверка](docs/guides/snapshot-delta.md). Используется проверенное локальное поколение; прежние snapshots сохраняются. [Оба автоматических Windows gates пройдены](docs/done/stage0-7/stage6/windows-delta-gate-2026-10-09.md); native desktop заново не открывался.

Продолжение этапа 6: [snapshot chunk/resume](docs/guides/snapshot-resume.md) — opt-in
schema 3 с pinned блоками ZIP и явным повтором import после обрыва. [Automatic Windows gate](docs/done/stage0-7/stage6/windows-resume-gate-2026-10-10.md) пройден; существующие full/delta packages сохраняют формат.

Этап 7: [общие профили рецептов и статический runner](docs/guides/project-profiles.md).
Два проекта используют один профиль; journal/cancel/recovery остаются у worker.
Источник task и определения workflow recipes сохраняются до ACK, изменения
конфига применяются после ручного restart. [68 native Windows tests](docs/done/stage0-7/stage7/windows-profiles-gate-2026-10-10.md) прошли автоматически; первый сценарий этапа завершён.

Этап 7 завершён: [реальные Netwatch и WinBridge projects](docs/guides/project-integration.md)
с общим build profile, private IPC, managed process stop и journal recovery прошли
[automatic gate](docs/done/stage0-7/stage7/windows-projects-gate-2026-10-10.md): 59 native Rust tests,
два application cycles и 15 verified artifacts. Рабочие runtime/Netwatch не менялись.
