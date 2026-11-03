# Разработка апдейтера: updater-dev и full

2026-11-03. Основной режим разработки апдейтера — **updater-dev**.
Он собирает worker, updater и `winbridge-fixture`, затем запускает проверки
апдейтера и его связи с worker. Общие Rust-библиотеки Cargo собирает по необходимости.
Desktop/Tauri, frontend и Windows controller в этом режиме не собираются.
Установленные worker, desktop, конфигурация и журналы не обновляются.

## Повседневный запуск

Из корня репозитория в Debian:

```bash
python3 scripts/check-updater.py
```

Режим по умолчанию можно указать явно: `--mode updater-dev`.
Просмотр выбранных команд без исполнения и создания каталогов:

```bash
python3 scripts/check-updater.py --dry-run
```

Профиль включает:

- сборку binaries пакетов `winbridge-worker` и `winbridge-update`, включая fixture;
- unit-тесты updater;
- worker unit-тесты `update_control::tests`;
- integration-тест `update_runtime_startup` (отказ до открытия worker journal при
  неверных runtime/guard данных).

Результаты, команды, exit codes и время сохраняются в новом каталоге
`.winbridge/updater-dev/…`. Ноль выбранных тестов считается ошибкой.
Полный набор updater остаётся: этот режим убирает лишние компоненты, но не обещает
мгновенного исполнения SQL/filesystem/process тестов. Дополнительные проверки
выбирать по изменяемой функции: например, custody/keeper/Job требуют соответствующего
нативного lifetime-сценария, даже если обычный updater-dev прошёл.

## Проверка на Windows

Нужен только установленный подключённый worker. Desktop запускать не нужно.
Этот профиль не открывает UI, не создаёт сетевых test listeners и не меняет firewall.
Сборка и тесты идут на локальном диске Windows, кэши — в
`K:\_proj-26\winbridge\cache\validation-v1`. Leases и проверки исходников сохраняются.

Сначала экспортировать **чистый** снимок. Built UI для updater-dev не требуется:

```bash
python3 scripts/export-source.py --output-directory /mnt/hgfs/shared/WinBridge/updater-dev/sources
python3 scripts/check-updater.py --platform windows --source-archive /mnt/hgfs/shared/WinBridge/updater-dev/sources/ИМЯ_АРХИВА.zip
```

Экспорт помечает незакоммиченный код dirty; Windows runner откажет такому снимку.
Локальные проверки Debian работают и с незакоммиченными изменениями.
Source archive должен содержать текущие runner/profile files; старый снимок не
получает новые настройки молча. Во время работы показываются выбранный режим,
Cargo argv и этапы. Итоговый отчёт фиксирует mode, компоненты и фактически
выполненные команды; `endToEndUpdateValidated` остаётся false.

Windows-задача принимается один раз; её request/context/receipt сохраняются до
наблюдения результата. После разрыва сессии использовать напечатанный путь:

```bash
python3 scripts/check-updater.py --observe .winbridge/updater-dev/RUN/accepted-run-info.json
```

Если ACK неизвестен и `accepted-run-info.json` отсутствует, сначала согласовать
сохранённый request с журналом задач. Повторно отправлять запуск вслепую нельзя.
После terminal результата оставить обычный worker работать; окон закрывать не нужно.
Старые validation directories и runtime этим режимом не очищаются.

## Ограничения updater-dev

Успех означает только прохождение перечисленных проверок на выбранной платформе.
Он **не подтверждает**:

- сборку/совместимость desktop, frontend и Windows controller;
- все workspace/integration tests и игнорируемые native-сценарии;
- TCP/firewall/reconnect и несколько реальных controller;
- полный пакет из четырёх EXE, его activation, rollback/recovery и два обновления
  подряд в Main33;
- установку новой версии в рабочий runtime.

Отсутствие обновления desktop здесь не означает поддержку частичного обновления
установленного комплекта. Полный updater по-прежнему требует worker, fixture,
desktop и updater одного снимка с проверенными hashes/identities. Подмешивать
старый desktop в новый комплект или ослаблять эту проверку не допускается.

## Когда выбирать full

Перейти на full и связанные интеграционные сценарии необходимо:

1. Перед выпуском/ручной установкой нового комплекта и заявлением о готовности
   сквозного обновления.
2. При изменении protocol/DTO, IPC/WebSocket, общих контрактов и совместимости версий.
3. При изменении состава/формата пакета, artifact identity, путей runtime,
   installation manifest, config/journal schema и правил миграции/recovery.
4. При изменении UI/desktop/controller либо их взаимодействия с worker.
5. На завершении вертикального этапа updater (передача Job/custody, Active,
   commit/release, следующее обновление), а не только в самом конце разработки.
6. Если дефект воспроизводится за пределами набора updater-dev.

Локальная расширенная проверка:

```bash
python3 scripts/check-updater.py --mode full
```

Она собирает workspace, запускает workspace-тесты и проверки UI/контрактов.
Для npm-команд нужны установленные зависимости и Node из принятой конфигурации.

На Windows требуется снимок с built UI:

```bash
npm run build:ui
python3 scripts/export-source.py --include-built-ui --output-directory /mnt/hgfs/shared/WinBridge/updater-dev/sources
python3 scripts/check-updater.py --mode full --platform windows --source-archive /mnt/hgfs/shared/WinBridge/updater-dev/sources/ИМЯ_АРХИВА.zip
```

Windows full собирает весь workspace и desktop, проверяет EXE identities,
запускает перечисленные backend-тесты и проверяет линковку worker harness.
Произвольные сетевые Cargo test binaries не запускаются: для таких сценариев
нужны объявленные стабильные EXE slots и подтверждённые соединения.

**Даже этот full build/check не запускает Main33 автоматически.** Сквозной
сценарий требует отдельных A/B/C snapshots, собственного runtime slot, controller
и проверки полного отчёта. Актуальные `run-update-*-main-native.py`, health actor
и support actor требуют явный `--mode full`; без него отказывают до запуска.
Например, к прежней команде Main33 нужно добавить `--mode full`, сохранив остальные
параметры и pins. Низкоуровневый `build-windows-update.ps1` остаётся сборщиком
полного пакета; использовать его вместо повседневного runner не следует.

Завершение full build/check и завершение полного интеграционного обновления —
разные результаты. Готовность установки подтверждается последним сценарием.
