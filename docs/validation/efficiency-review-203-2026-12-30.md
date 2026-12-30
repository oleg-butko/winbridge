# Второй этап проверки эффективности .203

30 декабря 2026 · [План и задания](../plans/efficiency-203.html#pilot) · [Первый пилот](efficiency-pilot-203-2026-12-30.md)

## D4 · Стоимость выдачи событий

В fd73c56a [формирование страницы](../../scripts/wb_diag/query.py) отделено от
фильтрации. Размер уже принятых строк теперь учитывается один раз. Сохранились
резерв под afterObservation, запятые, экранирование, длина меняющегося курсора,
перевод строки и итоговая проверка размера. В [тесте](../../scripts/test-wb.py)
проверены точный бюджет и нехватка одного байта, включая переходы 9 → 10,
99 → 100 и последнюю страницу. Для отмены оптимизации достаточно вернуть
query.py из 617ed4d2 и убрать тест отдельной функции pack_events.

На сохранённом integrated-gate-save-exit-observe203 (239 строк) от 617ed4d2
до fd73c56a совпал SHA-256 конкатенации 343 компактных JSON и кодов ошибок
`857cc2af995de186e2b5a85ed59b6aacf2c2b31ab6a2b578af7610f967952d68`.
Порядок обхода — обычный вывод, --group, --timeline, --changed any,
--lines 4 179, --level error. В каждом режиме лимиты 1, 10, 100, внутри
каждого лимита бюджеты 1024, 1025, 1536, 2048, 4096, 8192, 32768, 65536.
До четырёх страниц на комбинацию, остановка на ошибке или отсутствии курсора.

На том же журнале медиана пяти серий по 20 вызовов query.page с готовым
снимком, лимитом 100 и бюджетом 65536 составила **12,13 → 1,69 мс**
за страницу из 100 событий. Это локальный замер в одном процессе Python.
Чтение, запуск CLI и время рассуждения в него не входят. Размер ответа остался
прежним. Для экономии контекста по-прежнему нужны фильтры.

### Сверка с исходными записями

Проверка без импорта модулей диагностики. На двух локальных журналах
(85 и 239 строк) все шесть сравнений совпали. В каждом найдено по одному
изменению status и exitCode, смен generation нет. Данные исторические.
Для повтора на .203 выполнить из корня в python3 со следующей программой.

```python
import json, subprocess
from pathlib import Path
for root in ('.winbridge/installed-update-preflight-203/test-store-retry-cross-watch-observed',
             '.winbridge/review-2026-11-19/integrated-gate-save-exit-observe203'):
    path = Path(root, 'observations.jsonl')
    raw = path.read_bytes()
    assert raw.endswith(b'\n')
    rows = [json.loads(line) for line in raw.splitlines()]
    for field in ('status', 'exitCode', 'workerGeneration'):
        expected = [(i, a[field], b[field]) for i, (a, b) in
                    enumerate(zip(rows, rows[1:]), 2) if a[field] != b[field]]
        args = ['python3', 'scripts/wb.py', 'events', path, '--changed', field, '--limit', '1']
        actual = []
        for _ in range(len(rows)):
            page = json.loads(subprocess.check_output(args))
            actual.extend((r['line'], r['previous'][field], r[field]) for r in page['events'])
            if page['nextCursor'] is None:
                break
            args = args[:8] + ['--cursor', page['nextCursor']]
        assert page['nextCursor'] is None and actual == expected
        print(root, len(rows), field, len(actual))
```

## D2 · Где не хватало конкретных рекомендаций

Перед запуском на девяти изменениях зафиксирован минимум из 20 пунктов
по вызовам скриптов. В двух наборах тестов загружается update-installed.py,
который использует installed_cycle.py. Для изменённых сценариев установки
выбрана консервативная проверка full. Для каждого SHA использована чистая
временная копия на этом коммите с текущим планировщиком и --base HEAD^.

| Изменения | Что проверялось | Пропусков до → после |
|---|---|---|
| 8a44128c, 75e112be, 7a28654e, 76a13e8f, 1ea7818b | Тесты оператора, цикла и full для каждого изменения | 15 → 0 |
| 469676b9 | Тесты оператора | 1 → 0 |
| 391b348b, 1e210a75 | Тесты наблюдения | 2 → 0 |
| 41ec59da | Отчёт готовых тестов и full | 1 → 0 |

До и после все девять получили needs-review. В 1ea7818b остались три
неизвестных пути, в 41ec59da один. Ручной разбор по-прежнему обязателен.
Набор подобран по затронутым скриптам. Это проверка исправлений на известных
примерах. Для оценки лишних назначений нужен независимый перечень обязательных
и необязательных проверок на других изменениях. Условия full остаются в
[руководстве](../guides/updater-development.md).

## D1 · Похожие проверки и разные отказы

На 617ed4d2 для трёх Python-файлов разобраны тела функций test_* через ast,
константы заменены именами типов. Внутри файла сравнивались токены
ast.dump(...).split() через SequenceMatcher с autojunk=False.
После quick_ratio > 0,7 вручную проверена лучшая пара каждого файла.
Коэффициент сходства оценивает структуру, он не измеряет покрытие.

| Файл и пара (без test_) | Сходство | Почему сохранить |
|---|---:|---|
| [Оператор](../../scripts/test-installed-update-operator.py) · partial_recovery и creation_recovery с окончанием never_dispatches_twice_or_to_another_launcher | 1,000 | Подстановка типа скрыла True и False. Общий check_test_dispatch различает replacing и verifying_local. Третий вариант v6 начинает с awaiting_controller. Общая фикстура уже вынесена |
| [Цикл](../../scripts/test-installed-cycle.py) · no_dispatch_on_missing_proof и target_changed | 0,676 | Первый проверяет историю, фазу и формы. Второй проверяет смену цели, поколения, блокировки запросов и сборки. Оба запрещают submit |
| [Диагностика](../../scripts/test-wb.py) · blocked_and_inconsistent_plan и unsafe_sources | 0,679 | Согласованность blockedBefore и passed в одном случае, симлинк и выход за каталог в другом |

Удалений по этой выборке нет. Для дальнейшего сокращения сначала измерить
стоимость общих фикстур и подтвердить, что после изменения по-прежнему
ловится каждый из перечисленных отказов.

## D3 · Навигатор по 36 документам

Повтор графа из пилота на ad872eae дал 549 файлов, 2 570 пар и 36 документов
без входящей ссылки проверенного вида. К 617ed4d2 таких осталось 35, отчёт
о холодном старте уже связан с пилотом. Ссылки ниже помогают найти материалы.
Их добавление само по себе не доказывает актуальность. Старые планы и отчёты
не использовать для определения текущего состояния Windows.

### Локальные README компонентов, примеров и инструментов · 11

- [Tauri shell](../../apps/desktop/README.md)
- [Platform adapters](../../crates/platform/README.md)
- [Диаграммы WinBridge](../diagrams/README.md)
- [Образцы контрактов](../../examples/README.md)
- [Capabilities](../../modules/README.md)
- [Attention](../../modules/attention/README.md)
- [Log reader](../../modules/log-reader/README.md)
- [Runner](../../modules/runner/README.md)
- [Workspace sync](../../modules/workspace-sync/README.md)
- [Очистка build-кэшей Debian](../../scripts/build-cache-maintenance/README.md)
- [Локальные fixtures следующих этапов](../../tests/fixtures/README.md)

### Анализ решений и прежнего восстановления · 6

- [Experimental production-drain GUI custody, .204](../analysis/desktop-compatible-drain-204-2026-11-14.md)
- [Восстановление test204 после run8 — 24 ноября 2026](../analysis/test204-run8-recovery-2026-11-24.md)
- [Фоновый запуск Desktop после обновления на .203](../analysis/updater-background-tray-203-2026-11-19.md)
- [Первый комплект апдейтера и ревью .204](../analysis/updater-first-release-203-2026-11-18.md)
- [Автоматическое продолжение в original supervisor](../analysis/updater-production-coordinator-204-2026-11-15.md)
- [Снимки перед закрытием этапа 1 — 2026-10-05](../context/stage1-close-recovery-2026-10-05.md)

### Планы производительности, управления и наблюдения · 8

- [Сравнение cold/Active CPU, .204, 27 ноября 2026](../plans/active-worker-idle-204-2026-11-27.md)
- [Один provider Info на публикацию readiness, .204](../plans/controller-projection-snapshot-204-2026-11-27.md)
- [Управление существующим TEST launcher независимо от worker](../plans/launcher-control-inbox-204.md)
- [Native visibility для display polling, .204, 27 ноября 2026](../plans/native-display-polling-204-2026-11-27.md)
- [Кандидат исправления readonly resident budget](../plans/resident-readonly-budget-204.md)
- [Эксперимент: опрос данных скрытым Desktop](../plans/run-speed/hidden-desktop-data-polling-204-2026-11-26.md)
- [Эксперимент native/renderer visibility, .204, 26 ноября](../plans/run-speed/native-visibility-probe-204-2026-11-26.md)
- [Агентский вход в установленный updater: следующий вертикальный сценарий](../plans/updater-agent-entry-204.md)

### Планы обновления worker и Desktop · 8

- [Native archive helper directory sharing](../plans/worker-self-update/archive-pin-sharing-205-2026-11-13.md)
- [Genuine SDK25 keeper closing client](../plans/worker-self-update/bridge-closing-sdk25-2026-11-07.md)
- [Compiler source directory pin correction](../plans/worker-self-update/compiler-directory-pins-205-2026-11-13.md)
- [Повтор native desktop после исправления build dependency](../plans/worker-self-update/desktop-cache-retry-203-2026-11-11.md)
- [Исправление native проверки скрытого desktop](../plans/worker-self-update/desktop-native-window-review-203-2026-11-11.md)
- [U3: сохранение desktop и запрет повторного запуска на время замены](../plans/worker-self-update/desktop-quiescence-plan-205-2026-11-12.md)
- [Desktop readonly lifecycle support — work in progress .205](../plans/worker-self-update/desktop-support-query-205-2026-11-12.md)
- [Первый рабочий production updater: оставшаяся связка](../plans/worker-self-update/first-production-coordinator-204-2026-11-15.md)

### Квитанции и разборы проверок · 3

- [Initial supervisor Ready budget, .204, 2026-11-28](cold-supervisor-startup-204-2026-11-28.md)
- [Восстановление ответа Desktop reservation, .204, 29 ноября](updater-desktop-reservation-recovery-204-2026-11-29.md)
- [Общий management dispatch — .204, 28 ноября 2026](updater-management-dispatch-204-2026-11-28.md)

## D5 · Границы проверки

На fd73c56a прошли 250 тестов в семи локальных Python-наборах и 253
во временном дереве с origin/feat/activation-progress на 5b3b08aa.
В экспортированном ZIP dirty=false, из распакованных скриптов проверены
test-diff и test-review на сохранённых результатах. После обновления
плана проверены 551 Markdown-файл, 36 ссылок HTML, калькулятор,
импорт и экспорт, печать и пять ширин от 320 до 1440 пикселей.

Новая Windows-проверка, замер реальных токенов и независимый слепой
прогон другим агентом остаются вне этих результатов. Приоритет следующего
замера — новые случаи с заранее записанными ожиданиями по S5 и временем
до правильного решения по S1–S4 из HTML.
