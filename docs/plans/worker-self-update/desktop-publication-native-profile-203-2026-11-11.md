# Native профиль schema26 для публикации результата

Ветка `feat/updater-desktop-background-203`, дата 2026-11-11.
Изменение продолжает [публикацию исходным владельцем](desktop-publication-owner-203-2026-11-11.md).

Main33 принимает отдельный `worker19-updater26`. Runner, PowerShell и
независимый verifier сверяют worker19/updater26 по всем трём source ZIP.
Для схемы25 остаётся прежний профиль и прежний вызов frozen script.
Новый `-Main33Profile` передаётся только при выборе26. Общий Rust selector
допускает ровно25 или26 и сохраняет прежние проверки третьего источника.
Production refusal и bootstrap/root проверки получают выбранную схему
из явного профиля.

Для26 проверка model suite сверяет один запуск, один успешный итог, уникальные
имена и соответствие числа выполненных/пропущенных тестов. Три новых
publication regression должны быть выполнены. Шесть допустимых ignored
тестов перечислены полностью. Один является helper дочернего процесса.
Другие требуют отдельно заданного настоящего закрытого SDK25 prefix.
Этот same-schema26 прогон не считается их выполнением. SDK25 gates остаются
отдельными. Для старого профиля25 сохранены прежние fixed-count проверки.

После actual retirement и архивирования runtime PowerShell копирует
`update-state/desktop-status.json` из архива. Reader сравнивает все поля
проекции с последним root и подтверждённым finalization второго поколения.
Размер и SHA файла должны совпасть с archive snapshot. Отчёт первого
поколения с корректным SHA также отклоняется. Семь semantic mutations
перепроверяются при каждом независимом аудите.

## Проверки и ревью

Прошли девять Python наборов, всего39 tests. Полный синтетический граф
Main33 со всеми отрицательными аудитами принят отдельно под25 и26.
Смешанные профили отклонены. MSVC Clippy проверил изменение native Rust
selector. Проверки пока относятся к source stage.

Ревью выявило несовместимость передачи нового PowerShell параметра старому
архивированному script25. Она исправлена, старый профиль использует свой
прежний вызов. Третий ZIP проверяется до build. Verifier записывает hashes
новых model/terminal readers и ранее не перечисленного helper reader.

## Продолжение

Текущий opening regression `d225d884` завершён successfully. Новый UI run
`9b3116e0`, пакетd01b6d6, остановился до окон на отсутствующем
`winbridge-fixture.exe` перед platform tests. Нужна сборка worker/fixture
до группы policy. Следует использовать сохранённый build cache завершённого
прогона с проверкой receipt и lease, новые source/state/report. Рабочий
worker исправен. Окна в неудачном UI прогоне не открывались.

После source исправления и нового clean export проверить PowerShell parser
и повторить UI gate. Затем подготовить три реальных schema26 source.
Producer A должен содержать данный профиль и publication models.
Baseline B может бытьd01b6d6, target C —10d1980 с автоматической публикацией.
Их Git chronology не задаёт порядок исполнения. Временной порядок
определяется реальными A→B→C переходами и их receipts. Эти версии имеют
разные функциональные изменения и manifest pins.

Source C `10d1980` нужно экспортировать из отдельного clean checkout с UI
из соответствующих frontend inputs. Изменение только тестового профиля
в A не требует переносить его Rust test selector в C. Нативный test harness
и PS script выполняются из A, второй updater собирается из C.
Используются прежние stable network slot `runtime-test-204` и порт1144.
Перед запуском проверить disk/leases/actual retirement. Не удалять Windows
каталоги и не менять firewall. После успешного runtime gate остаются
запуск desktop в фоне, уведомление и exact save/exit перед заменой EXE.
