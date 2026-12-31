# Выбор команды, стоимость поиска и разделение тестов .203, 30 декабря 2026

[Ручная проверка](../plans/efficiency-203.html#entry-review) · [Справка](../guides/agent-diagnostics.md#как-читать-справку) · [План](../plans/efficiency-203.md)

Исходная версия ba0af751. Изменения каталога в 39fad357, входа и тестов
в 030273be. Проверки локальные, без доступа к процессам Windows.

## Что читать агенту

Из корня checkout используйте префикс `python3 scripts/wb.py`. Для известного
имени команды можно сразу открыть guide ИМЯ или ИМЯ --help. Для выбора
с нуля достаточно общей справки --help.

| Задача | Первый запрос | Что проверить |
| --- | --- | --- |
| Найти один сбой в индексе | investigate | selected, more, пропуски, режим |
| Перечислить прогоны с ошибками | catalog --level error | runs, nextBefore |
| Разобрать известный источник | triage SOURCE --auto | signal, next и snapshot |
| Проверить записанный статус | summary SOURCE | coverage и тип источника |
| Посчитать предупреждения | events SOURCE --level warning --totals | matched, unknownTime и excludedUnknownTime |
| Оценить правку в Git | check-plan --base BASE | problems, required и отдельные условия full |

Если для ответа нет данных, зафиксируйте пробел. Команды чтения не запускают
Windows. Для изменения индекса нужна явная команда index.

## Сколько текста попадает в контекст

Размеры в байтах UTF-8. Для brief обе версии записи .203 подставлены при
одном и том же результате git_brief на ветке разработки. Размер в другом
checkout зависит от ветки, статуса и содержимого общих документов.

| Чтение | До | После |
| --- | ---: | ---: |
| Общая справка --help | 2161 | 1252 |
| Файл docs/agents/203.md | 3152 | 2234 |
| brief --agent 203 --compact | 13739 | 12821 |
| Список всех тем guide | 2529 | 2625 |

Общая справка стала короче на 42%, компактный вход в сессию на 6,7%.
У каждой из 18 команд есть одноимённая тема. Проверены все темы и
побайтное совпадение подробной справки всех 18 команд. Список тем вырос
на 96 байт из-за двух разделов. Для вопроса о сохранённом статусе команда
guide summary выдаёт 1311 байт, список тем перед этим не требуется.
Скорость выбора команды человеком и токены конкретной модели не измерялись.

## Сколько работы делает catalog

Запрос по 32 синтетическим отчётам с длинными именами команд занял две
страницы. Обе совпали побайтно между версиями, 7631 и 2656 байт JSON
без завершающих переводов строк. Суммарный размер результатов внутренних
вызовов encode в модуле catalog снизился со 124898 до 23839 байт за обход.
Число вызовов осталось 68, включая проверку записей индекса.

Раньше для проверки лимита каждый раз кодировался весь растущий список.
Теперь учитываются длина новой строки, разделитель и скобки, сохраняется
резерв в 512 байт и проверка фактического размера ответа. Поиск catalog
и investigate использует один алгоритм учёта пустых прогонов, пропусков
и продолжения. Если запись не помещается, её счётчики и граница переходят
на следующую страницу вместе с ней.

Время 100 обходов в порядке A B B A составило 761, 504, 590 и 653 мс.
Два повтора на версию дают ориентир только для этой выборки. На реальном
индексе .203 дополнительно совпали 42 ответа catalog и test-history
с разными фильтрами, лимитами и переходами.

## Изменения тестов

Сравнение двух запусков test-wb.py -v по классу и методу сохранило все
176 прежних сценариев. Добавился один тест границ stdin в 4096 байт для
watch и 8192 байта для attempt-view. Вынесены 20 тестов LocalTests в
scripts/wb_local_cases.py. Структура Python всех 75 исходных методов
из scripts/test-wb.py совпала после переноса. Общие функции создают
отдельную временную папку для каждого теста. Сохранены оба обязательных
набора проверок для нового файла, CLI и экспорт.

Для локальной проверки используйте `python3 scripts/test-wb.py -k LocalTests`.
Проверка страниц и расследований запускается через
`python3 scripts/test-wb.py -k IndexTests -k TestReviewTests`.
Для итоговой проверки запускайте test-wb.py полностью.

## Повтор измерений каталога

Запустить из корня checkout на 030273be или на коммите с этим отчётом.
Нужна доступная локально версия ba0af751. Обе реализации работают с одной
временной базой синтетических отчётов. Рабочий индекс не затрагивается.

```bash
PYTHONPATH=scripts python3 - <<'PY'
from wb_diag import catalog
from wb_diag.common import encode
from wb_test_support import native_fixture, seal, write
from pathlib import Path
from unittest.mock import patch
import tempfile,subprocess,types,json,time
old=types.ModuleType('wb_diag.old')
old.__package__='wb_diag'
exec(subprocess.check_output(['git','show','ba0af751:scripts/wb_diag/catalog.py']),old.__dict__)
with tempfile.TemporaryDirectory() as name:
 root=old.ROOT=catalog.ROOT=Path(name)
 sources=[]
 for i in range(32):
  path=root/f'20261229-131558-{i:08x}/result'
  path.parent.mkdir()
  native_fixture(path,count=1)
  report=json.loads((path/'report.json').read_bytes())
  report['commands'][0]['name']='command-'+'x'*80+str(i)
  write(path/'report.json',report)
  seal(path)
  sources.append(path)
 catalog.add(sources)
 def pages(mod):
  before=None
  results=[]
  while True:
   r=mod.listing(32,False,before,({'level':['warning']},None,None))
   results.append(encode(r))
   if not r['more']:return results
   before=r['nextBefore']
 assert pages(old)==pages(catalog)
 for mod in [old,catalog]:
  sizes=[]
  def measure(item):
   text=encode(item)
   sizes.append(len(text))
   return text
  with patch.object(mod,'encode',measure):
   output=pages(mod)
  print(len(output),list(map(len,output)),len(sizes),sum(sizes))
 for mod in [old,catalog,catalog,old]:
  start=time.monotonic()
  for rep in range(100):pages(mod)
  print(round((time.monotonic()-start)*1000))
PY
```
