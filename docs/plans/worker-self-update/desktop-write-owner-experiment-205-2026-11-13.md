# Эксперимент: image section и write-capable move owner

2026-11-13/.205, experiment/desktop-write-owner-205. Только гипотеза;
производственная замена Desktop и keeper остаются закрыты.

## Наблюдение из контракта ОС

[Microsoft Executable Images](https://learn.microsoft.com/en-us/windows-hardware/drivers/ifs/executable-images)
описывает executable как image section: открытый file handle не обязателен.
Перед выдачей FILE_WRITE_DATA файловая система проверяет image mapping;
пример FASTFAT возвращает sharing violation при используемом mapping.
[MmFlushImageSection](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntifs/nf-ntifs-mmflushimagesection)
описывает эту проверку при открытии для записи; неиспользуемый image section
может быть уничтожен.

Следствие для исследования: READ+DELETE с share0 запрещает новые loader opens,
но само успешное открытие не следует считать доказательством отсутствия ранее
созданного image section. Текущие loader tests проверяли отказ нового запуска
при уже удерживаемом owner. Они ещё не доказывают отказ acquisition при ранее
созданном mapping. Такой proof нельзя заменить перечислением PID.

## Предлагаемый native опыт

Использовать отдельную настоящую PE-копию и оригинальный suspended ManagedChild
Job, никогда не resume. Сохранить PID/birth/Job/image hash/partial logs до действий.
Пока image section существует, сравнить READ+DELETE/share0 и
READ+WRITE_DATA+DELETE/share0. Проверить настоящую acquisition, не только rename.
Если старый вариант открывается, это контроль, а не допустимая quiescence.
Write-capable вариант должен отказать при mapping, затем после подтверждённого
исходного kernel exit и whole Job empty открыться; через тот же handle должны
сохраниться хеш, identity и rename, отказ нового loader до release.

Не писать и не усекать PE. WRITE_DATA здесь запрашивается ради проверки и
удержания запрета mapping, а не изменения байтов. Не менять режим generic
OwnedRuntimeFile. Результат пока не исполнен и не подтверждает NTFS поведение.

Этот опыт также не решает передачу всех read pins и background launcher:
worker/Driver/ObservedSession/Shutdown cohort должен передаваться явно; исходный
launch gate остаётся непрерывным. При неясном исходе acquisition/move сохранить
оригинальную попытку. Не заявлять, что простое close/reopen атомарно.
ReOpenFile всё равно подчиняется sharing существующих opens; metadata-only
bridge уже отвергнут отдельным экспериментом. Oplock не следует считать
безусловным запретом loader без отдельного контракта и native проверки.

Добавлен отдельный тест с настоящим SEC_IMAGE view в текущем test process:
исходные file/section handles закрываются, mapping остаётся до explicit Unmap.
READ+DELETE контроль сравнивается с FILE_WRITE_DATA, затем проверяется успешное
открытие после подтверждённого Unmap и отказ нового suspended loader при owner.
Тест никогда не исполняет entrypoint; единственный разрешённый loader probe
создаётся атомарно suspended и original Job должен быть подтверждён empty.
MSVC all-target platform Clippy passed; native execution ещё pending.
Изолированный test-desktop-image-mapping-native.ps1 не подменяет full gate;
compiler lease, source pins, immutable reports и retained contexts обязательны.

## Native result: hypothesis confirmed

0f0c9ca taskb152dc6f-2839-43ec-bd49-a8316aae9d6c,
run20261114-002812-63c63a76 succeeded0.10 public files verified twice,
reportefe74c3c57bed9ec155c2e5aacd2432edefee44e674e078e7f41c2e98161926b.
Actual old typed READ+DELETE/share0 owner acquired while SEC_IMAGE view remained
mapped with original file/section handles closed. WRITE_DATA refused native32.
After original Unmap succeeded, write owner opened with exact same image hash/ID,
new loader was refused32; after release suspended PID18108/birth134390897723909149
Job WinBridge-desktop-move-10868-1 retired empty, never resumed.
Retained K:\Temp\SYS_TMP\winbridge-retained-desktop-move-X1kHlC;
Windows16166649856→16158138368 bytes. No GUI/network/runtime application.
Immutable original request/acceptance/terminal/audit under this worktree
`.winbridge/image-mapping/20261114-002812-63c63a76` and
`.winbridge/image-mapping-native-audit.json`.

This proves the missing precondition in the old primitive. Corrected code882def1
is isolated in fix/desktop-mapped-image-custody-205, native full task03512fa6
pending. This experimental branch retains the original before-fix control;
do not substitute its passing experiment for validation of corrected code.
Main remains SDK26; no runtime replacement/keeper permission enabled.
