# Roadmap WinBridge

2026-11-25/.204: устранён normal IPC дефект (1MiB/worker10s вместо private64KiB/3s),
actual Windows4 transport regressions прошли. Production сохранён и восстановлен
к CE после явного offline rollback, текущая база задач сохранена. Старый cold actor
не обновляет собственный код из incoming ZIP: run11 получил3s timeout. Подготовлены
fresh fixed test baseline и новый launcher, Windows10 unit tests прошли;
ранний VerifyingLocal recovery ещё требует actual приёмки. Одноразовый Explorer
bootstrap выполнен: launcher2948/run12 connected; идёт D1024→2de с2MiB output.
Production CE сейчас работает, пока не менялся. Наблюдатель16 tests
и native readonly проверки теперь показывают свежий root/реальную latched ошибку
при закрытом IPC, без ложного успеха или повторения Start.
[Точная точка и пакет](handoff.md#готов-следующий-ручной-bootstrap-ожидается-пользователь).

2026-11-25/.204: Debian оператор prepare/Start/observe/resume прошёл реальное
обновление отдельного runtime и восстановление наблюдения после SIGTERM;
native engine не менялся. Следующее — self-hosted прогон при установке рабочего
runtime с cold restart fix. Fixture direct-command policy остаётся запрещающей.
[Результат и пределы](validation/installed-update-operator-204-2026-11-25.md).

2026-11-25/.204: Windows helper failure→abort→GUI update→возврат прежнего snapshot
прошли с сохранением новых задач и форм. Cold restart упрощён до matching journals,
held store locks и пустого activation Job, проверен отдельно. Следующий практический
шаг — переиспользуемый Debian оператор Start/observe/resume. Общий recovery framework
и отдельный rollback engine отложены. [Доказательства](validation/helper-build-recovery-204-2026-11-25.md).

**Два последовательных ordinary update одной тестовой установки без cold restart
прошли на .204:**4da→ce→3c, тот же launcher run5, затем подтверждён stop всей цепочки.
[Подтверждения, ревью и времена](validation/successive-installed-updates-204-2026-11-24.md).
Следующие этапы: production recovery с сохранением config/history, общий production
operator, затем оптимизация по измерениям. Эти этапы ещё не завершены.

24 ноября: **полный installed GUI update на .204 прошёл** (50440aba→9475fc0b),
включая всё состояние формы, историю, tray/quit и остановку successor через
тот же launcher. [Квитанции и измерения](validation/installed-gui-update-204-2026-11-24.md).
Рабочий runtime не менялся. Settings rejection/abort и сквозной protocol2
recover также прошли: [отказ](validation/installed-update-refusal-204-2026-11-24.md),
[восстановление и времена](validation/test-launcher-recovery-204-2026-11-24.md).
Актуальный main/ce прошёл full Linux/Windows и обычный installed GUI cycle:
[приёмка](validation/installed-main-ce59138-204-2026-11-24.md).
**Рабочий переход523→ce на .204 прошёл**: committed/worker_confirmed/keeper,
конфиг и история сохранены, новая задача успешна.
[Подтверждения и времена](validation/production-update-204-2026-11-24.md).
Следующие улучшения — скорость замены и более общий production recovery;
неизвестные исходы не перезапускать автоматически.

Текущая установка, принятые Windows-задачи и точки продолжения описаны
в [handoff](handoff.md). Квитанции прошлых прогонов и исходные критерии
этапов сохранены в [истории roadmap](history/updater/roadmap-through-2026-11-21.md).

## Текущий приоритет — самообновление

23 ноября: первая версия test launcher готова и проверена на .204.
Один ручной запуск, затем cold cycle, Standard→stop successor/keeper и ещё
один cold cycle обновлённой версии выполнены из Debian. Слот свободен;
работающий launcher оставлен для следующих updater проверок.
[Квитанции и ревью](validation/test-launcher-204-2026-11-23.md).

Рабочий Standard-переход от `14a8f679` к `67d33425` подтвердил замену
runtime, сохранение истории, новое подключение worker и фоновый Desktop.
Следующая рабочая попытка `67d33425 → 796e09c2` остановилась до замены runtime
при неподтверждённом выходе Desktop. Рабочая установка восстановлена на
`6f83b4ad` с новым журналом и стабильным путём. Исходные каталоги и журналы
сохранены в локальном архиве и проверены. Перед следующим рабочим переходом
нужно проверить свежую правку согласования Exit на тестовой установке.
[Текущее состояние и квитанции](handoff.md#подготовка-восстановления-рабочей-установки).

Порядок работы в режиме без ручных команд на Windows:

1. Проверять Save/Exit и восстановление формы на точных бинарниках в
   изолированном GUI-сценарии после Windows full. Публиковать исход
   и подтверждение завершения тестовых процессов. [Результаты и текущий прогон](handoff.md#windows-full-и-saveexit-для-875ca1f1).
2. Измерить CPU Active worker и Desktop по отдельности. Проверить эффект
   изменений при пустой очереди, открытом окне и в tray.
   [Замеры и изменения](analysis/updater-idle-cadence-203-2026-11-18.md).
3. Выбрать самые долгие нативные тесты по фактическому времени.
   Сокращать повторную подготовку при сохранении проверок владения,
   восстановления и совместимости. [Профили](guides/updater-development.md).
4. Следить за местом перед сборками. Убирать воспроизводимые кэши завершённых
   прогонов после проверки, что их больше не используют.
   [Хранение и отчёты](validation/validation-storage.md).

Полный сценарий замены runtime проверяется отдельно от full и GUI-гейта.
Основания, этапы U0–U4 и предыдущие проверки находятся в
[плане самообновления](plans/worker-self-update/README.md).
Команды оператора собраны в [руководстве](guides/installed-updates.md).

## Завершено — первая версия launcher тестового worker

Один раз запустить launcher в сеансе Windows, затем из Debian запускать и
останавливать тестовый worker на 1144 между прогонами апдейтера. Первая версия
обеспечивает холодный старт в одном `runtime-test` и подтверждает завершение
перед повторным запуском. [План и проверка готовности](plans/worker-self-update/test-launcher.md).

Проверено явное восстановление неудавшегося тестового обновления:
launcher `recover` → архив всего закрытого runtime → существующий initializer
→ следующий start. Это отказ от тестовой попытки с сохранением журналов,
а не возобновление транзакции. Native unit tests и сквозная Windows приёмка
protocol2 прошли, включая missing successor/empty Job после startup deadline.
Run8 архивирован; новый launcher запущен и провёл два цикла без нового ручного запуска. [Контракт](plans/worker-self-update/test-launcher.md#восстановление-незавершённого-теста-проверено-24-ноября).

## Остальные направления

- Этапы 0–7 завершены. Проверки по каждому этапу доступны в
  [архиве этапов](done/stage0-7/README.md), а возможности повседневной работы
  описаны в [руководстве пользователя](user-friendly-guide-v1/README.md).
- Долгосрочный переход A0–A9 отложен до возврата к архитектурному плану.
  В нём сохранены последовательность внедрения и результаты этапов.
  [План Actor Model и FSM](plans/architecture-transition/README.md).
- Устройство системы, границы компонентов и контракты остаются в
  [архитектуре](architecture.md).
