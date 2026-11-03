# Подготовленный перенос retained Main33:70dcd425

Статус: **пользователь разрешил перенос; он выполнен и проверен**.

Пользователь удалил tmp-* между подготовкой и разрешением. Исходные local run,
plan и code staging исчезли; runtime-test-204 и shared evidence сохранились.
Старый executor/plan не переигрывались. Новый executor повторно сверил exact
runtime root identity, base marker и1494 nodes/full bytes/SHA с сохранённым
исходным plan3d2b5d04… . Все10 entries/348449723bytes совпали. Исходные
reports проверены по прежним SHA из shared как **исторические копии**, без
восстановления old run identity/actor/retirement. Scope переноса не расширен.

Destination изменён на отдельный сохраняемый каталог:

```text
K:\_proj-26\winbridge\workspaces\snapshot-fixture\workflow-validation\manual-conservation-70dcd425-8611-4f59-b0d4-6167f4361c25-after-user-tmp-cleanup-v1\preserved-runtime
```

Новый plan SHA `5b92fcd109d107c42a84a27c7ba4c5b1412855a8ea92eac9e2415987efbdc828`,
executor `7ff9d701852eeece9dad378db59ac9768e57910b324bed8b150baf16c434864c`.
План194ad3a4 succeeded0; Apply2383b332 succeeded0; независимый verifyddd41067
succeeded0.24 exported metadata files проверены twice по ready marker/SHA.
Все10 entries,1494 nodes,348449723bytes и original file identities сохранены;
в слоте только исходные lock/base marker, root identity неизменна.
Рабочий runtime не изменён. Native retirement остаётся **unknown**, старый actor
не возобновлялся. Это согласованное ручное сохранение файлов, не новое разрешение
активации. Далее принят НОВЫЙ Main33 task1a66bebe/run20261103-122619-c91db5eb.

Ниже — исходный план **до удаления tmp и разрешения**; его destination/Apply
instructions исторические и больше не используются.
Это файлы нового неудачного прогона `20261103-034735-6304cc8d`,
task `b7c9dd26-a641-4fa0-a55f-465b717cae93`. Ранее разрешённый перенос
06092f1f/312MiB [уже выполнен](updater-main33-manual-conservation-2026-11-02.md).
Его разрешение не переносится на эту другую reservation.

## Почему требуется решение

В этом Main33 coordinator был Created/Spawned, затем известным образом exited
до Ready по прежнему10s budget. Ошибка cleanup в frozen producer не позволила
записать original runtime-retirement; исправление future cleanup уже сохранено.
Нельзя восстановить original actor/Reservation/native ownership из сохранённого JSON.
Отсутствующий named Job остаётся unknown, а не доказанным original Job.empty.

[AGENTS.md](../../AGENTS.md) требует: «Если завершение owned test process/Job не
подтверждено, не переиспользовать слот». Перенос и последующее освобождение fixed
validation slot поэтому требуют отдельного решения пользователя для этого run.
Обычное разрешение чинить и повторять сценарии не используется как этот override.

## Конкретное действие

Перенести10 entries из `K:\_proj-26\winbridge\runtime-test-204` в
подготовленный архив, same-volume/no-overwrite/no-delete, сохранив каждый файл,
его identity/bytes/SHA и прежние serialized paths:

| Entry | Bytes |
| --- | ---: |
| update | 277199875 |
| update-state | 1647368 |
| winbridge-desktop.exe | 19303424 |
| winbridge-fixture.exe | 349696 |
| winbridge-installed-set.json | 2217 |
| winbridge-update.exe | 21176320 |
| winbridge-update.local.json | 791 |
| winbridge-worker.exe | 28768256 |
| winbridge-worker.local.json | 1028 |
| winbridge-activation-runtime.json | 748 |

Всего348449723bytes /**332.31MiB**,1494 snapshot nodes. Сам runtime root,
`winbridge-test-runtime.json` и `.winbridge-test-runtime.lock` остаются на месте;
root identity `2765797879:1835008:72775`. Рабочий production runtime не затрагивается.
Config/SQLite не копируются в plaintext backup или shared; это перемещение
исходных entries на том же томе, без открытия DB через SQLite и без их изменения.

Точный destination, пока отсутствует:

```text
K:\_proj-26\winbridge\workspaces\snapshot-fixture\workflow-validation\tmp-main33-204-20261103-034735-6304cc8d\shutdown-main-cases\manual-conservation-70dcd425-8611-4f59-b0d4-6167f4361c25-v1\preserved-runtime
```

## Frozen code и проверка

Plan SHA `3d2b5d045cdbdaca3f2a6d702c953d6446fc378b2628b8aa8ca4da2f8f42ca85`,
503167bytes metadata, прочитаны/проверены дважды. Executor SHA
`7c4a2d07c353f64fcc18ca5b9798ce339786a212ad57ed33c596c3c20eef59ea`.
Metadata plan и exact executor/7 pinned helper files доступны в:

```text
K:\VMs\shared\WinBridge\workflow-validation\conservation-plan-204-fb75c4fe\plan.json
K:\VMs\shared\WinBridge\workflow-validation\conservation-plan-204-fb75c4fe\scripts\conserve-main33-70dcd425.ps1
```

Create-only local code staging:
`K:\_proj-26\winbridge\workspaces\snapshot-fixture\workflow-validation\tmp-conservation-plan-204-fb75c4fe\scripts`.
Original plan: `plan.json` в parent destination. Не менять frozen code/plan после
подтверждения; при изменении scope нужно новое review/решение, не replay Apply.

Planner task `517ca4e4-a408-43c1-8baa-f56882f92a3d` succeeded0;
VerifyOnly `8b888d7c-2e3c-42ae-88fc-05ef71a394f8` succeeded0. Missing approval,
implicit Apply, foreign SHA и busy maintenance lease отказаны. Current inventory,
identities, full hashes, exact code и original failed report/sentinel receipts
совпали. Installed source48/genfa49 unchanged/connected/active0/error=null.

Перед каждым move повторяются no-scoped-process/Job veto, source identity/tree/
bytes и наличие exclusive slot lease. Job absence используется только как veto,
не как native retirement proof. Reparse/hard-link, extra entry, changed code,
occupied destination или cross-volume отказывают. Issued intent пишется до каждого
MoveNew, actual identity/content проверяются после. Apply-started запрещает
автоматический повтор при неизвестном исходе; отчёты/partial moves сохраняются.

`runtimeChanged=false`, `nativeRetirementProved=false`, `slotReusable=false`.
Перенос не является old actor resume, native cleanup proof, installation или
activation permit. После одобрения — выполнить только frozen Apply, проверить
перенос, затем **новый** clean Main33 с6s/20s; старый Start не повторять.
