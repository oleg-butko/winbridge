# Где тратится время проверки исходников

После [оптимизации журнала](updater-journal-owner-startup-2026-11-03.md)
остаётся измеренный в Main33 расход3159ms на source verification. Его нельзя
надёжно разделить на обход дерева и чтение файлов по прежним двум startup marks.

Добавлены5 completed-stage callbacks в тот же полный verifier:

1. `source_local_directory_checked`: safe/local/canonical root.
2. `source_manifest_verified`: полный manifest прочитан, разобран и закреплён SHA.
3. `source_inventory_enumerated`: полный обход дерева и существующие path/type guards.
4. `source_files_hashed`: полные SHA всех manifest-owned файлов,4 joined readers.
5. `source_policy_checked`: реальные sizes/hashes/unknown entries сверены с manifest.

Обычный `verify-source` сохраняет прежний JSON и все проверки. Supervisor startup
выводит эти bounded checkpoints в существующий stderr trace с исходным elapsed/
remaining clock; deadline не продлевается. Ошибка не создаёт следующий completed
mark. Callback не подставляет digest и не разрешает пропустить проверку.

Новая readonly CLI, не открывающая config/journal/IPC/runtime:

```powershell
winbridge-update.exe verify-source-timing K:\path\to\source <MANIFEST_SHA256>
```

JSON содержит passed/error, verified result только при полном успехе, five stage
durations и total. При отказе exit code ненулевой и сохраняются только completed
stages. Это диагностика содержимого файлов; она не даёт install/owner authority.

Тест полного stream inventory теперь дополнительно меняет байт после enumeration:
наблюдение не кэширует хэш, проверка отказывает и не публикует policy-complete.
Отдельная report regression проверяет missing manifest, success, equal-size
mutation, частичный trace, согласованность elapsed/deltas и отсутствие лишних файлов.

## Windows-эксперимент

`test-source-verification-timing.ps1 -IncludeBreakdown` сохраняет прежний full A/B
ABABBAAB (warmup AB, три paired samples), а затем делает отдельный диагностический
вызов кандидата. Дополнительный вызов не смешивается с A/B временем. Reader требует
opt-in и в run-info, и в report; проверяет точные source/exe pins/команды, verified
result, все5 stages/монотонные clocks/длительности. Старый формат без флага сохранён.

Readonly preflight `f9d672c9-65b0-4fd8-8933-92aea8f37ff4` succeeded0. Используются
те же1262 файла/17,658,380bytes source B7c11d23 из неудачного Main33, без изменения:
`tmp-main33-204-20261103-034735-6304cc8d/shutdown-main-cases/source`,
manifest SHA `a0138685e538ccd75c80681c78aa507a219bcdbb84ba5b7b7986b53fec4cebc0`.
Reference helper C SHA `4f1a577354777a693bd83b77914651cb3a134ca1cc13016d9d3931af7ec3173d`
совпал; `--build-info`/full verify-source прошли; cache lease free,
Windows свободно18,625,896,448bytes. Перед Linux сборкой9,067,515,904bytes.

На Debian4 source guard tests и406 updater tests/4 ignored passed;5 Python reader
tests passed. Windows execution новой диагностики и A/B пока pending. Ускорение
исходников этим изменением не заявляется. Current reservation70dcd425 BLOCKED;
нового Start/переноса файлов/повторного Main33 нет. Рабочий worker оставить работать,
desktop не нужен, окон не будет.
