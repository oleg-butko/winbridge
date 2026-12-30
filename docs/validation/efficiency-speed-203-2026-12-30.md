# Стоимость проверки check-plan на .203, 30 декабря 2026

[План](../plans/efficiency-203.md) · [Ручная проверка](../plans/efficiency-203.html#planner-speed) · [Правила выбора](../guides/agent-diagnostics.md#подбор-проверок-по-изменениям-git)

## Результаты на Debian

A — 161b5510, B — 6f4d0883. Время в миллисекундах включает запуск Python.
Каждый ряд запускался отдельно в порядке A B B A на одной VM.

| Выборка | A₁ | B₁ | B₂ | A₂ | Среднее A → B | Запуски Git A → B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 14 CheckPlanTests | 3344 | 2194 | 2505 | 3527 | 3435,5 → 2349,5 | 643 → 385 |
| Все 166 test-wb | 5713 | 4867 | 4919 | 5536 | 5624,5 → 4893 | 643 → 385 |

На этой выборке среднее время сократилось на 31,6% и 13,0%.
Два повтора на версию дают ориентир. Более устойчивый показатель здесь —
258 исключённых запусков Git в процессе Python. Время одного рабочего запроса
check-plan и скорость Windows по этим данным оценить нельзя.

## Что изменилось и где проверять регрессию

1. В 58c53871 Git создаёт одну синтетическую исходную папку на класс.
   У каждого теста отдельная копия с собственными индексом, объектами и refs.
   В отдельной серии из 14 тестов A B B A получили 3608, 3321, 3184, 3872 мс.
   В этой серии B обозначает только 58c53871. Запусков Git стало 577 вместо 643.
2. В 6f4d0883 plan по-прежнему читает состояние заново. Расчёт recommend
   получает готовые слои изменений. В двух тестах отдельные правила проверяются
   без обращения к Git, а объединённые изменения проходят через wb.run и Git.
   Конфликты, скрытые изменения, необычные имена, пустые выборки, расхождение
   веток и слои индекса по-прежнему проверяются на реальных репозиториях.
3. В архиве B заменили только scripts/wb_plan_cases.py версией A.
   Все 14 прежних проверок прошли. Дополнительно сравнили полные словари
   plan обеих версий на одном временном репозитории с origin/main на HEAD.
   Совпали 22 из 22 случаев — чистое дерево, шесть одиночных контекстов
   и все вместе с health.rs, семь отдельных рискованных путей с health.rs,
   шесть файлов диагностики по одному и один неизвестный путь без health.rs.
   Перечни путей находятся в test_context_and_risk_only_add_obligations
   и test_extracted_diagnostics_still_require_cli_and_export.
4. Для новых правил отдельно проверять точный набор required и признак
   needsReview. Для новых источников данных добавить интеграционный случай
   с реальным Git. Совпадения числа тестов недостаточно для удаления сценария.

## Как повторить замер

Из корня checkout с обеими ревизиями, Python 3.13 и Git. Скрипт разворачивает
две временные копии без переключения ветки. Счётчик видит прямые запуски
git через subprocess в текущем интерпретаторе. Он не учитывает вложенные
процессы. Для второго ряда убрать аргументы '-k','CheckPlanTests'.

```bash
python3 - <<'PY'
import tempfile,subprocess,tarfile,time,re,sys
from pathlib import Path
runner="""
import sys,runpy,atexit
calls=[]
def hook(name,args):
 if name=='subprocess.Popen' and args[0]=='git':calls.append(1)
sys.addaudithook(hook)
atexit.register(lambda:print(len(calls)))
sys.path.insert(0,'scripts')
runpy.run_path('scripts/test-wb.py',run_name='__main__')
"""
with tempfile.TemporaryDirectory() as tmp:
 roots={}
 for arm,ref in [('A','161b5510'),('B','6f4d0883')]:
  d=Path(tmp)/arm
  roots[arm]=d
  with subprocess.Popen(['git','archive',ref],stdout=subprocess.PIPE) as p:
   with tarfile.open(fileobj=p.stdout,mode='r|') as a:a.extractall(d,filter='data')
   assert p.wait()==0
 ids=None
 for arm in 'ABBA':
  t=time.monotonic()
  r=subprocess.run([sys.executable,'-B','-c',runner,'-v','-k','CheckPlanTests'],cwd=roots[arm],capture_output=True,text=True)
  ms=round((time.monotonic()-t)*1000)
  assert r.returncode==0,r.stderr[-380:]
  current=sorted(re.findall(r'^test_\w+ .*? \.\.\. ok$',r.stderr,re.M))
  assert current and (ids is None or ids==current)
  ids=current
  print(arm,len(ids),r.stdout.strip(),ms,flush=True)
PY
```

## Стоимость входа в документы

В [плане](../plans/efficiency-203.md) история этапов перенесена в конец.
В [руководстве](../guides/agent-diagnostics.md) перед первым сценарием теперь
есть таблица задач, а описание docs-map доступно по ссылке из неё.
Размер префикса UTF-8 до первого символа заголовка «Работа из нескольких VM»
снизился с 3755 до 1204 байт, до «Начало сессии» с 2836 до 2228 байт.
Это оценка чтения с начала файла до нужного места. При чтении файлов целиком
экономии нет. Проверены наличие прежних строк и заголовков, уникальность
якорей заголовков и все 19 локальных переходов внутри двух страниц.
