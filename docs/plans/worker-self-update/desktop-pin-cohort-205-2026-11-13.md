# Следующий core этап: весь Desktop read-pin cohort

2026-11-13/.205, experiment/desktop-pin-cohort-205. Только план; source8ce9dc4
full/native ACK gate наблюдается в отдельной worktree. Код replacement/keeper
остаётся закрыт. Ничего из предложенного ниже не является реализованной authority.

## Что подтверждено исходниками и native proof

Driver держит собственный PinnedInstalledSet, ObservedDesktopSession отдельно
держит image Pinned и original process/runtime pins. ShutdownExitGuard держит
ещё один PinnedInstalledSet, original worker process и locked state. Все пять
handles каждого installed set мешают последующему DELETE/rename, включая
manifest. Освободить только один Desktop image pin недостаточно.

DesktopQuiescence сохраняет весь исходный driver после actual GUI Exit и gate,
но require_current сейчас допускает только CandidateVerified/Draining/Quiesced
и require_physical требует parent live. После ожидаемого worker shutdown это
условие нельзя просто отключить: его должна заменить связь с original
ShutdownExitGuard, чей process равен тому же parent/worker и уже kernel Exited.

ShutdownExitGuard::into_replacement_parts потребляет реальную исходную custody;
Custody::take отказывает при outstanding loans. RuntimeReplacementGuard сейчас
потребляет только shutdown runtime pins. Actor Desktop resources туда ещё не
переданы — v17 guard не снимать. Standard supervisor authorize требует original
parent для Handoff; поздние команды с original nonce допустимы при собственных
physical guards. Отдельный Desktop mailbox требует SAME original parent.
Это не разрешает восстановить driver из private JSON или SQL history.

882def1 native full проверил14 runtime_files cases. Real mapped-image case
показал legacy READ+DELETE admission при существующем SEC_IMAGE; corrected
WRITE_DATA owner отказал native32. Это необходимый OS precondition перед move,
даже если loader уже закрыл file handles. Metadata-only bridge отвергнут.

## Предлагаемый consuming переход

До shutdown связать retained Desktop guard с fresh original shutdown intent,
не меняя Save/Exit deadline и не добавляя повторной отправки. После actual
worker exit проверить SAME worker/parent, supervisor/owner/root/request,
GUI kernel exit, saved file/gate и все installed observations. Borrowed shutdown
loan закончить перед consuming take; этот ownership guard не обходить.

В один blocking callback передать Driver/ObservedSession/Shutdown resources.
Сохранить original GUI/worker process, gate, saved state, locked worker state
и runtime ancestor pins; все дубли read handles передать в явный cohort.
Пока cohort не собран полностью, его нельзя закрывать или объявлять move-ready.
Закрытие read cohort допускается только в переходе к exact old/prepared owners;
manifest pins тоже должны быть учтены. Каждый новый owner проверяет исходные
File ID/hash/role/parent; ready допускается лишь после acquisition всего batch.

WRITE_DATA acquisition выявляет existing mapping, включая посторонний, поэтому
неудачный переход не становится разрешением на move. При любой ошибке сохранить
original processes/gate/state/remaining owners и причины. Нельзя восстановить
разрешение через свежий PID lookup, повторить rename либо притвориться, что
close/reopen атомарно. До конца проверки не выполнять ни одного file move.

## Следующая граница, которую нельзя скрыть

Candidate worker при startup обычно pin-ит все четыре images. Desktop RW owner
не позволит ему открыть Desktop как новый data reader. Generic into_read_pin
специально отказывает для этого owner: исключение нельзя молча потерять.
Нужен отдельный typed handoff для bootstrap/activation/keeper/launcher. Возможный
inherited/duplicated ORIGINAL handle — ещё гипотеза, требующая отдельного native
parent/child proof, exact original parent/Job/nonce/file binding и confirmed
release. Простое целое HANDLE в JSON не authority. Header/ACK не заменяют
physical checks; неизвестный результат не разрешает второй launch.

Для launcher переход от RW exclusion к normal read pin/actual child должен
быть явным, под original gate, с binding того же File ID/hash и одним suspended
original Job до resume. До этой части не делать успешный FilesMoved видимостью
готового обновления. Mandatory headless требует явной custody, не отсутствия
endpoint/PID. Genuine SDK25/26 guards и schema metadata не переименовывать.

## Native сценарий для первого consuming cohort

Использовать отдельный owned SDK27 fixture: actual GUI Save/Exit, drain,
original worker shutdown и kernel exit/state lock, затем exact cohort acquisition
перед первым move. Проверить old/new loader refusal и retained errors. Возможный
validation-only stop перед move не подтверждает installation/activation и должен
так и называться; root/Jobs/context сохранить до confirmed retirement.
Не менять Main33 profile, installed worker, .204 slot/firewall или public install.
После этого завершить реальный replacement→activation→keeper→launcher сценарий,
обязательный headless и genuine compatibility, затем общую full проверку.
