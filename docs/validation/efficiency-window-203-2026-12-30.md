# Последние события и сводка за интервал · .203

30 декабря 2026 · [План](../plans/efficiency-203.html#window) ·
[Команды](../guides/agent-diagnostics.md) · [Предыдущие замеры](efficiency-compact-203-2026-12-30.md)

## D5 · Результаты

База 3d3573db, реализация 19f627e2. На .203 для трёх новых вопросов сначала
определены контрольные значения из исходных report.json и observations.jsonl
без импорта wb_diag. Затем проверены оба пути чтения через CLI в порядке ABBA.
Время указано в миллисекундах по монотонным часам, включая процессы Python,
чтение ответа и проверку результата. Размер включает заголовки stdout и курсоры.

| Вопрос | Вызовов A → B | Байт A → B | AB, мс A → B | BA, мс A → B |
|---|---:|---:|---:|---:|
| Какие три команды завершают отчёт full и каковы их коды? | 1 → 1 | 4 206 → 856 | 144 → 155 | 148 → 167 |
| Какие три последние записи running предшествуют успеху? | 2 → 1 | 1 537 → 1 066 | 274 → 143 | 242 → 127 |
| Сколько исходов каждого типа у supervisor за 15 секунд и каковы крайние отметки? | 2 → 1 | 15 803 → 864 | 278 → 120 | 242 → 116 |

1. У runner в @20261229-092314-7ebbaf3d 43 записи. Последние три —
   updater-unstarted-recovery-cli, desktop-build, desktop-warm-build, коды 0.
   A получил все команды через --compact --limit 100. B использовал --tail 3.
   Экономия текста здесь сопровождалась небольшим ростом времени.
2. В test-store-retry-cross-watch-observed 85 полных строк. У строк 82–84
   outputSequence равен 16. A получил summary и запросил последние четыре
   строки с привязкой к snapshot. Такой выбор работает на этом журнале с одной
   терминальной записью. B выбрал --status running --tail 3 независимо от
   расстояния до последней записи. Сверены номера, время и последовательность.
3. В том же full для updater-unit-tests и префикса supervisor:: от 09:34:45
   включительно до 09:35:00 UTC исключительно получено 66 ok
   (1798536885032–1798536898793 мс Unix) и 20 ignored (1798536889053–1798536889217).
   A прочитал все страницы --compact --limit 100 с фильтрами, B использовал
   --count-by status. Учитывается время поступления результата. Для счётчиков
   за целый прогон без границ времени достаточно test-review.

Проверка измеряет стоимость конкретных запросов. Эти журналы уже использовались
раньше с другими вопросами. Сверка по исходникам выполнена автором инструмента,
независимая сессия другого агента и измерение токенов остаются открытыми.
Отдельно подтверждено совпадение прежнего контрольного SHA-256 для 343
ответов и ошибок. ZIP на 19f627e2 имел dirty=false.

## Как повторить

На .203 из корня репозитория выполнить в Python 3 при наличии сохранённых
входов и подробного индекса этого прогона. Исходный отчёт читается из HGFS,
измеряемые запросы к Windows-отчёту используют локальный индекс. Для теста с
другим отчётом заново выбрать диапазон и проверить исходные данные.

```python
from datetime import datetime
from pathlib import Path
import json,collections,subprocess,time
ref='@20261229-092314-7ebbaf3d'
report=Path('/mnt/hgfs/shared/WinBridge/updater-dev',ref[1:],'result/report.json')
commands=json.loads(report.read_text(encoding='utf-8-sig'))['commands']
log='.winbridge/installed-update-preflight-203/test-store-retry-cross-watch-observed/observations.jsonl'
records=[json.loads(s) for s in Path(log).read_bytes().splitlines()]
start,end='2026-12-29T09:34:45Z','2026-12-29T09:35:00Z'
def ms(s):
    return int(datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()*1000)
c=next(x for x in commands if x['name']=='updater-unit-tests')
times=collections.defaultdict(list)
for t in c['testArrival']['results']:
    at=ms(c['startedAt'])+t['atMs']
    if t['name'].startswith('supervisor::') and ms(start)<=at<ms(end):
        times[t['outcome'].lower()].append(at)
expected={k:(len(v),min(v),max(v)) for k,v in times.items()}
print(expected)
def measure(case,new):
    n=size=0
    def cli(*args):
        nonlocal n,size
        raw=subprocess.check_output(['python3','scripts/wb.py',*args])
        n+=1
        size+=len(raw)
        return json.loads(raw)
    before=time.monotonic()
    if case==1:
        args=[ref,'--actor','runner']
        if new:args+=['--tail','3']
    elif case==2:
        args=[log,'--status','running']
        if new:args+=['--tail','3']
        else:
            summary=cli('summary',log)
            args+=['--snapshot',summary['snapshot'],'--lines',str(summary['records']-3),str(summary['records'])]
    else:
        args=[ref,'--phase','updater-unit-tests','--test-prefix','supervisor::','--since',start,'--until',end]
        if new:args+=['--count-by','status']
    if not new:args+=['--compact','--limit','100']
    rows=[]
    cursor=[]
    for _ in range(20):
        page=cli('events',*args,*cursor)
        if not cursor:args+=['--snapshot',page['snapshot']] if '--snapshot' not in args else []
        rows.extend(page.get('common',{})|r for r in page['events'])
        if not page['nextCursor']:break
        cursor=['--cursor',page['nextCursor']]
    assert not page['nextCursor']
    if case==1:
        assert [(r['phase'],r['exitCode']) for r in rows[-3:]]==[(c['name'],c['exitCode']) for c in commands[-3:]]
    elif case==2:
        assert [(r['line'],r['atMs'],r['outputSequence']) for r in rows[-3:]]==[
            (i,r['atMs'],r['outputSequence']) for i,r in enumerate(records,1) if r['status']=='running'][-3:]
    else:
        if new:
            actual={r['status']:(r['count'],r['earliestMs'],r['latestMs']) for r in rows}
        else:
            groups=collections.defaultdict(list)
            for r in rows:groups[r['status']].append(r['atMs'])
            actual={k:(len(v),min(v),max(v)) for k,v in groups.items()}
        assert expected==actual
    print(case,new,n,size,round(1000*(time.monotonic()-before)))
for case in range(1,4):
    for new in (False,True,True,False):
        measure(case,new)
```
