# Отказ installed updater при несохранённых настройках, .204, 24 ноября 2026

Полный отрицательный GUI-сценарий прошёл на исходном Desktop4da773c9.
Обновление до2b54178d остановлено до замены runtime и штатно отменено.
Рабочая установка не менялась.

- Launcher17848/ce59138b, recoveryVersion2; run1, original worker11088.
- Taskb6aeb5eb-52c0-4fef-a982-7bbb937e097c завершилась succeeded/exit0.
- Updatec9186a00-16a5-41e5-9b08-9243459f6d55,
  key `standard-6a8868e3-bb41-4a58-a4bd-e3507d8c6d67`.
- Кандидат проверен, исходный GUI остался жив. Получен явный отказ сохранения
  несохранённых форм, за56851ms до исходного deadline; update не повторялся.
- Штатный abort освободил activeUpdateId. Хеши четырёх EXE, installed manifest,
  worker/updater config и исходная generation совпали.
- После abort fixture использовал настоящую кнопку Settings discard. Исходный
  Desktop штатно завершился за965ms, exit0. Повторный реальный Desktop подтвердил
  всё сохранённое состояние, скрытие в tray и штатный выход; звук отключён,
  старт свёрнутый. Launcher подтвердил остановку исходного worker.
- До отказа232170ms: по наблюдениям candidate_verified на219s,
  preparing_desktop на229s. Это интервалы наблюдения, не точные длительности
  внутренних стадий. Отдельный старт/connection/fixture:254/4391/649ms.
- После остановки source восстановлен4da штатным verified publish;
  прежний source2b перенесён в отдельный архив. Runtime не заменялся.

Отчёты: `K:\VMs\shared\WinBridge\launcher-v2-204-20261124\run1-refusal`
(`result.json`, refused/aborted status, hashes, реальные GUI proofs и команды),
старт: `run1-start` рядом. Debian review logs:
`.winbridge/review-204-2026-11-23/launcher-v2-run1-refusal.log` и
`reconcile-launcher-v2-run1.log`.

Предыдущие отрицательные run3/4/5 остаются failed: их результаты не переписаны.
Этот success подтверждает исправленный fixture Settings discard и реальную
защиту несохранённых данных. Сквозное protocol2 recovery после startup failure
остаётся отдельной проверкой; этот сценарий её не подтверждает.
