# Main33: два последовательных обновления подтверждены

2026-11-05/.205. Независимый аудит завершил проверку сохранённого Windows run
`20261104-144804-2a1f32ce`, task `59cc0fca-c714-4165-b12b-35aeca2d4af2`.
Новых Windows tasks, сборок, обновлений runtime или повторов Start не было.
Native task завершился succeeded/exit0 ещё 2026-11-04; прежняя запись running
в handoff была незавершённым checkpoint. Первый audit отказал после успешного
исполнения native body; исходный отказ и материалы сохранены.

## Исправления независимого reader

1. Main33 ожидает ровно42 passed/1 ignored в `finalization-model-ledger`.
   Дополнительный `existing_owner_checks_finalization_history_before_changing_epoch`
   добавлен в3cd19c3 и присутствует в frozen source и actual log. Main32 сохраняет
   ровно41; прежние Main30/31 defaults и единственный разрешённый ignored helper
   не изменены. Другие counts и selectors не ослаблены.
2. Успешная queued gate task получает reason «Команда завершилась с кодом 0»,
   как записывает worker при exit0. Queued/running сохраняют reason=null.
   Полная terminal record, включая reason/events/output, должна совпасть при
   dedup через W2; произвольный или отсутствующий success reason отвергается.
3. Точная строка `WinBridge keeper validation: hold known role before driver completion`
   из test-only retirement hook распознаётся как текстовая диагностика.
   Остальные keeper строки проходят strict JSON parser. Диагностика сама по себе
   не заменяет единственный exact K0 exit event; unknown/truncated/duplicate
   события, outputReadFailed и неизвестный исход exit по-прежнему отвергаются.

## Проверенные факты

Frozen A`dae2c4791070e2e0623f09f06b2e779e23ac99ee` →
B`cd70c8df6712875824ae61bdaecd7057a7ce15b6` →
C`c9652712db37140ad757efe857439abbef655da9`, worker19/updater25, explicit full.
Original capture6s/bootstrap20s/activation240s сохранены.

- Два разных update/finalization IDs; оба actual controller sessions,
  independent Active, keeper transition, K0 exit и W2 подтверждены.
- Девять этапов второго workflow имеют single-send traces; fresh helper
  действительно собран из C до bootstrap. History четырёх tasks и два worker
  owner epochs проверены; queued gate выполнен один раз, полная record/output
  сохранена через W2.
- Nonowned sentinel пережил оба поколения; подтверждены original cleanup,
  четыре Job roles, native exit и автоматический archive10.
- Production-v19 refusal проверен отдельно; legacy fallback отвергнут.
  `productionAdmissionPassed=false`, `installedRuntimeApplied=false`.
- Native report:69 commands,319 successful test executions/2 ignored;
  task2554.891s, Main test body1578.54s. Эти durations вложены, не складываются.
- Independent audit:`fullMain33=true`,102 negative audits,10 marker negatives,
  143 ready files verified twice,2411 controller observations/14 activity records.

Report SHA-256:
`285fe5834069d5952f6c4f46dc64ac65269c1928ac5ef9061d336d7d0dab0ac4`.
Proof SHA-256:
`1bccaa11129e819a6678de12903806f03e68ac886abc35f5f28978f58f0cf2c9`.
Archive plan SHA-256:
`7416d33a65603b291ccc312ea4839ff9e224b809e0d6a4d1f988222a8e8bfc88`.

Исходные report/ready находятся в
`/mnt/hgfs/shared/WinBridge/workflow-validation/20261104-144804-2a1f32ce`;
context/request/terminal/controller evidence — в
`.winbridge/update-preparation/main33-204-20261104-144804-2a1f32ce`.
Первый успешный исправленный audit и reader tests сохранены отдельно в
`.winbridge/main33-audit-205-20261106T001655Z`; исходные файлы не перезаписывались.
47 Python reader tests/9 files прошли, включая Main32/keeper/finalization
regressions и новые reason/diagnostic negative cases. Rust/runtime не менялись.
После commit `99f5d2853fc51e12ed593180a5a59e15cf9a9d1e` полный readonly audit
повторён: `observerDirty=false`, factual result и hashes всех reader sources
совпали с первым успешным audit. Результат сохранён рядом в `audit-clean.json`;
оба раза102 negative audits/10 marker negatives и143 files twice.

Windows report зафиксировал66,259,185,664 →63,987,159,040 bytes свободного места.
Новых тяжёлых сборок на.205 не было. Сохранённая installed pair осталась source48/
genf0a8d843; это исторический срез2026-11-04. Readonly Info на.2052026-11-05
подтвердил тот же source48 и текущую gen47d2d8e3, active0. Controller.205 работает
на1143 с отдельным local state; production worker оставить, тестовых окон нет.

## Продолжение

Main33 закрывает isolated two-generation proof, но не весь U2 и не release gate.
Следующий пакет — ревью remaining U2 production admission/management contract
и fault matrix: выделить ещё непокрытые cutover/owner/reconnect границы перед
новым native сценарием. Installation-level CLI/MCP/opt-in policy, rollback,
U3 desktop/migrations, U4 installed update/public install остаются открытыми.
Старый runtime-test-204 не использовать с.205 без нового ownership preflight;
доказательство завершения прошлого run не является новым activation permit.
