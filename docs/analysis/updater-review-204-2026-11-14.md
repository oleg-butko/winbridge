# Ревью и продолжение updater, .204, 2026-11-14

Получен origin/main e558f92 (78 новых коммитов). SDK27 Desktop-ветки .205
объединены через review/updater-204-20261114, исходный tip80912d1.
Сохранены независимые main fixes: directory delete sharing, Git build identity,
renderer save queue и30-минутный внешний budget полного Windows-прогона.
Конфликт full selectors решён одним runtime-file-custody, покрывающим также
Desktop exclusion; одинаковые runtime_files тесты дважды не запускаются.

| Приоритет сейчас | Причина и результат |
| --- | --- |
| Не открывать редактирование по ошибке IPC | После reload backend может уже быть Saved. Прежний catch открывал UI при первой ошибке, позволяя добавить несохранённые изменения перед Exit. Теперь неизвестный/неподдерживаемый initial status сохраняет блокировку, ошибка видна, polling продолжается. Original Saved не повторяет Save; matching Released снимает блокировку. |
| Контролировать место между стадиями | Начальные13.62GB упали до2.09GB после компиляции;14 тестов корректно отказали ниже6GiB. Linux и Windows runner проверяют резерв перед каждым Cargo/следующим этапом и сохраняют before/after measurements.165 старых Debian test executables удалены; runtime/config/журналы/отчёты не менялись. |
| Передать весь read cohort до replacement | GUI driver, session и ShutdownExitGuard удерживают несколько копий read handles. В feat/updater-desktop-cohort-204 ведётся потребляющая передача вместе с исходными process/state/config/gate resources. Обязательны SAME worker/owner/root, kernel Exit и сохранение всех ресурсов при ошибке. Это ещё не подключённый installation path. |

Отложены дополнительные перестановки fault injection, большой рефакторинг
supervisor, оптимизация hash/revalidation, косметика и расширенные отчёты.
Далее нужен короткий рабочий путь replacement→activation→keeper→launcher и
явный headless режим; guards не снимать только ради прохождения сценария.
Public install, GUI replacement и genuine SDK26→27 compatibility не объявлены
готовыми. Рабочий worker остаётся source48/worker19, новое ПО на него не ставилось.

Проверки объединённого кода:1391 Rust tests/19 ignored/143 groups; Rust/TS
contracts, typecheck, UI build; Linux и Windows MSVC workspace/all-target Clippy
с -D warnings, fmt. Отдельно26 runner tests,11 Desktop proof-reader tests,
DesktopSaveQueue и новый actual-hook regression. Последний воспроизводит ошибку
на прежнем hook (expected failure) и проходит на исправленном; включён в full local.
Локальные отчёты: .winbridge/review-204-2026-11-14/main-merged-full/report.json.
Его Rust build57.1s, compile/tests342.6s, contracts43.5s, TS7.1s, UI2.2s;
свободно22,893,137,920→22,872,948,736 bytes. Windows compiled target — ещё не
выполнение Windows тестов нового объединённого снимка.

Отдельно повторно проверены байты старых native отчётов .205:
8ce9dc4 full,71 files, reportSHA52073b4364a9cda7818c3dc54c67fd340a8f48dcbf97b33d5dbf6999a1956b15;
GUI lost ACK-body,42 files, reportSHA349720c6697504738536e8f6846969c100897b3f221ca6683014c18114b112bf.
Их каталоги соответственно WinBridge/updater-dev/20261114-010548-ac18d2e2/result
и WinBridge/desktop-native/20261114-012912-b9ff871d/result. Это proof тех исходных
снимков, не замена native проверки текущего merge. Старые tasks не отправлялись снова.

Контроллер .204 запущен из сохранённого immutable image, PID4117, port1143.
Worker generation3d78c949-3775-48da-89ed-78bbceec69b5, idle0/errors null при
восстановлении соединения. Для новых сетевых fixture только runtime-test-204;
слот runtime-test-205 не используется. Системные настройки/firewall не менялись.
