# Проверки тихого Desktop и Save/Exit — .204, 23 ноября 2026

Сохранённые промежуточные квитанции. Актуальные действия — в [handoff](../handoff.md).
Не запускать исторические номера run только по этому снимку.

## Текущая задача — тихий Desktop и полный Save/Exit update

[Порядок, текущие квитанции и незавершённые шаги](../plans/worker-self-update/installed-gui-cycle-2026-11-23.md).

Пользователь23 ноября разрешил продолжить: автоматический сценарий, полный
переход с живым Desktop и затем отказ Save/Exit. Дополнительно попросил звук
по умолчанию выключить, Desktop запускать свёрнутым, где возможно.
Работа в отдельной ветке feat/updater-quiet-desktop-204 до native проверки.

Введён soundEnabled=false по умолчанию; сохранённый явный выбор пользователя
не переписывается. Native companion gate больше не объявляет фактическую
проверку sound API при выключенном звуке. Save/Exit GUI modes создают главное
окно скрытым и показывают только через SW_SHOWMINNOACTIVE; проверяют minimized
и сохраняют наблюдение в отчёте. Installed GUI runner тоже запускает background
и минимизирует своё окно без активации. Guards сохранения/выхода не ослаблены.

Ревью этапа исправило поиск изначально скрытого окна в Mark: фильтр visible
не позволял бы дождаться нового background Desktop. Linux notification tests4,
profiles38, UI/source contracts прошли. Cross Desktop Clippy в Debian недоступен
из-за отсутствующего llvm-rc; actual Windows full cff3f8b9 прошёл,38 команд.
Metadata `.winbridge/updater-dev/20261123-192426-e837e661/accepted-run-info.json`.
Изолированный GUI Save/Exit/restoration cff3f8b9 прошёл,42 файла сверены дважды:
`.winbridge/desktop-native/20261123-224224-01e13348/accepted-run-info.json`.
Оба окна подтвердили minimized=true, сохранённые preferences.soundEnabled=false.
Native late-Exit того же source прошёл;42 файла сверены дважды:
`.winbridge/desktop-native/20261123-225306-761aa89e/accepted-run-info.json`.

Следующий код в feat/updater-installed-forms-204: existing installed observer
использует неизменяемый worker CLI вне runtime и теперь ждёт metadata keeper
после committed; stop authority по-прежнему только у original launcher.
Добавлен forms-only вариант существующих DesktopPrepare/Restore GUI modes:
только разрешённый runtime-test{,-204,-205}, точные instance/node и report в
updater staging. Через реальный DOM сохраняются незаконченный Unicode workflow
и volume37 при выключенном звуке. Restore сверяет DOM и скрывает окно в tray,
затем закрывает UI обычным save/quit. Дополнительный blocked-settings case
оставляет несохранённый whitespace edit только в форме, для проверки отказа
updater; после abort владелец case отдаёт release marker, форма отменяется без
записи worker config. Нового внешнего execution/JS API нет.

