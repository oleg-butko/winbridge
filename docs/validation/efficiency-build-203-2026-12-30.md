# Повторная сборка и кэш Cargo · .203

30 декабря 2026 · [План D1–D5](../plans/efficiency-203.html#build-review) ·
[Команды](../guides/agent-diagnostics.md) · [Почему проверяем сборки](efficiency-slowdowns-203-2026-12-30.md)

## Что измерено на Windows

Взяты те же 12 успешных full и два updater-dev из предыдущего отчёта.
На .203 читались только сохранённые result. Для каждой команды проверены
счётчик freshArtifacts и упорядоченный список rebuiltArtifacts по исходным
compiler-artifact в stdout. Дополнительно отдельный разбор JSON без wb_diag
сверил суммарные количества и повторы. В обоих updater-dev у двух команд
запуска готовых тестов нет записей компилятора. Они не участвуют в подсчёте.

В каждом full при повторном warm-workspace-build все 134 сообщения
об артефактах имели fresh=true. Медиана этой команды 1,627 с. В первом
из двух updater-dev все 2 567 наблюдений компилятора отмечены fresh.
Во втором 2 546 fresh и 21 повторно или впервые собранный артефакт.
Флаг fresh=false сам по себе не раскрывает причину компиляции.

### Одно имя цели и разные сборки

В full 20261230-145517-4d69fd53 для winbridge_worker_runtime три варианта.
В initial-workspace-build и worker-installed-management совпали имя пакета,
цель, тип, собственные features и профиль. Выходные файлы различались.
Обе сборки включали bundled-sqlite и update-validation. При выполнении
worker-test-launcher включён только bundled-sqlite. У winbridge_update_runtime
в последнем варианте нет ни одной из этих двух функций.

Сравнение двенадцати full по полным наборам артефактов каждой команды.
В столбцах указаны число прогонов и медиана времени команды в секундах.
Внутри каждого столбца для данной команды совпали все наблюдаемые варианты
и признаки fresh. Время охватывает также работу runner и тестов.

| Команда | Ни одна runtime-библиотека не пересобрана | Только worker-runtime | Обе runtime-библиотеки |
|---|---:|---:|---:|
| initial-workspace-build | 2 / 16,079 | 7 / 33,260 | 3 / 59,206 |
| worker-installed-management | 3 / 43,524 | 6 / 126,773 | 3 / 123,207 |
| worker-test-launcher | 3 / 8,615 | 6 / 29,881 | 3 / 56,325 |

У worker-installed-management в группе с одной пересобранной библиотекой
время варьировалось от 67,388 до 175,383 с. По этим данным нельзя вывести
стоимость отдельной библиотеки. Исходные коммиты, содержимое кэша и нагрузка
диска не зафиксированы как одинаковые.

Во всех 12 full у пяти исполняемых целей наблюдалось по одной дополнительной
команде сборки с теми же видимыми полями и выходными путями. После
initial-workspace-build файлы winbridge-update и winbridge-bridge-fixture
встречаются в updater-publication-journal, а winbridge-worker,
winbridge-fixture и winbridge-test-launcher — в worker-runtime-startup.
В обоих updater-dev таких совпадений нет. У winbridge-test-launcher отдельно
есть сборка тестового исполняемого файла с другим профилем.

### Повтор на .203

```bash
D=/mnt/hgfs/shared/WinBridge/updater-dev
names=(20261229-004457-23140f59 20261229-011019-0ce225d0 20261229-034902-9e6ec332
       20261229-092314-7ebbaf3d 20261229-112643-54392560 20261229-131558-99a72601
       20261229-155629-662cc5fa 20261229-185806-27e0e783 20261230-072207-8262faee
       20261230-074603-f69f44ca 20261230-133802-29864887 20261230-145517-4d69fd53)
runs=()
for name in "${names[@]}"; do runs+=("$D/$name/result"); done
python3 scripts/wb.py build-review "${runs[11]}" --target winbridge_worker_runtime
python3 scripts/wb.py build-review "${runs[@]}" --phase initial-workspace-build
python3 scripts/wb.py build-review "${runs[@]}" --phase worker-test-launcher
```

Для initial-workspace-build один групповой запрос дал 1 400 байт stdout
за 6,518 с. Двенадцать последовательных запросов той же команды по одному
источнику дали 8 031 байт за 8,673 с. Одна пара замеров с чтением HGFS,
сначала общий запрос. Каждый вариант заново читал двенадцать источников.
Время не включает анализ ответов агентом.

## Контрольные сборки на Debian

Выполнены локально с --locked --offline и CARGO_INCREMENTAL=0 в штатном target.
Кэш не очищался. Перед первой серией доступно 46 683 107 328 байт.
Перед второй — 46 682 079 232, перед третьей — 45 767 589 888 байт.
Windows здесь не собиралась и не запускалась. Cargo test выполнялся только
с --no-run. Сборка проверяет повторное использование артефактов, приёмка
поведения программ в эти измерения не входит.

### Смена функций

Временная копия 933309e4, отдельный Git-коммит фикстуры. A — winbridge-worker
--lib с полным набором функций валидации из профиля. B — тот же пакет с
--bin winbridge-test-launcher и --features bundled-sqlite. Для A и B
результаты сравнивались внутри серии, без предположения о пустом кэше.

| Порядок | A | A | B | B | A | B |
|---|---:|---:|---:|---:|---:|---:|
| Время, с | 80,925 | 0,247 | 26,549 | 0,250 | 0,256 | 0,261 |
| fresh=false | 16 | 0 | 7 | 0 | 0 | 0 |

Оба варианта могут сосуществовать в кэше. При возврате к A и B компиляция
не повторилась. Такой результат не исключает пересборку при изменении
исходных файлов, флагов, окружения или каталога.

### Совпадающие выходные пути

На 3156e5f7 сравнили W (cargo build --workspace) и T (cargo test --no-run
для update_runtime_startup). У обоих одинаковые явные функции WinBridge.
В [controller](../../apps/controller/Cargo.toml) и
[controller-runtime](../../crates/controller-runtime/Cargo.toml)
включена io-std для Tokio. У сборки workspace она видна и в Cargo JSON.
В изолированном T у Tokio этой функции нет. Это подтвердили cargo tree
для Debian и x86_64-pc-windows-msvc и все 12 пар Windows
initial-workspace-build / worker-runtime-startup. На Debian при сравнении
деревьев также различалась функция std у bitflags.

| Порядок | W | W | T | T | W | T |
|---|---:|---:|---:|---:|---:|---:|
| Время, с | 64,775 | 0,358 | 29,458 | 0,291 | 0,359 | 0,250 |
| fresh=false | 22 | 0 | 9 | 0 | 0 | 0 |
| Начало SHA-256 файла worker | d63221bf66a7 | d63221bf66a7 | 5cbbf898a669 | 5cbbf898a669 | d63221bf66a7 | 5cbbf898a669 |

На 6e60bf6f добавили X — тот же T с разовой функцией tokio/io-std.
У W, T и X совпали package_id, features, profile и filenames самого
winbridge-worker. Сразу после каждого вызова проверялись признаки fresh
по stdout и байты по пути executable. Собранные файлы не запускались.

| Вариант | Первый вызов, с / fresh=false | Второй вызов, с | Возврат после переключения, с | Начало SHA-256 worker |
|---|---|---:|---:|---|
| W | 4,881 / 10 | 0,422 | 0,417 и 0,337 | f154e2f986de |
| T | 2,396 / 6 | 0,226 | 0,290 | 5576fb213922 |
| X | 28,656 / 8 | 0,236 | 0,263 | 542395667d7d |

Порядок WWTTXXWTXW. При всех повторных вызовах в серии fresh=false
не встретился. Возврат к каждому варианту восстанавливал его содержимое
по тому же пути. Первые вызовы нельзя использовать для оценки экономии
между сериями, так как успели измениться SHA и кэш. Добавление io-std
не объединило варианты на Debian. Причина каждого решения Cargo о сборке
на Windows по этим данным не установлена.

### Как воспроизвести W, T и X

Выполнять на Debian для изолированной проверки сборки. Убедиться, что
нет другой сборки и работающих программ из target, проверить свободное
место. Команды обновляют локальные файлы сборки, без запуска тестов.
Действующие профили и файлы поставки не изменять.

```bash
set -euo pipefail
export PATH=/home/user1/.local/bin:$PATH CARGO_INCREMENTAL=0
features=winbridge-worker/bundled-sqlite,winbridge-worker/update-validation,winbridge-update/bundled-sqlite,winbridge-update/update-validation
for mode in W W T T X X W T X W; do
  flags=$features
  case "$mode" in
    W) args=(build --workspace) ;;
    T) args=(test --no-run -p winbridge-worker --test update_runtime_startup) ;;
    X) args=(test --no-run -p winbridge-worker --test update_runtime_startup)
       flags=$features,tokio/io-std ;;
  esac
  echo "$mode"
  time cargo "${args[@]}" --locked --offline --features "$flags" --message-format=json |
    python3 -c 'import json,sys; print(sum(1 for line in sys.stdin if (x:=json.loads(line)).get("reason")=="compiler-artifact" and not x["fresh"]))'
  sha256sum target/debug/winbridge-worker
done
```

### Решение и передача

Не очищать общий кэш, не снимать проверки и не менять функции рабочего
пакета по итогам этой выборки. Для .205 следующий эксперимент — в отдельной
ветке снять сведения Cargo о причинах пересборки для конкретных целей
на одинаковых исходниках. Сравнить повтор W, повтор T и чередование W/T
с тем же набором зависимостей. Записывать хеш worker после каждого шага.
Разбирать причину только у цели, которая снова выдаёт fresh=false после
прогрева. Проверить тип сборки, изменение зависимостей, исходников и
build identity. Для вывода о выигрыше сравнить время полного цикла,
исходы обязательных тестов и доказательства идентичности поставляемого
EXE. В Windows соблюдать правила агента и закреплённые пути. Этот отчёт
не является указанием на запуск или замену установленной версии.
