# Store admission timing, .204, 29 ноября

Отдельная on-demand запись `WinBridge bootstrap Store timing` сообщает key,
generation, waitMs и heldMs для синхронного bootstrap admission. Store освобождается
до записи stderr; ошибка диагностического вывода игнорируется и не превращает
известный SQL COMMIT в ошибку updater. Никаких idle timers, новых grants, ожидания
под SQL или дополнительных authority проверок не добавлено.

12 portable bootstrap tests и Windows MSVC Clippy прошли. Реальный Store admission
проверен переходами79→5a и5a→26; оба завершились. Лог добавлен в stderr после
release, но извлечение его из live resident capture ещё не подтверждено: в
прочитанном supervisor stderr root22 событий Store timing не найдено. Это не
доказательство отсутствия admission и не измерение wait/hold. Сам log не является
подтверждением SQL reservation или успешной установки.
UI не менялся, повторная сборка frontend не требуется: используется verified
web-dist того же неизменённого frontend из e102 archive.

Реальное обновление TEST79→5a завершилось 29 ноября: root
22a76ac0-67a7-4a93-b71e-5d10e97d5026 historical/committed/error=null.
Actual connected source5a/full3d2a7cee, generation6cf25714-800e-40d4-be6b-dd39cc661f6a.
Все4 исходных complete task records/events/output сохранены точно; новая
fixturea475b098-6c3f-41bc-abc3-54206d1d921e succeeded0.
Native successor tracking b074f4e1 succeeded0. Это реально проверяет Store guard
в79. Ревью timing: SQL callback/checkpoints не изменены, Store освобождён до stderr;
ошибка вывода не меняет SQL outcome. Сам timing log в этом переходе ещё не выполнялся.
Production35 Standard save_and_exit остановился до cutover на broker Reserve
(45s timeout, outbox Prepared/rev0, Save не выдан). Штатный abort записал
failed_before_cutover; native362a1dbe подтвердил supervisor stopped/lease=null,
queue running/connected и точное сохранение1084 tasks/10747 output rows. Рабочий runtime/source62 не заменён.

Из stdout независимого diagnostic5e544f79 (исходный supervisor18156):

| Этап production35 | Время |
| --- | ---: |
| Проверка baseline runtime | 14.385s |
| Подготовка preimages | 28.662s |
| Подготовка исходников | 115.979s |
| Сборка кандидата | 47.595s |
| Проверка artifacts | 29.218s |
| Проверка candidate health | 87.226s |
| Проверка production support | 87.817s |
| Неуспешное ожидание reservation | около45s |

Это времена отдельных coordinator stages, не всё wall time caller. В этом
прогоне повторная сборка уже заняла меньше подготовки исходников и проверок.
Причина долгого Reserve ещё не установлена; не объявлять её исправленной
по одному recovery draft или успешной компиляции.

Последний TEST5a→26 и актуальные границы проверки сведены в
[итоговом отчёте29 ноября](updater-progress-204-2026-11-29.md).
