# Внешний budget полного Windows compiler/test прогона

2026-11-13/.205. Source7d3368f/full task2cb6c637-2abe-4c91-8f39-671b75bafe42,
run20261112-231911-49ad582e остановлен worker через ровно20 минут на CLI checks.
600 updater tests/36 worker-control и предыдущие groups прошли, но final full
report/desktop completion отсутствуют. ExitCode=null, status failed, reason:
Command timeout; managed process tree terminated. Это НЕ full success.

Cold protocol/build-script rebuild +600 serial Windows unit cases (397.93s body,
500.375s command), worker-control215.123s и оставшиеся CLI/desktop не помещаются
в прежний внешний20-minute task budget. Для full выделены30 минут, updater-dev
остаётся20. Budget печатается и сохраняется в accepted metadata/request.
Updater startup/RPC/GUI deadlines, состав tests, Main33 SDK26 guards и ownership
proofs неизменны; принятый task не продлевался и не повторялся молча.

Перед новым прогоном подтверждены terminal original task и healthy SAME installed
worker48/gen24c…/controller.205. Source48 ProcessOwner::cleanup требует parent
reaped +Job empty до durable finish_task_execution(ProcessTreeEmpty). Дополнительно
readonly task9c414250-cfe9-42f1-80b4-7cc7ad25d430 succeeded0: оба existing cache
leases получены, owned cache/test processes=[], cache owner marker валиден.
46 partial files сохранены create-only в shared WinBridge/updater-dev/
20261112-231911-49ad582e/partial-after-timeout сpartial.ready.json (НЕ full marker).
Windows available32,243,892,224 bytes. Runtime/Windows dirs не удалялись;
рабочие worker/controller оставить. Тестовых GUI окон не было.

Новый full допускается только новым request/context/report после этой проверки.
Report каждого task сверяется по его собственному frozen archive/profile.
1374 local workspace tests/19 ignored, contracts/typecheck/UI уже passed для7d;
схема27/outbox по-прежнему вне main, GUI exit/cutover/launcher не подключены.
