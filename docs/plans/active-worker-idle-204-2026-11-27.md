# Сравнение cold/Active CPU, .204, 27 ноября 2026

Цель: измерить residual CPU после self-update отдельно от обычного запуска,
с исправленным controller349fb7c. Production de57/14292 не менять.

Подготовлен headless TEST сценарий через внешний launcher11748:
1. Start run19 и recipe fixture, сохранить context/identity, измерить cold CPU.
2. Одна обычная Standard de57→a62 из проверенного built-UI source ZIP.
3. После commit/keeper/track-successor измерить SAME new Active process.
4. Оставить successor tracked для ревью/профилирования; не cold-restart его.

Sourcea62 full Windows прошёл; worker/update/platform Rust не отличается от de57.
Различие runtime identities позволяет выполнить настоящий update. Desktop не
запускать, production не затрагивать. Source/UI эксперимент a62 не является
предложением поставить его в production.

Package60de9a28-cd9e-46be-acbc-bd660b187eb8, stage
`.winbridge/updater/staging/active-worker-idle-20261127T105323Z`.
Run19 cold worker20180/fixture2bf98797-415b-4af0-a4e3-37585059a866 succeeded,
connection/dedup/outsideJob confirmed, cold CPU0.00/0.52% одного ядра.
Одна попытка key standard-ba38c008-13b6-4664-b817-ac750749721d,
roota7c7ac10-11c3-4a9a-a29e-2429e24a532a. НЕ повторять Start/package/update.
На этапе фиксации: prepared, checking-production-support confirmed.
Active CPU и полный цикл ещё не подтверждены.

Источник продолжения: main docs/handoff.md и
`.winbridge/review-204-2026-11-23/current-active-idle.json`.
После экспорта читать Shared `WinBridge/active-worker-idle-20261127T105323Z/result`
через ready/bytes/SHA reader. Дальнейший stop — через original launcher/run и
latest tracked update ID, только после подтверждённого исхода/сохранения отчёта.

В cycle/chain добавлен optional LauncherExecutable, аналогичный cold harness:
работающая версия лаунчера находится в versioned service directory, а постоянный
slot directory хранит receipts. Смена CLI path не меняет endpoint/slot/PID/ownership
проверки и не копирует/подменяет запущенный EXE. Default для прежних callers прежний.
Native parser/binding и фактическая подготовка текущего cycle прошли;
положительное завершение всего сценария pending. В main до него не сливать.

## Последующее наблюдение и кандидат

Original package exited0, full headless cycle876.99s, root committed17/
worker_confirmed/keeper. Active19476/birth134402512093717063 retained by11748/run19,
trackedUpdates[a7c7ac10…], keeper19260. Cold0.00/0.52%→Active12.37/12.70% ядра.
Повторный profile того же процесса11.65/10.51%, hot activation-receiver TID15388.
Не считать исторический run.phase indeterminate потерей известного successor.
Ready/report дважды проверены; production не менялся.

Readonly native benchmark90558319:64 state revalidations607.2ms,
kernel562.5/user46.875ms; capture32.9ms. Ни SQLite writer, ни fs2 lock не открывались.

Кандидат добавляет удержание всей цепочки каталогов при Windows state capture.
Повторная проверка использует held metadata/identity; drive-root name всё ещё
читается заново, чтобы смена DOS mapping не принималась по старому handle.
Файлы journal/instance и каталоги остаются с deny DELETE sharing; reparse attrs
проверяются. Initial capture остаётся полным, SQLite writes разрешены.
Unix сохраняет исходную pathname revalidation. Частота watchdog250ms и все
Store/authority/finalization/deadline checks не меняются.

Linux2 platform +8 state/handoff tests passed, Linux/MSVC Clippy platform/update
all-targets passed. Новые tests: root-name mismatch, actual ancestor rename
exclusion и разрешённая запись в journal. Native candidate0f879f80 прошёл16 tests;
64 revalidations73.7ms вместо607.2ms (8.24×), capture49.9ms вместо32.9ms.
Полный Windows gate taskae04f487 прошёл:874 passed results/45 ignored.
Managed Standard из run19/roota7 в0f879f80 также прошёл, root81c9ce43…
committed17/worker_confirmed/keeper. Новый Active12520 CPU2.29/2.18% ядра,
тот же journal и реальная сеть, anchor/new fixture подтверждены.
Launcher11748/run19 удерживает roots[a7…,81c9…], keeper7756; не replay/Start.
Первый этап завершён; далее native Desktop CPU/GUI и итоговая рабочая поставка.
Не перезапускать Active холодным стартом: это скрыло бы проверяемый residual CPU.
[Проверенные результаты и ревью](../validation/active-worker-state-pins-204-2026-11-27.md).
