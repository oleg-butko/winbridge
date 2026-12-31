# Запуск локальной диагностики на .203, 31 декабря 2026

[План](../plans/efficiency-203.md) · [Ручная проверка](../plans/efficiency-203.html#startup-review) · [Выбор команды](efficiency-entry-203-2026-12-30.md)

## Результат

A — 86ebe525, B — 046a247f. При каждом запуске Python загружал модули
разбора HTML, попыток, тестов и сборок Cargo. Теперь команды загружают
соответствующие анализаторы при обращении к ним. Общий синтаксис аргументов
и форматы ответов сохранены. Повторные обращения используют стандартный
кеш модулей Python.

| Запрос | Модулей wb_diag до → после | Медиана до, мс | После, мс | Размер stdout, байт |
| --- | ---: | ---: | ---: | ---: |
| --help | 20 → 5 | 130,8 | 105,3 | 1252 |
| guide summary | 20 → 5 | 131,6 | 105,5 | 1311 |
| events с --level error --totals | 20 → 11 | 140,0 | 116,1 | 488 |
| investigate | 20 → 13 | 169,6 | 158,1 | 1100 |
| brief --agent 203 --compact | 20 → 5 | 287,5 | 234,3 | 12817 |

На запрос по истории тестов внутри investigate по-прежнему влияют размер
набора и наличие подробностей в SQLite. Для brief важна стоимость локальных
запросов Git. Выигрыш отложенной загрузки зависит от окружения. Измерения
охватывают новый процесс Python вместе с обёрткой runpy и чтением ответа.
Они не измеряют время Windows или внешнего инструментального вызова модели.

## Сверка поведения

Для каждой из 18 команд проверен один вызов каждой версии в отдельном
процессе на одинаковых входах. Коды завершения нулевые, stdout совпал
побайтно. Это выборочная проверка загрузки модулей. Остальные сценарии
проверяет test-wb.py.

- Справка и выбор проверок — guide summary, docs-map, check-plan с базой
  86ebe525 и компактный brief .203.
- Два отчёта @20261206-000748-e92d9795 и @20261229-131558-99a72601,
  индекс .203 и сохранённые файлы — summary, events, triage, catalog,
  investigate, test-history, test-review, test-diff и cost.
- Для index --with-tests каждой версии предоставлена собственная пустая
  временная папка с отдельным индексом. Рабочий индекс не изменялся.
- Для build-review использован сохранённый 20261230-145517-4d69fd53.
  Для attempt-view, attempts и watch --seconds 0 взяты две исторические
  квитанции из [примера](../guides/agent-diagnostics.md#сравнение-двух-попыток-обновления).
  Команды Windows не выдавались.

## Как повторить измерение

Запустить из checkout с доступными локальными ревизиями A и B и прежним
индексом .203. Обёртка открывает только извлечённые скрипты и явно задаёт
им один корень данных для чтения. Измерение не создаёт индекс.
Нужна неизменная рабочая копия. При отсутствии данных пропустите примеры
с @RUN и investigate. На каждый запрос сделан прогрев каждой версии,
затем пять серий ABBA, по десять измерений каждой версии. Проверяется
совпадение ответов на каждом вызове. Число байт brief зависит от состояния
Git и документов при повторе.

```bash
python3 - <<'PY'
from pathlib import Path
from statistics import median
import subprocess,sys,tempfile,tarfile,time
entry = """
import runpy, sys, pathlib, atexit
sys.path.insert(0, sys.argv.pop(1))
import wb_diag
wb_diag.ROOT=pathlib.Path.cwd()
atexit.register(lambda: print(sum(k.startswith('wb_diag.') for k in sys.modules), file=sys.stderr))
runpy.run_path(sys.path[0]+'/wb.py',run_name='__main__')
"""
run='@20261206-000748-e92d9795'
with tempfile.TemporaryDirectory() as name:
    arms={}
    for key,rev in [('A','86ebe525'),('B','046a247f')]:
        root=Path(name)/key
        with subprocess.Popen(['git','archive',rev,'scripts'],stdout=subprocess.PIPE) as proc:
            with tarfile.open(fileobj=proc.stdout,mode='r|') as files: files.extractall(root,filter='data')
            assert proc.wait()==0
        arms[key]=str(root/'scripts')
    for args in [['--help'],['guide','summary'],['events',run,'--level','error','--totals'],
                 ['investigate'],['brief','--agent','203','--compact']]:
        def call(key):
            start=time.monotonic()
            p=subprocess.run([sys.executable,'-E','-c',entry,arms[key],*args],capture_output=True,check=True)
            return p.stdout,int(p.stderr),(time.monotonic()-start)*1000
        expected,a,_=call('A')
        other,b,_=call('B')
        assert expected==other
        times={'A':[],'B':[]}
        for key in 'ABBA'*5:
            out,modules,ms=call(key)
            assert out==expected and modules==(a if key=='A' else b)
            times[key].append(ms)
        print(args[0],len(expected),a,b,*(round(median(v),1) for v in times.values()),flush=True)
PY
```
