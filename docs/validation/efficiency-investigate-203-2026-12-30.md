# Расследование по индексу .203, 30 декабря 2026

[Ручная проверка](../plans/efficiency-203.html#investigate) · [Инструкция](../guides/agent-diagnostics.md#расследование-по-индексу) · [План](../plans/efficiency-203.md)

## Что удалось выяснить за один вызов

На .203 в локальном индексе семь сохранённых отчётов. Версия 934c99aa.
Команда `python3 scripts/wb.py investigate` нашла один прогон с ошибками,
@20261206-000748-e92d9795 в режиме updater-dev. Три события error относятся
к отчёту, команде и тесту. Сигнал libtest в фазе updater-unit-tests —
`supervisor::tests::ignored_launch_and_handoff_writes_never_ack_or_duplicate`.
Код выхода команды 101. История этой пары из имени теста и фазы даёт
одно падение в updater-dev и шесть ok в full. Более новых имён каталогов
в том же режиме нет. Устанавливать исправление по этой выборке нельзя.

Результат отражает только индекс. Исходные файлы Windows, рабочая установка,
активные попытки и соответствие сборок друг другу здесь не проверялись.

## Сравнение маршрутов

A — несколько существующих команд, B — investigate с теми же фильтрами.
Оба маршрута выполнены на одном коде. Размер в байтах stdout с переводами
строк. Время указано в миллисекундах для всей последовательности вызовов
с запуском Python, без brief и обработки моделью. По два повтора каждой
версии дают ориентир для этой VM.

| Запрос | Вызовы A → B | Байт A → B | A₁ | B₁ | B₂ | A₂ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Падение и история теста | 3 → 1 | 2951 → 1100 | 511 | 201 | 213 | 486 |
| Событие runner с 1 декабря UTC | 2 → 1 | 1036 → 802 | 302 | 131 | 129 | 253 |
| Пропуск update_control и история | 3 → 1 | 4985 → 1223 | 482 | 185 | 188 | 534 |

Сверены ref, число совпадений, snapshot, выбранное событие, история по режимам,
размер просмотренной страницы, число найденных прогонов, пропуски по времени
и признак продолжения. В этих трёх случаях результаты совпали. Для первого
маршрута A берёт сигнал из triage --auto, в остальных двух достаточно
первого события events. На других данных первое событие может отличаться
от приоритетного сигнала triage. Ответы A могут содержать дополнительные
строки, которые для этих вопросов не нужны.

Для пустого поиска warning ответ catalog занял 202 байта, investigate — 271.
Если нужен только список или число совпадений, начинайте с catalog.
Для известного прогона можно сразу использовать triage или events.

## Ограничения и проверки

- Поиск и история используют одну транзакцию чтения SQLite. Для выбранного
  теста второй проход по той же странице загружает доступные подробности
  и считает историю. Экономия вызовов CLI не означает один SQL-запрос.
- Данные между страницами могут обновляться. Сверяйте границу nextBefore.
  Отсутствие совпадения в одной странице не исключает старого сбоя.
- В сравнении с 6f9fca62 побайтно совпали 42 ответа catalog и test-history,
  включая продолжение с пустых страниц, ограничение по времени и выборку
  подробных результатов. Команда `python3 scripts/test-wb.py -k investigate`
  проверяет изоляцию режимов, пробелы, подмену снимка, повреждение записей,
  фильтрацию, предельную длину имён и переход от 32-го к 33-му прогону.

## Повтор измерений агентом

Запустить из checkout .203 с тем же набором из семи индексированных отчётов
и подробностями тестов. Сценарий не пишет в индекс. При отсутствии данных
остановить сравнение и отметить неполное покрытие. Не запускать Windows
для воспроизведения исторической выборки.

```bash
python3 - <<'PY'
import json, subprocess, time
def run(*args):
    raw = subprocess.check_output(['python3', 'scripts/wb.py', *args])
    sizes.append(len(raw))
    return json.loads(raw)
def previous(case, flags):
    page = run('catalog', *flags)
    entry = page['runs'][0]
    ref = entry['ref']
    if case == 'failure':
        detail = run('triage', ref, '--auto')
        signal = detail['signal']
    else:
        detail = run('events', ref, *flags, '--limit', '1')
        signal = detail['events'][0]
    counts = None
    if 'test' in signal:
        counts = run('test-history', signal['phase'], signal['test'])['countsByMode']
    return [ref, entry['matched'], detail['snapshot'], signal, counts, page['scanned'],
            len(page['runs']), page['excludedUnknownTime'], page['more']]
def current(case, flags):
    page = run('investigate', *flags)
    s = page['selected']
    return [s['ref'], s['matched'], s['snapshot'], s['signal'], page.get('testHistory', {}).get('countsByMode'),
            page['scanned'], page['matchingRuns'], page['excludedUnknownTime'], page['more']]
for case, flags in [
        ('failure', ['--level','error']),
        ('runner', ['--level','error','--actor','runner','--since','2026-12-01T00:00:00Z']),
        ('ignored', ['--level','info','--test-prefix','update_control::','--status','ignored'])]:
    expected = None
    for fn in [previous, current, current, previous]:
        sizes = []
        start = time.monotonic()
        result = fn(case, flags)
        ms = round((time.monotonic() - start) * 1000)
        assert expected is None or result == expected
        expected = result
        print(case, fn.__name__, sizes, sum(sizes), ms, flush=True)
for cmd in ['catalog','investigate']:
    print(cmd, len(subprocess.check_output(['python3','scripts/wb.py',cmd,'--level','warning'])))
PY
```
