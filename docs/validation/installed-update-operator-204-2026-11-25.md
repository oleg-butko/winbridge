# Debian оператор: первый установленный прогон

2026-11-25, `.204`. Feature `feat/installed-update-operator-204`.
Windows runtime-test-204: d5c058ef → c21fcf42, без Desktop/звука.
Production runtime/sourcece59138b не обновлялся в этом прогоне.

## Результат

- Python `prepare` taskc1329461-ae95-4e9a-a0b8-e36ed8de4ebf:15,131s.
- Start taskbb61b690-8984-41a4-a7a1-6e876f20e534, отправлен **один раз**.
- Key `standard-23db759d-81a3-4e62-ba4e-491fda0aa075`;
  root `6400b0c8-4051-4933-bb69-211c9d503e2b`.
- Первый наблюдатель завершился по специально выбранному45s бюджету.
  Следующий Debian observer был принудительно завершён SIGTERM. После нового
  `resume` сохранён прежний key/root, число Start осталось1.
- При cutover readonly Probe временно не находил pipe. Наблюдение продолжилось,
  новый connected worker15216/generation0bb69385-6e84-49cc-81ec-d2ab162d35c4
  подтвердил target commit/manifest/config, прежний journal context,
  native runtime verification, worker_confirmed и keeper/no-active-update.
- Root accepted→committed:952,311s; Start→полное наблюдаемое подтверждение:
  1012,398s (≈16m52s). Полный интервал включает сборку/валидацию/замену/keeper;
  это не чистое время компилятора. До запуска: Debian15,45GiB/Windows29,04GiB.
- До update fixturef6838ab5-d0f4-416b-84ac-33d969a9b2b5 и прежняя задача
  eb4448b5-661d-42bf-a6a7-949e4cdbed85 сохранились. После update новая
  fixturee0dcad67-2051-4c2d-97cc-248e2692387d succeeded/exit0.
- Original launcher6084 подтвердил track-successor, затем owned stop run9.
  Последняя проверка: phase stopped, trackedUpdates=[], оба locks свободны.
  Следующий cold run —10; повторять Start/stop run9 не нужно.

## Ревью

Восемь Python тестов прошли: потеря ACK с сохранением намерения до IPC,
запрет повторного Start после reload, root/context binding, неполный commit,
старый generation, original keeper process binding, отказ Start без root,
Windows traversal/ADS/reserved paths и readonly resume до подготовки.
Отдельно проверено отображение native причины отказа Start.
Найдены и исправлены: resume/status могли начать ещё не отправленную Prepare;
старый generation при раздельных наблюдениях нельзя сразу считать другой
установкой; имя ZIP проверяется до Windows copy. Добавлен явный `--peer-root`
для controller config без этого необязательного отображения.
Scaffold/local links проверены. Rust и native updater engine не менялись.
Новый full/Main33 из этих результатов не следует.

## Предел проверки

Этот прогон использовал production worker как отдельный исполнитель команд.
Self-hosted operator (команды через обновляемый worker) ещё не проверен.
Тестовый `fixture` намеренно имеет allowDirectCommands=false: попытка подготовки
через его controller была отклонена на Debian до создания операции. Политика не
изменялась. Self-hosted сценарий проверять на уже разрешённом direct-command
проекте при следующей установке рабочего runtime.

Self-hosted production prepare task8c50c285-5d47-4c96-ba7e-b7da72708993 прошёл.
Start task4c64b2ac-4df7-4d02-ac21-a80c756a5c86 получил **известный отказ**:
`Cold worker belongs to an unverified external Job; no ordinary updater breakaway permitted`.
Native exit1, operation=null, root не создан, production18720/sourcece прежние.
State `.winbridge/installed-updates/ce4f5933-bcdf-40f7-8bd4-fd42bdccd426/state.json`;
key `standard-2f900f92-a66d-4357-a206-2e061506d61e`. Повторный Start не отправлялся.
До Start проверен предыдущий полный archivece59138-e2fd6a97, его manifest совпал
с baseline; hash старого task output сохранён в `before-history.json`.
Пользователю предложен cold restart вне внешнего Job; проверка границы не ослаблялась.

Evidence: local `.winbridge/installed-updates/67a601f0-05ab-47c9-be2d-c1a62e0ccb02/state.json`;
shared `WinBridge/installed-operator-204-20261125-first/report.json` и
`WinBridge/installed-operator-204-20261125/report.json`;
tasksc72e6b80-94aa-48a7-bb55-5a9df6600b7c (history/new fixture/tracking),
b3f6b589-5440-41d5-bd1b-04436476d155 (owned stop/locks).
