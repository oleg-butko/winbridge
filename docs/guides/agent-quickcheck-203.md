# Проверка инструментов WinBridge за минуту

Нужны Debian, Python 3.11+ и полная история Git. Из корня проекта проверь
`git merge-base --is-ancestor 7f2b4452 HEAD`. Код выхода 0 означает, что
нужная версия есть. Затем запусти блок. Он создаёт временный тестовый
отчёт, читает Git и выводит только итоги. Windows не нужна.

```bash
PYTHONPATH=scripts python3 - <<'PY'
import json, subprocess, tempfile
from pathlib import Path
from wb_test_support import native_fixture, PRIVATE
from wb_diag.source_review import expand
if not __debug__: raise SystemExit('Запусти Python без оптимизации')

def wb(cmd, base=None):
    args = cmd.split() if isinstance(cmd, str) else cmd
    raw = subprocess.check_output(['python3', 'scripts/wb.py', *args], input=base)
    assert PRIVATE.encode() not in raw and len(raw) <= 8192
    return json.loads(raw), raw

with tempfile.TemporaryDirectory() as tmp:
    p = Path(tmp) / 'result'
    native_fixture(p, passed=False, count=30)
    a, x = wb(['triage', p, '--auto'])
    b, y = wb(['events', p, '--snapshot', a['snapshot'], '--actor', 'cargo', '--level', 'warning', '--totals'])
    assert a['facts']['failedCommands'] == 1 and a['signal']['phase'] == 'command-0'
    assert b['matched'] == 30 and not a['releaseValidated']
    print('command-0, 30 предупреждений. Набор / два ответа, Б', sum(f.stat().st_size for f in p.iterdir()), len(x)+len(y))

src = 'source --rev 19a5054f93 --path crates/transport '
assert wb(src+'connect deadline --map')[0]['files'][0]['path'].endswith('/pinned_local.rs')
assert wb(src+'BusyPipe --focus')[0]['selectedLines'] == 0
assert b'ERROR_PIPE_BUSY' in wb(src+'BusyPipe --terms')[1]
first, raw = wb(src+'ClientOptions --around 1')
full, x = wb(src+'ClientOptions --around 5')
delta, y = wb(src+'ClientOptions --around 5 --from-page', raw)
assert expand(first, delta) == full and len(y) < len(x)
print('BusyPipe → ERROR_PIPE_BUSY. Уточнение, Б', len(x), '→', len(y))
q, z = wb('source --rev 0ea5a659 --lines apps/worker/src/store/queue_control.rs:150-165 '
          '--lines crates/core/src/queue_control.rs:3-14')
assert q['selectedLines'] == 28 and len(q['blocks']) == 2 and q['next'] is None
print('Очередь. Два файла, один вызов, 28 строк, Б', len(z))
PY
```

| На .203 | Что проверить |
| --- | --- |
| 16 708 Б исходных файлов → 1 209 Б ответов | Одна команда упала. Предупреждения Cargo посчитаны отдельно на том же снимке. |
| 3 678 → 2 708 Б | Карта вывела pinned_local.rs первым. Поиск BusyPipe по частям нашёл ERROR_PIPE_BUSY. При расширении контекста экономия 970 Б, JSON восстановлен полностью. |
| 2 027 Б | Конец ветки и правило допуска получены вместе. |

Для сохранённого отчёта начни с `python3 scripts/wb.py triage ПУТЬ --auto`.
В `python3 scripts/wb.py source` используй `--map` для выбора файла, `--focus` для точных имён,
`--terms` при промахе, `--lines` для известного диапазона. Используй
`--from-page`, только если первая страница доступна. При потере контекста
повтори запрос без этого флага. Размеры относятся к выдаче, время поиска
и токены модели здесь не измеряются.