Ревью исправило validation allow_close перед скрытием restore в tray. Добавлен
native policy test отказа production runtime, чужого report и cross-slot node;
включён в Windows full. Script AST и profiles38 прошли.
Рабочие worker2460 и launcher18968 прежние. Headless run4
1c24c155→fde6d64b успешно завершён:815559ms до committed, новая fixture
117902c4-34cc-478d-b8e4-dde5e674cad7 succeeded, история сохранена,
keeper подтверждён; launcher остановил successor за6097ms.
Отчёт `launcher-slots-204-20261123/base-fde6-run4-update/report.json`.
Новый source fde6d64b прошёл Windows full39 команд, включая native scope test;
metadata `.winbridge/updater-dev/20261123-225836-ae620118/accepted-run-info.json`.
Полный GUI run5 (worker12820/Desktop16912) остановился до cutover:
key standard-99571a27-8740-4f6d-bf01-bf4170555e1b,
update73f3c9ee-98a9-401c-9267-55cfe25ce2a2. Save deadline30s истёк.
На reservation/issue ушло16147ms, на доставку/authority ещё около9s,
frontend получил менее5s. Runtime/generation остались fde6d64b.
Исходный abort подтверждён, launcher18968 stop run5 confirmed; процессов
в test runtime не осталось. Source aaf архивирован в
`.winbridge/updater/archives/cycle5-aborted-source-aaf192f0`; штатный verified
source publish восстановил fde source под тот же неизменённый config.
Результаты `.winbridge/review-204-2026-11-23/{inspect-cycle5-save,abort-cycle5,reconcile-cycle5}.log`.
Ветка fix/desktop-preparation-budget-204 вводит общий budget60s и native
save received/authorized/frontend_ready events. Старые сроки не продлеваются;
старые30s intents остаются валидны. Новая GUI проверка ещё не выполнена.
Текущая ветка fix/desktop-preparation-budget-204. ea87e517 — общий60s budget,
14 Linux desktop outbox tests passed; Linux Clippy update/worker passed.
Windows full ea87 passed39 команд, task2545900c-eef6-4509-8fee-e75f2dc8ca9a,
metadata `.winbridge/updater-dev/20261123-234456-04dafa78/accepted-run-info.json`,
лог `.winbridge/review-204-2026-11-23/desktop-budget-windows-full.log`.
Target следующего GUI цикла28ebe8c4 добавляет только lifecycle evidence в PS;
Rust/GUI код тот жеea87. Оба clean source archive опубликованы, точные pins в
`.winbridge/review-204-2026-11-23/{desktop-budget,desktop-budget-cycle}-export.json`.
Run6 headless fde→ea87 passed:973339ms до committed; новая fixture
1207f532-c0c6-4cdb-ac9c-d67f2de667e4 succeeded, history preserved, keeper
confirmed, launcher18968 stop successor confirmed8497ms.
Report `launcher-slots-204-20261123/base-budget-run6-update/report.json`;
update227a75f6-487b-450e-ba80-d009abd82944, key standard-0ffdf14e-b90c-447a-a791-5694aed5682d.
GUI run7 остановился до cutover: worker desktop_origin всё ещё ограничивал
reservation30s через Duration::from_secs(30). Error: Desktop origin deadline
exceeds30 seconds. Original key standard-dc97ef1c-8c13-4cc8-a57b-c62142ead823,
updatebdd3c061-1e4a-43a9-9df4-7f640e8bf294; runtime осталсяea87.
Abort подтверждён, launcher stop7 confirmed. Source28 архивирован в
`.winbridge/updater/archives/cycle7-aborted-source-28ebe8c4`; verified publish
восстановил ea87 source. Logs `abort-cycle7.log` и `reconcile-cycle7.log`.
Исправление desktop_origin теперь использует общий DESKTOP_PREPARATION_WINDOW_MS;
обновлён boundary test:60s accepted,60001ms rejected; legacy30s accepted.
Linux8 origin tests и38 profile checks прошли. 3417cd88 исправляет origin cap.
Windows full3417 выполняется; metadata
`.winbridge/updater-dev/20261124-035055-8c2755de/accepted-run-info.json`,
лог `desktop-origin-budget-windows-full.log` в том же review directory.
Группа worker-desktop-origin уже
есть в обоих штатных профилях; её не дублировать.
Следующий PS target дополнительно сравнивает ВСЁ сохранённое состояние Desktop
между seed и restore; current GUI positive ещё не подтверждён.
До новой попытки GUI сначала установить исправленный worker headless.
Не запускать подготовленные run8/negative scripts с устаревшими baseline/run.
Черновой `installed-blocked-run8.ps1` (ещё не запускался) готовит отрицательный
case28→ea87 после успешного run7. Проверяет явный timely отказ из-за settings,
а не просто deadline. После abort исходники потребуют verified publish28 обратно
с архивом candidate ea87, как в reconcile-cycle5; это не production auto rollback.
Старый `installed-blocked-run6.ps1` устарел, НЕ запускать.


## Опубликованные исходники для продолжения

- 3417cd8815430092d5313bcd20175b5251fbce0c: `K:\VMs\shared\WinBridge\sources\desktop-origin-budget-204-20261123\winbridge-20261124T035040Z-3417cd8-361e669c.zip`
  Archive SHA-256 `a44c5a018aab6de9ecbe840be1af13cd7db0472262fea824667723163a524b2b`; manifest `7626b33dd360196a0f5f9c7293412e1ecd0306ad35918f68f6bcd58965953341`.
- 8d2fae0556f32701c72a0c6c306cc5c44a26c222: `K:\VMs\shared\WinBridge\sources\desktop-complete-state-204-20261123\winbridge-20261124T035154Z-8d2fae0-7891c7cf.zip`
  Archive SHA-256 `6d7c2ec89267ff7a929ce7e99239fcd208bedf2ef769e2fc88232215d035d034`; manifest `dcfe6fec88894f8b04feeeece335241c518fe2e56ec527da56b76de15a5cea2c`.

Набор3417 выполняется как task267faa03-46ef-425b-b00c-71202d8148b7.
8d2fae05 добавляет только сравнение полного состояния в PowerShell harness;
Rust/GUI функциональность совпадает с3417. Успех GUI ещё не подтверждён.
