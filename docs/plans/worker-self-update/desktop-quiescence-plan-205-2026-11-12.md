# U3: сохранение desktop и запрет повторного запуска на время замены

2026-11-12, .205. Это план следующего вертикального сценария, не реализованная
функция и не основание разрешать установку. Текущий runtime-кандидат `7ffa1bf`
остаётся неизменным. Его component/full Windows и native UI gates пройдены;
новый Main33 `20261112-111915-a970e29c` ещё выполняется.

Эксперимент вынесен в `feat/updater-desktop-gate-205`, checkout
`/home/user1/winbridge-desktop-gate-205`. Новый platform primitive
`desktop_launch_gate` удерживает shared presence/exclusive gate на одном
пустом фиксированном lock-файле. Проверяет directory/file identities, single
link, regular/empty file; Windows handles запрещают rename/delete. Unix
development adapter обнаруживает rebinding при revalidate, не обещает
Windows deny-delete semantics. API не создаёт update authority и не подтверждает
save/exit/compatibility старого desktop. Пока НИ desktop, НИ updater его не вызывают.

5 Linux tests прошли; Linux и MSVC all-target Clippy-D warnings прошли, fmt
исправлен/проверен. Debian available10,650,267,648→10,577,690,624 bytes; основному
target уделяется один Cargo процесс. Это НЕ Windows execution. Full Windows
profile теперь явно запускает `desktop-launch-gate`; updater-dev не меняется.
Следующий native запуск ждать до terminal текущего Main33. Нужны ещё actual
process-exit/crash tests, control capability и интеграция с existing save/quit.

Добавлен отдельный process-exit component test. Оригинальный managed child
удерживает presence; parent подтверждает отсутствие exclusive gate, завершает
ТОТ ЖЕ owned Job, ждёт process exit/empty tree и проверяет, что gate доступен
без команды unlock. Input/image SHA/PID/native process identity/Job и stdout/
stderr остаются в отдельном retained temp directory даже при ошибке. Unknown
exit не разрешает повтор/очистку: исходный context сохраняется. Child helper
ignored отдельно и не входит в обычный filter `desktop_launch_gate::tests`.
Теперь6 Linux tests passed; Linux/MSVC all-target Clippy и fmt повторно прошли
для нового process test. Windows runtime ещё не исполнял этот код. Этот тест
проверяет ОС lease release, не desktop saved forms, не UI exit и не install.

## Существующий путь сохранения

`ui/src/features/tasks/NativeWorkbench.tsx::requestClose` уже проверяет незакрытые
settings операции, дожидается command/delivery/workflow/preferences saves и
вызывает `companion_close(quit=true)`. Ошибка или deadline удерживают окно.
Нельзя обходить этот путь через прямой `app.exit`, WM_CLOSE, TerminateProcess
или завершение всех процессов по имени. Titlebar close по текущему UX скрывает
desktop в tray, поэтому сам по себе не означает выход.

В `apps/desktop/src-tauri/src/companion.rs::companion_close` вызов `app.exit(0)`
только запрашивает выход. Даже успешный ответ этого handler не является фактом
завершения Windows процесса. Диагностический log также не заменяет process handle.

## Выбранный порядок

1. Проверить pinned установленный desktop и поддержку отдельного control
   контракта, прежде чем посылать ему новый запрос. ArtifactQuery1 сохраняется
   неизменным: его DTO запрещает неизвестные поля. Новый query требует своего
   marker/версии, проверенного до исполнения. Старый desktop с неизвестным
   аргументом нельзя пробовать запускать для обнаружения возможностей.
2. Привязать original coordinator, installation/scope/runtime directory,
   update ID, запрос завершения и actual desktop process (PID + birth + image
   identity/hash + build). Local IPC использует существующую user-only защиту;
   peer берётся из ОС. Caller-supplied PID или сохранённый JSON не дают разрешений.
3. Открытый desktop показывает причину остановки и запускает существующий
   save/quit путь. Пока идёт save, блокировать новые изменения форм, submit и
   competing quit. Settings blocker, failed save, lost ACK и expired request
   сохраняют исходную попытку; поздний ответ не разрешает новый выход.
4. Подтвердить именно этот процесс завершённым по удерживаемому handle и
   подтвердить успешное сохранение. Выход сам по себе не доказывает save; ACK
   save сам по себе не доказывает выход. Оба факта нужны вместе.
5. Удерживать физический запрет нового desktop запуска до завершения замены.
   Рекомендуется отдельный локальный файл lease в стабильном update-state:
   desktop держит shared lifetime lease, coordinator получает exclusive lease
   после выхода. Между выходом и получением exclusive lease процесс может
   открыться снова — тогда замена не допускается, нужно явно наблюдать/завершить
   новую регистрацию. Timeout не разрешает убить её или считать слот свободным.
6. Поддерживающий контракт desktop проверяет lease ДО чтения/записи desktop
   state, WebView и single-instance forwarding. Пока exclusive lease удержан,
   он завершает этот запуск с понятной диагностикой и не создаёт новый UI.
   Lease path защищён pin/reparse/hardlink checks и не пересоздаётся при каждой
   попытке. Порядок освобождения и восстановления после crash проверяется ОС.
7. Перед filesystem cutover повторно проверить directory identity, installed
   image/manifest и ту же held lease. Нужен opaque original guard, а не запись
   `desktopExited=true`. Новая фаза не восстанавливает этот guard из journal.
8. После замены и durable результата опубликовать desktop-status из исходного
   journal, освободить launch gate и запустить точный новый desktop с одиночным
   `--background`. Запуск GUI не включать в критическое окно Active/keeper
   retirement и не менять порядок SQL close → updater authority release.
   Конкретный post-retirement launcher и владение его процессом требуют отдельной
   реализации; desktop не должен случайно погибать с тестовым/worker Job.

Для старого desktop без control/lease contract нужна явная compatibility policy.
Пустой список процессов или прочитанный старый PID не заменяет запрет нового
запуска. До решения этой границы unattended cutover с таким desktop не разрешать.
Установленный рабочий runtime этой сессией не обновляется.

## Первый проверяемый вертикальный сценарий

Отдельный тестовый runtime с новым contract, отличимое окно desktop и настоящая
несохранённая Unicode command/delivery/workflow форма. Original coordinator
запрашивает завершение; JSON state после выхода содержит точные значения,
original handle подтверждает exit, exclusive launch lease удержан. Попытка
повторного foreground/background запуска до освобождения не создаёт WebView и
не меняет state. После освобождения foreground launch восстанавливает форму.
Ни worker shutdown, ни замена установленного EXE для этого первого сценария
не нужны. UI и leases исполняются на Windows; модель не закрывает этот gate.

Затем отдельно: failed save/dirty settings; timeout и late save; duplicate/lost
ACK того же request; чужие peer/update/scope/image; рестарт процесса с тем же
PID; crash desktop/coordinator; reparse/hardlink/подмена lease; повторный запуск
в гонке перед exclusive lock. Каждый unknown outcome сохраняет тот же context
и partial logs. Не подменять отсутствующий native exit фактом из истории.

## Непокрытые части

Оповещение уже открытого desktop о результате пока ограничено polling панели и
tooltip. Отдельное уведомление, его дедупликация/доставка, привязанный launcher,
save/exit/launch guards и их включение в updater pipeline ещё не реализованы.
Публичная установка U2–U4 остаётся закрытой. Ветки genuine SDK25/pre-SQL
экспериментов не смешиваются с этой desktop задачей и schema26 main.
