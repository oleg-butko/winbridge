# Адресное чтение и подсчёт событий на .203, 30 декабря 2026

[План](../plans/efficiency-203.md) · [Ручная проверка](../plans/efficiency-203.html#guide-totals) · [Фильтры и ограничения](../guides/agent-diagnostics.md#итоги-без-строк)

Версия 7c39d1cc. Все запросы локальные, по прежним записям .203.
Они не устанавливают состояние текущей установки и не подтверждают выпуск.

## Какой запрос выбрать

1. Нужны только количество, уровни и время — events --totals.
   Нужна разбивка по акторам — --count-by actor. Нужны имена упавших
   тестов — сразу events с --actor libtest --level error. Если сводка уже
   получена, для детализации передать её snapshot через --snapshot.
2. Если смысл фильтров знаком, пропустить чтение руководства. Иначе
   `python3 scripts/wb.py guide totals` выдаёт 2326 байт. Список из 40 тем
   занимает 2469 байт, весь файл 110257 байт. Для одной темы список можно
   пропустить. Внутри CLI локальный файл читается целиком. Это экономия
   переданного текста, количество токенов конкретной модели не измерялось.
3. При добавлении раздела обновить TOPICS в scripts/wb_diag/guide.py.
   Запустить `python3 scripts/test-wb.py -k GuideTests` из checkout.
   Склейка тел всех тем в порядке списка должна восстановить Markdown
   побайтно. Для данного файла приняты заголовки уровней 1–3 и блоки
   с тройными обратными кавычками с начала строки. При смене структуры
   проверить разбор. В архиве сборки docs отсутствует.

## Пять проверок на сохранённых источниках

Размеры stdout в байтах с переводом строки. Колонка «Строки» включает
все страницы с лимитами по умолчанию. Для вопроса о количестве и времени
важнее сравнивать с уже доступным --count-by level, которому во всех
пяти случаях тоже хватило одного вызова.

| Отбор | Событий | Страниц | Строки | --count-by level | --totals |
| --- | ---: | ---: | ---: | ---: | ---: |
| Наблюдения running | 251 | 13 | 56080 | 699 | 495 |
| Команды runner в full | 43 | 3 | 7089 | 595 | 482 |
| Ошибки updater-dev | 3 | 1 | 854 | 601 | 488 |
| Те же ошибки с 1 декабря UTC | 2 | 1 | 790 | 601 | 488 |
| Предупреждения и ошибки cargo в full | 0 | 1 | 439 | 478 | 454 |

Для running объём уменьшился на 29,2% относительно группировки.
Для пустого ответа обычная выдача короче сводки на 15 байт.
Проверка гипотезы о пропавшей ошибке требует сравнить два запроса.
В первой сводке updater-dev одна запись без времени, во второй она попала
в excludedUnknownTime. Две сводки вместе занимают 976 байт против 1202
при группировке. Для установления имени теста подходит прямой запрос
с --actor libtest --level error. На этом снимке есть одно такое событие
в updater-unit-tests. Три ошибки в журнале не означают три упавших теста.

## Сверка ответов

Нужны существующий индекс .203 и локальный журнал из примера. При отсутствии
источника остановиться, не запускать заново Windows. При изменении индекса
проверить снимки, размеры могут отличаться. Скрипт сверяет счётчики,
диапазон времени и полноту со всеми страницами на одном snapshot.

```bash
python3 - <<'PY'
import json, subprocess
from collections import Counter
def run(*args):
 raw=subprocess.check_output(['python3','scripts/wb.py','events',*args])
 return json.loads(raw),len(raw)
for args in [
 ['.winbridge/installed-update-preflight-203/test-headless-cold-standard-observed/observations.jsonl','--status','running'],
 ['@20261229-131558-99a72601','--actor','runner'],
 ['@20261206-000748-e92d9795','--level','error'],
 ['@20261206-000748-e92d9795','--level','error','--since','2026-12-01T00:00:00Z'],
 ['@20261229-131558-99a72601','--actor','cargo','--level','warning','--level','error']]:
 t,size=run(*args,'--totals')
 opts=args+['--snapshot',t['snapshot']]
 groups,gs=run(*opts,'--count-by','level')
 assert {r['level']:r['count'] for r in groups['events']}==t['levels']
 cur=[]; pages=total=0;rows=[]
 while True:
  r,n=run(*opts,*cur)
  for k in ['matched','coverage','excludedUnknownTime','unknownLevelInScope','snapshot','live']:assert r[k]==t[k]
  pages+=1;total+=n;rows+=r['events']
  if not r['nextCursor']:break
  cur=['--cursor',r['nextCursor']]
 times=[r['atMs'] for r in rows if r['atMs'] is not None]
 assert len(rows)==t['matched'] and t['levels']==Counter(r['level'] for r in rows)
 assert (min(times,default=None),max(times,default=None),len(rows)-len(times))==(t['earliestMs'],t['latestMs'],t['unknownTime'])
 print(len(rows),t['unknownTime'],t['excludedUnknownTime'],pages,total,gs,size)
PY
```

## Совместимость и память

С d0694408 сравнены 55 сериализованных страниц трёх источников, в том числе
курсоры, --compact, --group, --count-by level, --tail, временной фильтр,
фильтр ошибок и для наблюдений --timeline и --changed any. Различий нет.

Контрольный опыт с tracemalloc на Debian. После загрузки снимка full
создан список из 50000 ссылок на первое событие. Измерен пик дополнительных
выделений Python внутри query.page за один вызов, включая расчёт размера
ответа. Для --count-by level получено 845933 байта на d0694408 и 446277
на 7c39d1cc после исключения копирования среза. Для --totals получено
2888 байт. Сводка обновляет счётчики при обходе без списка совпадений.
Это искусственная нагрузка. Объём самого снимка, чтение журнала, парсинг
и память процесса в оценку не входят.
