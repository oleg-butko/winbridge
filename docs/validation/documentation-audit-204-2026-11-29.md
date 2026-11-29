# Аудит актуальности документации, .204, 29 ноября2026

Проверка выполнена после итогового checkpoint45dff65e. Задача — согласовать
инструкции и текущие описания с исходниками и подтверждённой приёмкой, начиная
с AGENTS.md. Runtime, конфиги, журналы, firewall и Windows процессы не менялись;
новые Windows прогоны не запускались.

## Охват

Проверены инструкции агента, README/index, архитектура/структура/UX, component
README, действующие guides/reference, вводное v1 руководство и основной план
U0–U4. Версии/лимиты/инструменты сверены с Cargo/protocol/core/transport,
MCP catalog и CLI, initialization scripts и прежними native receipts.
Локальные файловые ссылки проверяются по всему Markdown дереву; это не
повторное исполнение всех исторических gate или проверка внешних сайтов.
Датированные отчёты остаются доказательствами только своих исходников и режимов.

## Обнаружено и исправлено

| Раздел | Устаревшее или опасное утверждение | Исправление |
| --- | --- | --- |
| AGENTS.md | transport/platform/Desktop — будущие; TypeScript generation ещё впереди; нет актуальных runtime facades и приоритетов работы | Описана реализованная структура, updater и metadata-free runtime crates; отражены уже принятые правила: рабочий результат, review после этапа, experiments отдельно, existing launcher вместо повторных ручных команд. Сохранены safety/ownership/permissions. |
| README | «Actual bridge не подключён», «public install off», установлен source48; текущий этап Main31 и dev updater26 | Текущие точки — handoff/roadmap; API реализован, но новый Save/Exit и production rollout pending. Релизные пакеты названы историческими; ручная установка отделена от обычного обновления. |
| architecture | Почти500 строк хронологии вперемешку с архитектурой и старыми installed/schema/pending | Прежний документ сохранён целиком; новый описывает действующие компоненты, ownership, multi-controller, transport, journal, source/build, updater и UI. Точная readiness остаётся в handoff. |
| structure | App version0.1.0, неполные зависимости protocol и отсутствующие runtime/update packages | App0.2.0, wire1/request2, worker journal19/updater27 и config schemas разделены; source-aware metadata не возвращается в общую библиотеку. |
| Основной U0–U4 план | Старые «bridge впереди/install off» выглядят текущим планом | Хронология и исходные критерии сохранены; на входе текущая таблица реализации/приёмки и ближайшие обязательные этапы. |
| worker-update-preparation | Автоустановка, shutdown, agent entry «не реализованы»; planner runtimeUpdateReady:false трактуется глобально | Текущий operator/API и readonly scope; старый U0 документ в истории. Planner false не объявляет весь updater отсутствующим. |
| installed-updates | Восстановление production предлагает новый task journal, оставляя старые задачи только в архиве | Откат EXE сохраняет актуальную task DB/весь output. TEST reset и явная recovery pair имеют отдельный scope; это не стандартный rollback production. |
| installed operator | При внешнем Job всегда предлагается ручной restart; old helper recovery/native gates названы pending | Existing launcher — основной независимый путь; ручной initial start остаётся резервным. Историческая приёмка и нынешний отказ production35 разделены. |
| MCP | Установленный0.1.1/native multi-controller pending; нет новых семейств tools | Multi-controller main/native evidence, fenced/readiness/operations и отдельный installed-update Inspect/Start/Observe. Локальный update-abort не объявлен командой agent API. |
| Component README/attention/companion | Tray/popup/sound/settings/history/MCP обещаны на будущих этапах | Реализованные возможности и звук off по умолчанию; исторические S1/S5 gates не считаются текущими установленными builds. |
| Journal recovery | Текущая установленная schema6/candidate12 | Исходный scope11/12 назван историческим; точная поддерживаемая schema19 и отдельная updater27 берутся из кода, inspection не мигрирует. |
| Recovery pair | Windows gate «ещё ожидается» | Ссылка на завершённый A2.4.2b gate14 октября; процедура task recovery отделена от update rollback. |
| Shared/examples/build storage | Import/snapshot binding ещё впереди; старый free-space назван последним | Реализованные import/delta/resume и source binding; measurements датированы; описаны текущие owned cache/retention scopes. |
| Updater config example | Readonly schema3 может восприниматься как установленный config | Явно обозначено отсутствие installation policy; installed initializer создаёт schema4. Примером не перезаписывать working config. |
| Вводное руководство v1 | Ручной self-build и замена EXE обязательны, автообновления нет | Сценарий10 октября назван историческим; текущий путь — Debian operator/launcher. |
| Навигация | В validation якобы только инструкции; на первом плане checkpoint25 октября; updater guides не все перечислены | Различаются инструкции и dated receipts; актуальные guides перечислены, текущий checkpoint и этот audit доступны из index. |

## Что сохранено

- Архивы содержат прежние architecture, U0–U4 plan и readonly preparation целиком,
  с перенастроенными относительными ссылками. Они включены в history index.
- Исторические отчёты, pins и критерии не заменены утверждением, что всё готово.
  Их конкретные «pending» относятся к дате записи.
- Режим updater-dev остаётся default; full/Main33/ownership gates не ослаблены.
  Worker/current TEST/production status по-прежнему определяется handoff и
  актуальными readonly observations, а не одним version0.2.0.
- Документационный аудит не доказывает native Save/Exit/ACK-loss и не завершает
  оставшийся updater план. Следующая работа — [roadmap](../roadmap.md).

## Проверки

- npm run check:scaffold прошёл:528 Markdown files, локальные файловые ссылки,
  config/task examples и согласованная app version0.2.0.
- Дополнительная проверка Markdown anchors выявила одну старую ссылку из
  исторического checkpoint на исчезнувший раздел текущего handoff; ссылка
  направлена на сохранённый раздел того же исторического документа. Повторная
  проверка anchors по всем528 файлам не нашла недостающих разделов.
- Все действующие guides присутствуют в docs/README.md.
- capture_sources(): code revision5a4936e35b6227b0517d8e0e5a90d51f1286a8b9,
  dirty=false,1255 executable input files; правки не меняют код или installable
  source inputs. Windows сборка для документации не нужна.
- Блоки AGENTS «Работа с файлами и безопасностью»/«Исполнение и достоверность»
  совпадают с прежней версией побайтно. Разрешения на system/firewall/cleanup,
  правила backup и ownership не расширены.
- Journal constants19/27 и readonly example3/installed initializer4 сверены
  с исходниками. git diff --check выполнен; в изменениях только Markdown.

Внешние URL и повторное исполнение всех датированных Windows gates в этот аудит не входят.
