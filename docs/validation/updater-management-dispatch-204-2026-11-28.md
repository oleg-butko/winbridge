# Общий management dispatch — .204, 28 ноября 2026

Проверен рефакторинг существующего установленного менеджера. Это подготовка
агентского входа; сам MCP/новый сетевой контракт этим прогоном не подтверждены.

IPC вызывает `Worker::manage_installed_update` и тот же исходный State.
Полный admission/history lookup сериализован; новая параллельная точка входа
не должна увидеть частично записанный request.json. Weak registration исключает
цикл владения; callback учитывается в in-flight до завершения вызова. При
остановленном serving новый dispatch отклоняется. Policy, custody и updater
startup/confirmation deadlines сохранены.

## Доказательства

- Frozen source `baf76874763ff9d3ca85a203050dd0884758ff28`, clean.
- Архив `winbridge-20261129T015039Z-baf7687-dff51cdd.zip`, SHA256
  `57d014b1dcfa5ccabbb54d8743597a6b750c45eff25498ec6a18ec95ea760596`.
- Native task `a925985c-cf05-4cd0-a41a-22082c028d7f`: succeeded, exit0.
- Updater-dev, `--parallel-tests`: **794 passed, 44 ignored**, 21 commands.
- `worker-installed-management`: **9 passed**, включая отказ по binding/version
  до чтения частичной истории и exact historical Start без relaunch/с заменённым
  payload. Группа заняла3261ms, libtest сообщил2.00s.
- Windows MSVC Clippy --lib --tests прошёл до экспорта снимка.
- Report `K:\VMs\shared\WinBridge\updater-dev\20261129-015051-ec4b887d\result\report.json`,
  SHA256 `9165c875f1b075d43f78449edc7f9a9474b99a1fcd5367a1d275657ea43a5322`.
  Frozen report повторно прочитан без изменений; штатный runner проверил outputs.

Полная task733818ms (12:14), окно команд710301ms; сумма команд865809ms содержит
параллельное выполнение. Сборка бинарников28761ms, compile двух libtest63731+33747ms,
сам updater libtest398880ms и worker-control171037ms выполнялись одновременно.
Свободно до сборки: Debian12762611712bytes, Windows17623515136bytes; Windows после
прогона17199857664bytes. Кэш переиспользован, runtime не устанавливался.

Рабочий worker и launcher оставить запущенными. Desktop для этого прогона не
требовался, новых окон не было. Full/Main33 и реальный MCP Start требуют отдельной
проверки следующего этапа.
