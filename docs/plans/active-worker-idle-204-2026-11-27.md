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
