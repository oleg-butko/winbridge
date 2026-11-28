# Рабочее обновление и независимый launcher, .204, 2026-11-28

Обычный Standard update **завершён на рабочей установке**, не только на TEST.
Root `53aebc21-576c-4069-b816-0c9da4f13f5f`, source
`62c27d273a4e8165861b7bccb340d5b26f631950`, manifest
`f1731707a21f25f69d16149928bce69f8f806dccbd11e052cd258d77900727ac`.
Operator `.winbridge/installed-updates/fb96ead1-d21b-4b6e-a1c2-5e853311bf8f/state.json`
имеет phase `succeeded`; root committed, keeper9384 физически жив,
worker22004/birth134403711711148890/generation66d36f2d-eed9-43ed-ba1a-1595d934dcce
подключён к .204:1143, очередь running, без validation/maintenance/recovery error.
Journal incarnation48f843d5-a748-457f-bd7b-a4cb9da56a94 и configdf72 неизменны.

## Сохранность и видимый результат

Независимый readonly observer3b694f30 снял baseline до Start вне очереди worker.
Финальный service package **e1a6e90d-055c-46e8-82c0-42cd727550f7** exited0;
его `result.json` и SHA прочитаны дважды и сверены. Сохранены все **1021 прежняя
задача,9966 строк output,16005715 bytes**, включая содержимое, не только счётчики.
Новая fixture3c675c47-a00e-4d72-a27f-1f0c741ae028 succeeded0,82 bytes output.
На момент снимка1056 tasks; дополнительные35 — новые задачи наблюдения и проверки.
Task DB не восстанавливалась из старого snapshot.

Desktop12936 автоматически запущен keeper с `--background`; soundEnabled=false.
Ненулевой MainWindowHandle сам по себе не доказывает раскрытое главное окно:
Tauri имеет служебные окна. Native EnumWindows20:42UTC подтвердил: главное
окно1214×882 скрыто; видимы лишь два служебных окна14×14. Окно не раскрывалось
ради проверки, фокус и настройки пользователя не менялись.

Frozen evidence: Shared `WinBridge/main53-proof-204-20261128T203057Z/result.json`,
local `.winbridge/review-204-2026-11-23/main53-final-proof-verified.json`.
SHA256 **85e1644e214408afd0edffb48ebef4fd1c79e69617ef2a98d95aed8ef54ce4bf**. Артефакт `verify-runtime` выполняет собственный query process;
его PID12896 не является рабочим worker22004.

## Почему прежний лимит мешал

Предыдущий root a1088011 получил ответ IPC, но полная readonly проверка заняла
12558ms при10s: pre4065 + IPC4696 + post3796ms. Полный граф проверок и настоящие
process/Job/config identities сохранены. Для CompleteReadonly выделено20s,
каждое IPC по-прежнему ограничено10s; FinalizationTransaction и freshness10s
не увеличены. Исходные startup/handoff grants не обновляются.

В успешном root53 CompleteReadonly занял **11873ms**: pre~3998, IPC3812,
post4060ms. Отдельный свежий FinalizationTransaction — **3943ms** в прежних10s.
Это подтверждает причину отказа и работу исправления; ускорение этих проверок
отложено до отдельного измеренного изменения.

Native full candidate e6af6b54 succeeded0: Rust14.86s, Desktop81s.
Candidate report SHA9da52886f931e6a509a8ee989eb30bc8ca4d1cecfc9287600722e0d000491625.
Полный Main33 заново не выполнялся. Прежние GUI chain/cold gates и нынешний
обычный рабочий переход — разные доказательства, не суммарное обещание Main33.

## Независимый канал и ревью

Первый Python client11436 завершился во время наблюдения; native launcher11748
остался жив. Найден важный пробел: ошибка atomic replace ответа на HGFS могла
завершить serve, а terminal request отмечался completed до публикации ответа.
Точный исходный exception не сохранён; оставшийся `.tmp` согласуется с этим
путём, но не доказывает конкретный Windows error.

Исправлено: bounded retry PermissionError при replace, уборка своего temporary,
serve продолжает работу после OSError публикации; completed только после
успешной публикации. Durable intent before native Run и запрет повторного Run
сохранены. Linux7 тестов passed, включая временный sharing denial и постоянный
отказ с сохранением прежнего ответа. Ревью проверило, что повторная итерация
после ошибки публикации читает статус, не повторяет accepted Run.

Service2e5c8c3d через действующий worker вызвал существующий внешний launcher,
который запустил исправленный client вне Job, **без ручной команды**. Client13772,
sessione75e168d-94af-40be-9b37-e33622937d78,
SHA88519c71de3b8882f5cb6952d22841ce2d658d01a7e3849aeac2a3e97fad4448.
Затем именно этот независимый client выполнил финальный proof e1a6 exited0.
Новые порты/службы/firewall rules не добавлены. Startup CMD в Shared использует
ту же исправленную версию; текущий client пишет stdout/stderr в local staging
launcher-control-restart-204-20261128T204026Z.

## Оставить и отложить

Оставить production worker22004/keeper9384, native launcher11748 и client13772.
Старое окно launcher-control с11436 уже не выполняет работу. TEST run22/root67
имеет tracked successor; phaseindeterminate старого cold PID5880 не означает,
что successor остановлен. Для освобождения TEST использовать native stop с
проверкой tracking/Job, не произвольный kill.

Сохранён verified recovery162535 и история перед bridge200629; обычный root53
содержит предыдущие runtime images. Новая task DB при откате не заменяется старой.
Широкая оптимизация hash/graph и параллельные тесты отложены. Следующий отдельный
эксперимент: serial-vs-paired готовых test binaries с имеющейся arrival telemetry,
без изменения production deadlines и без параллельного Cargo в одном target.
