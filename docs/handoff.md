# WinBridge: текущая точка продолжения

## 29 декабря, обе установки на c6af80de

Оба Standard с d37cc495 завершены, committed rev 17, cycle.completed=true.
На каждом один Start, без таймаутов heartbeat до остановки. На TEST после
600 с без новой видимой ревизии оператор остановил наблюдение. Через resume
и finish подтверждена та же попытка. Рабочий цикл завершён одной командой.
Сверены история, формы и контрольные задачи по 83 байта. Оба Desktop в
трее. Ротации завершены. [Подробности](validation/updater-heartbeat-205-2026-12-28.md#переход-с-d37cc495-на-c6af80de).

Оператор после поставки получил промежуточную ревизию при чтении завершённой
попытки TEST. При следующем переходе с c6af80de проверить checking-installation
до конечного ответа и bootstrap-handoff.json исходного воркера. Не повторять
завершённые попытки. Перед действиями заново сверить процессы и сессии.

| Проверка | Рабочий 1143 | TEST-205 1144 |
| --- | --- | --- |
| Worker PID / birth | 11816 / 134430158402208591 | 14552 / 134430132660504108 |
| Desktop PID / birth | 24752 / 134430164610095314 | 1364 / 134430140631359977 |
| Keeper PID / birth | 2108 / 134430147093219490 | 22200 / 134430117573729206 |
| Generation worker | 00e01bd0-c6af-4cb6-9464-dc31494f9b77 | 327c467e-e845-4e66-bb05-d98905d02dd9 |
| Сессия | 74f79bdb-6d52-462a-b635-1bf4e06e54d3 | eb9966fe-8937-4f55-a768-9f6a439ac301 |
| Каталог в .winbridge/installed-updates | b7508024-bb38-47e6-8e67-58ee51f266e8 | ffad2900-cda3-4606-a835-13120f0bc99b |
| updateId | 208c1770-47e4-4966-b0ff-71403cecce76 | 8bafdcff-ac96-4d7c-b46d-dbf7a7953244 |
| Start | 3d398a92-4846-435c-824c-86936a463f4e | 955923e4-d6a9-4227-b8cf-427c726f335f |
| Сверено задач / байт | 6581 / 85771708 | 1642 / 20758481 |
| Задач после проверки Probe | 6583 | 1759 |
| До подтверждения / accepted → committed, с | 2149 / 1719 | 2787 / 2260 |
| Свободно Debian / Windows до цикла, байт | 18124476416 / 34498744320 | 18134798336 / 34157690880 |

Прошли Debian full local-20261229-042307-f472ce26 и Windows full
20261229-092314-7ebbaf3d, задача 049e6286-79ad-44f8-9fe5-7b20fdf404c3.
Main33 не запускался. До тестов было свободно 18129661952 байта Debian и
33592332288 Windows, перед full 18007658496 и 33658499072 байта.
Пакет для следующего перехода
`/mnt/hgfs/shared/WinBridge/updater-dev/sources/winbridge-20261229T092310Z-c6af80d-3a2c11cd.zip`,
SHA-256 56ce6aeb3625005b32addd9c47f42456ec7b3fe573d3c69f624d0f262dfd5e36.
Manifest 608f8764ec42d0eb27213a672756da8f12610cde26ea287835254243cd1b626d.
Оба worker EXE 180db3e26669d2c580b755b24c69ab1c1c6cf26638f715065664e5d4ab1920a2.

Пакет 464c5e37-5c11-498c-92e8-33bdddf870ad подтвердил отсутствие активных
обновлений и 12 файлов комплекта
`K:\_proj-26\winbridge\.winbridge\updater\archives\recovery-20261229T111646411256Z`,
SHA-256 archive.json ec00b199f85078b9226acbc59c28324b25587294f39110dda3c532bde9aedbf1.
Launcher 7892, клиент 2928, исходный run 27 PID 22256 indeterminate.
К семи прежним преемникам добавлен 8bafdcff. Сохранить staging
launcher-205-8b046179. Снимок перед перезагрузкой обновлён ниже.

**Область проверки.** Это квитанции на указанную дату. В ветке
`origin/fix/bootstrap-publish-store` на d00801f9 зафиксирована более
поздняя попытка с ошибкой Store. Не повторять её Start. Перед действиями
сверить [инцидент](analysis/project-review-2026-12-29.md), текущую ветку
владельца .205, live-состояние и исходный checkpoint.

## 29 декабря, обе установки на d37cc495

Оба Standard с 71352809 завершены, committed rev 17, cycle.completed=true.
Один Start на каждую установку. Сверены история, вывод и формы. Оба Desktop
в трее. Контрольные задачи вернули 82 байта на рабочем и 83 на TEST.
Ротации прошли. [На TEST два таймаута после приёма](validation/updater-heartbeat-205-2026-12-28.md#переход-с-71352809-на-d37cc495).
При следующем переходе с d37cc495 проверить обе сессии при Prepare и
до передачи управления supervisor, включая первую минуту после приёма.
Перед действиями повторно сверить процессы, версии и сессии.

| Проверка | Рабочий 1143 | TEST-205 1144 |
| --- | --- | --- |
| Worker PID / birth | 15576 / 134429956896596922 | 12460 / 134429930745938432 |
| Desktop PID / birth | 4188 / 134429963125069152 | 16100 / 134429938898626016 |
| Keeper PID / birth | 21532 / 134429945264317632 | 14984 / 134429915833935726 |
| Generation worker | 43c212ba-4301-42a5-8d03-c547bf402b21 | 00175679-4cbe-45c6-ba49-7d53f1e3f5e9 |
| Сессия | f80df8e6-cb31-4577-838f-9df63804da2a | 1823648a-05c4-460e-b283-6fcb9ca4bf81 |
| Каталог в .winbridge/installed-updates | 46f41902-8125-4608-bda0-9920f56ed3b2 | df48e11d-8686-4d64-b9fd-fd583e281dc0 |
| updateId | f9714ee7-9722-4333-bbfd-5e557cde2109 | c19e53dc-4709-44b2-bae7-d2e523caf16b |
| Start | 926dbb53-253b-4cc7-bfb1-58f324081c4f | 4c8e2af1-f565-40fe-867a-c5426e6bb0b1 |
| Сверено задач / байт | 6433 / 84092059 | 1522 / 19367208 |
| Задач после обоих циклов | 6434 | 1642 |
| Цикл / accepted → committed, с | 2188 / 1753 | 2717 / 2254 |
| Свободно Debian / Windows до цикла, байт | 18131865600 / 34363805696 | 18133962752 / 35278041088 |

Прошли Debian full local-20261228-224838-ee8791d0 и Windows full
20261229-034902-9e6ec332, задача 341f23e4-a246-4602-8fe7-aaa06beab5e6.
Main33 не запускался. До Debian full свободно 18010189824 байта Debian
и 35967234048 Windows. До Windows full 18097692672 и 35966758912 байт.
Пакет для следующего перехода
`/mnt/hgfs/shared/WinBridge/updater-dev/sources/winbridge-20261229T034859Z-d37cc49-8ddb1fff.zip`,
SHA-256 418d6e4aa1ff347883d4d8a946631153c44b63c1caf07fb34d7c1c127f5829ac.
Manifest 595c6518c15e2da0f87bba6bc57f54624138133bd2792a8f9e74e70a66a71a79.
Оба worker EXE a379894149ad7ad29dad68d70373052459eac90099aa10bfcc922d9c99063697.

Пакет 836dd1e4-9665-4644-a230-2f982fe1f391 подтвердил отсутствие активных
обновлений и 12 файлов комплекта
`K:\_proj-26\winbridge\.winbridge\updater\archives\recovery-20261229T054041689579Z`,
SHA-256 archive.json c4f4c1bebef52ff1412b4b7ba22a1f6b7d3a8e7eedfa660257b5b6178c2bd15a.
Launcher 7892, клиент 2928, исходный run 27 PID 22256 indeterminate.
К шести прежним преемникам добавлен c19e53dc. Сохранить staging
launcher-205-8b046179. Снимок перед перезагрузкой обновлён ниже.

## Проверка после перезагрузки Debian на .205

Блок сохранён вместе с исходной и обновлённой точками проверки.
[Предшествующий переход](history/updater/handoff-205-2026-12-28.md#27-декабря-этап-5-рабочее-обновление-одной-командой).
Для другой установки или сменившихся воркеров сначала сверить применимость.

**Перед перезагрузкой Debian.** На момент проверки PID 3998 и 142885
исполняли уже удалённые версии из target/debug. Сохранены отдельные
копии из /proc/PID/exe без конфигураций. Не подменять их новым файлом
из target. Проверены SHA-256, status и чтение обеих контрольных задач.
Boot ID до перезагрузки `76d3fe67-1953-42ff-a2e8-7226283bf21f`.

Из корня репозитория сверить хеши и состояние. Выполнять блоки в одной
оболочке Bash. Проверить отсутствие работающих контроллеров и занятых
портов до запуска. При наличии владельца наблюдать его.

```bash
d=.winbridge/controller-runtime-updates/20261228-205-info
(cd "$d" && sha256sum -c SHA256SUMS)
cat /proc/sys/kernel/random/boot_id
ss -ltnp '( sport = :1143 or sport = :1144 )'
"$d/controller-1143" --config .winbridge/controller-snapshot.local.json status
"$d/controller-1144" --config .winbridge/controller-test-205-20261207.local.json status
```

После реальной перезагрузки при отсутствии обоих владельцев, совпавших
хешах и свободных портах запустить в Debian. Для одного отсутствующего
контроллера использовать только его строку. Логи сохранять отдельно.

```bash
logdir=$(mktemp -d .winbridge/controllers-after-reboot-205-XXXXXXXX)
setsid -f "$d/controller-1143" --config .winbridge/controller-snapshot.local.json serve </dev/null >"$logdir/1143.log" 2>&1
setsid -f "$d/controller-1144" --config .winbridge/controller-test-205-20261207.local.json serve </dev/null >"$logdir/1144.log" 2>&1
```

Дождаться connected в обоих status с прежними workerGeneration и новыми
sessionId. На Windows ничего не перезапускать. До перезагрузки команда
`scripts/check-debian-reboot.py before` сверила обе задачи и их вывод
(82 и 83 байта), получила свежий ответ 28d39a20 на inspect-package для
45ce1919. В ответе прежний run 27 с фазой indeterminate и зарегистрированным
преемником 5115b6c3. Проверка after на том же Boot ID отклонена до обращения
к Windows. Сохранить исходный снимок и оба state.json по указанным в нём путям.

Снимок 27 декабря относится к fb81c366. Для c6af80de 29 декабря выполнен
новый before после обоих переходов с Boot ID 036e84f6-8a0d-4c20-a4e3-d0741c20ae27
и ответом 0f9189de на inspect-package для 464c5e37.
После следующей перезагрузки проверить этот снимок из корня репозитория.
Проверка требует новых поколений обоих контроллеров и новых сессий при тех же
воркерах, журналах, задачах и ответе того же лаунчера на новый запрос.
Новых задач Windows она не создаёт.

```bash
base=.winbridge/handoff-timing-kFz4nF/before.json
(
  set -eo pipefail
  echo "920b57a8037cb26b4df77946a0b2784475c6b1c922dd5eb6bc8749a8275ddaae  $base" | sha256sum -c -
  result=$(mktemp -d .winbridge/reboot-result-205-XXXXXXXX)
  echo "$result"
  python3 scripts/check-debian-reboot.py after "$base" | tee "$result/after.json"
)
```

## Хронология приёмки

- [28 декабря и рабочий цикл этапа 5](history/updater/handoff-205-2026-12-28.md)
- [26–27 декабря, TEST и восстановление](history/updater/handoff-205-2026-12-26-27.md)
- [20–21 декабря, два перехода и отказные сценарии](history/updater/handoff-205-2026-12-20-21.md)
- [14–19 декабря, запуск и совместимость](history/updater/handoff-205-2026-12-14-19.md)
- [5–7 декабря, .204 и .205](history/updater/handoff-204-205-2026-12-05-07.md)
- [3–4 декабря, .203 и архив .204 за ноябрь](history/updater/handoff-203-204-2026-12-04.md)

## Параллельный участок .203

С 29 декабря 2026 эффективность разработки ведётся в [записи .203](agents/203.md).
Для сохранённых данных доступна [локальная диагностика](guides/agent-diagnostics.md).
Оперативные записи о Standard и владельце .205 остаются в основном handoff.
