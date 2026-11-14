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

Полный Windows gate нового main30f3657 завершён: task
30d51b23-cc63-4aa7-ab4a-0e1baddde5e5, run20261114-233900-3b721644.
71 files проверены после runner независимым reader; reportSHA
 d7ab223dcb9952313e634fcfff174960c40973b6d306707350e8a905e73a53b4.
Updater604/35ignored, worker-control36/7ignored, runtime_files14/0ignored;
остальные выбранные группы также passed. Основная сборка74.1s, warm1.8s,
updater tests512.3s, worker control224.8s, Desktop build42.1s/warm18.6s.
Windows available31,080,464,384→27,539,070,976 bytes. Компоненты worker/updater/
fixture/Desktop подтвердили source30f3657 и frozen manifest1b57dd6d.
Archive: WinBridge/sources/updater-review-204-2026-11-14/
winbridge-20261114T233827Z-30f3657-4f59c47c.zip,
SHA8048f565738ae1be6c4cb8dc1728b3b1a50ec1eccd87dc99daf4c66d8a24a07c.
Это полный component gate, не Main33/installation/migration proof. Окон/сетевых
listeners не было; обычный worker48/gen3d78c949 после прогона idle0/errors null.

Первый рабочий вертикальный путь ограничиваем обновлением worker с безопасным
сохранением/выходом Desktop; повторное открытие Desktop пока вручную. Его
автоматический запуск/восстановление не должен задерживать этот первый результат.
Для typed image→read перехода сохраняется исходная metadata handle reference,
затем новый strict read pin обязан подтвердить тот же FileID/bytes/hash под
исходным launch gate. Close/reopen не атомарен; изменение/чужой writer/утрата
owner останавливают ту же попытку с оставшимися ресурсами. Generic conversion
не ослабляется. Этот новый путь ещё WIP отдельно; main installation остаётся off.
