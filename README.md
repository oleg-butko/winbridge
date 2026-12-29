# WinBridge

**Состояние .205, 29 декабря.** Рабочий воркер и TEST‑205 на `c6af80de`.
При обновлении обе сессии сохранились до остановки. На TEST потребовалось
продолжение наблюдения за той же попыткой.
[Результаты и проверка оператора](docs/validation/updater-heartbeat-205-2026-12-28.md#переход-с-d37cc495-на-c6af80de).

**Предыдущая поставка 29 декабря.** Рабочий воркер и TEST‑205 обновлены до
`d37cc495`. Обе сессии активны. [Результаты и два разрыва на исходном TEST](docs/validation/updater-heartbeat-205-2026-12-28.md#переход-с-71352809-на-d37cc495).

**Предыдущая поставка 28 декабря.** Обе установки на `71352809`.
Оба обновления завершились. На TEST исходный воркер дважды переподключился после Start.

**Предыдущая поставка 28 декабря.** Обе установки на `b87336e7`.
При длительной проверке update-info оба воркера сохранили соединение.
[Проверка heartbeat](docs/validation/updater-heartbeat-205-2026-12-28.md)
и [текущие версии](docs/handoff.md).

**Предыдущая поставка 28 декабря.** Обе установки перешли на `79527847`.
Медиана локального Info на рабочем воркере снизилась с 616 до 81,5 мс.
[Замеры](docs/validation/updater-timing-205-2026-12-28.md#после-установки-79527847)
и [текущие версии](docs/handoff.md).

**Предыдущая поставка 28 декабря.** Обе установки перешли на `c9cbf968`.
Оба Desktop вернулись в трей. На рабочей установке после таймаута Info
публикация готовности продолжилась без разрыва соединения.
[Замеры](docs/validation/updater-timing-205-2026-12-28.md#после-установки-c9cbf968)
и [текущие версии](docs/handoff.md).

**Предыдущая поставка 28 декабря.** TEST-205 и рабочая установка обновлены
с `fb81c366` до `15e905f9` из main. Оба Desktop вернулись в трей.
Установлены исправления выбора перед остановкой и отменой, обработки
ответа о приёме и сохранения черновиков workflow. После контрольной задачи
в рабочем журнале 5810 задач. [Проверки и точка восстановления](docs/handoff.md).

**27 декабря.** Рабочая установка и TEST-205 перешли на `fb81c366`.
[Одна команда из Debian](docs/guides/installed-updates.md#полный-цикл-рабочей-установки)
обновила рабочую версию с `46b64047`, вернула Desktop в трей, сверила
историю 5703 задач и формы, проверила новую задачу и выполнила ротацию.
В журнале после проверки 5704 задачи.
После перезагрузки Debian и запуска обоих контроллеров рабочий воркер
и TEST-205 подключились без вмешательства на Windows. Проверены задачи,
вывод и ответ лаунчера. [Результаты и команды запуска](docs/handoff.md).
На TEST-205 [одна команда](docs/guides/installed-updates.md#полный-цикл-test-205)
обновила 8b046179 до fb81c366, зарегистрировала преемника, проверила
новую задачу и выполнила ротацию архивов. В журнале 828 задач.
Ранее на TEST-205 один лаунчер подтвердил четыре обновления подряд
`8a3f8508 → 821d4b59 → b9362d50 → fb81c366 → 8b046179`.
Во время первого перезапущен тестовый контроллер Debian, во втором
воркер переподключился после таймаута heartbeat. В третьем сетевые задачи
получили отдельный поток. Первое подключение нового воркера сохранилось
через весь этап V6 и до контрольной задачи. В четвёртом обновлении
контроллер `b3f6fc5f` возобновил публикацию готовности через 3,1 с после
таймаута Info без разрыва сессии. Сохранены 822 задачи, вывод и черновик
Desktop. Новая задача прошла. [Подробности проверки](docs/handoff.md).
После прерывания следующей замены до активации одна
[команда восстановления](docs/guides/installed-updates.md#восстановление-через-оператор-test-205)
вернула TEST-воркер на `8b046179` и фоновый Desktop. Сохранились
823 задачи и черновик. Контрольная задача прошла.
После [истечения V6](docs/guides/installed-updates.md#неподтверждённый-v6-до-финализации)
на TEST-205 команда `update` автоматически вернула исходную версию,
825 задач и формы. Проверка прошла на тестовом кандидате с окном V1.
В следующей проверке после аварии supervisor при частичной замене
оператор автоматически восстановил 826 задач и черновик. Контрольная
задача прошла, в журнале 827 задач.
В тестовом апдейтере доступны отдельные кнопки
[копирования ошибки и команды](docs/guides/installed-updates.md#значок-desktop-после-обновления).
В более ранней попытке после отказа создания worker оператор
автоматически вернул исходную версию и фоновый Desktop.
[Условия восстановления TEST-205](docs/guides/installed-updates.md#восстановление-test-205-при-отказе-создания-worker).
В работе и на TEST-205 прошли два последовательных штатных обновления
с открытым Desktop, сохранением форм и проверкой истории. На TEST-205
отдельно подтверждено восстановление после ошибки компиляции до Save/Exit
и проверена отмена после отказа Desktop сохранить настройки.
Для оператора действует
предел 10 минут без прогресса. [Текущий план](docs/roadmap.md#автономное-самообновление)
и [квитанции](docs/handoff.md).
[Что мешало завершить два обновления подряд](docs/guides/installed-updates.md#два-последовательных-обновления).

**Предыдущий этап, 7 декабря.** Штатное обновление `d190db41 → 024ffbeb`
завершилось без ручных команд на Windows. Worker подключился к controller,
MCP и новая задача прошли, сохранены 1 405 прежних задач и их вывод.
На TEST-204 подтверждён переход `b9b30ef7 → c6e5dfe7` с сохранением истории
и точки отката. В двух TEST-прогонах этап замены файлов сократился
со 126,3 до 103,5 секунды. Попытка рабочего Save/Exit остановилась на
резервировании Desktop до замены файлов. На TEST-205 правка бюджета прошла
Windows full и штатный GUI-переход с независимым launcher. На этом этапе worker
`024ffbeb` подключался к .205.
[Квитанции и текущий статус](docs/handoff.md).

**Подтверждённые этапы до этого перехода, 5 декабря:** на .203 прошёл сетевой TEST Standard Save/Exit
`26db774d → 6f1d31aa` с восстановлением форм и сохранением истории.
Отдельно подтверждено восстановление после потери Reserve ACK.
Рабочая установка .203 обновлена через launcher `62c27d27 → 26db774d`.
Сохранены 1 142 записи задач и весь их вывод. Новый Debian controller подключён
на 1143, рабочие MCP Inspect/Observe и контрольная задача прошли.
Full Main33 подтвердил два последовательных тестовых обновления и сохранение истории.
Standard rollback через оператор и launcher принят в main; последний Windows
component full завершён: 42 команды прошли, установка не менялась.
[Актуальное состояние и следующие шаги](docs/handoff.md),
[подробный итог](docs/validation/updater-progress-204-2026-11-29.md).

**Основная ветка — main.** Multi-controller слит после [ревью](docs/analysis/multi-controller-merge-review-2026-10-27.md).
Реализованы
[прямые сессии до четырёх Debian controller к одному worker](docs/plans/multi-controller-runtime.md).
Историческая поставка worker0.2.0 установлена пользователем; [оба Debian одновременно подключены при её проверке](docs/releases/controller-0.2.0-debian204-2026-10-27.md).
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
Desktop. Ранее при обновлении рабочей установки подтвердили сохранность задач
и вывода, выполнение новой задачи и запуск Desktop в трее с `--background`
и выключенным звуком. Для текущего кандидата действуют проверки из roadmap.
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
examples/           Образцы действующих контрактов/config
scripts/            Проверки подготовки проекта
tests/fixtures/     Локальные fixtures для проверок
docs/               Архитектура, UX, roadmap, ADR и handoff
```

`transport` и `platform` входят в workspace. Desktop — отдельный package в `apps/desktop/src-tauri` со своим lockfile, чтобы workspace проверки не требовали GUI SDK. Worker владеет journal/queue/processes; runner, workspace-sync и log-reader реализованы отдельными modules. Core и protocol не зависят от Tauri, конкретной VM или соседнего Netwatch repository.

## Проверка и запуск

Релиз worker0.2.0 добавил до четырёх controller к одному worker;
[исходный ручной пакет](docs/releases/worker-0.2.0.md) и
[релиз0.1.1](docs/releases/worker-0.1.1.md) описывают исторические поставки.
Версия0.2.0 сама по себе не определяет source build, journal schema или готовность
updater: фактические production/TEST builds находятся в [handoff](docs/handoff.md).

Для разработки updater по умолчанию:

```bash
python3 scripts/check-updater.py
```

Он использует updater-dev, без desktop/frontend/Windows controller.
[Профили, Windows runner и обязательный full](docs/guides/updater-development.md).
Standard updater и typed agent/MCP Inspect/Start/Observe реализованы в main;
подтверждены headless TEST5a→26 на .204 и сетевой Standard Save/Exit на .203.
Подготовка следующей поставки описана в handoff.
[Оператор из Debian](docs/guides/installed-update-operator.md),
[команды и восстановление](docs/guides/installed-updates.md),
[следующие этапы](docs/roadmap.md).

### После перезагрузки Windows на .205

Если рабочий worker и внешний launcher остановлены, запустите каждую
команду отдельно через Win+R. Оставьте оба окна открытыми.

```text
conhost.exe cmd.exe /d /k K:\_proj-26\winbridge\runtime\winbridge-worker.exe --config K:\_proj-26\winbridge\runtime\winbridge-worker.local.json serve
```

```text
conhost.exe cmd.exe /d /k K:\_proj-26\winbridge\.winbridge\updater\staging\launcher-205-8b046179\winbridge-test-launcher.exe --slot 205 serve
```

Каталог staging с этой сборкой launcher нужно сохранить.
Параметр `--slot 205` выбирает слот. Эти команды не запускают Desktop,
тестовый worker или клиент launcher-control. Перед повторным использованием
TEST после перезагрузки проверьте предыдущую квитанцию и владельца по
[handoff](docs/handoff.md).

### Первая установка или явная ручная подготовка

Следующие команды относятся к исходной установке/осознанной ручной подготовке.
Для обычного обновления существующей установки сначала использовать оператор
или уже запущенный внешний launcher, с проверкой текущего состояния и пакета.

**При ручной подготовке на Windows:** закрыть desktop, остановить прежний worker
через Ctrl+C и из папки исходников выполнить `.\scripts\prepare-windows-snapshot.ps1`.
Сценарий соберёт и обновит постоянный runtime, сохранит настройки/журнал и запустит
worker/desktop. `test-windows-workflow.ps1` предназначен для автоматических тестов;
[назначение сценариев и параметры](docs/validation/windows-workflow-validation.md).

После перезапуска Debian controller нужно снова запустить. Для .205
используйте [две проверенные копии и команды](docs/handoff.md) для 1143 и 1144.
Рабочий image/config
нужно брать из текущего handoff и проверять его identity; он может находиться в
закреплённом controller-runtime-updates, отдельно от изменяемого target. Для
обычного dev setup со своей snapshot-конфигурацией пример команды в Debian:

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
