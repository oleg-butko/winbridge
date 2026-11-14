# Исправление Windows directory pins для main

2026-11-13/.205, fix/windows-directory-pin-main-205, основа main23eb932.
Ревью обнаружило, что FILE_READ_ATTRIBUTES-only handle не обеспечивает заявленный
запрет rename/delete: metadata access не участвует в обычных sharing checks.
Общий pin_directory_handle запрашивает FILE_LIST_DIRECTORY|FILE_READ_ATTRIBUTES,
разрешает sharing READ|WRITE и запрещает DELETE. Его используют цепочка родителей,
runtime moves, shutdown state и backup parent. Identity-only probes сохраняют
metadata-only доступ: они не являются блокировкой имени. Отказ необходимых прав
на directory listing останавливает операцию; ACL и системные настройки не меняются.

В Windows full добавлены source_files::tests и runtime_files::; новые проверки
исполняют реальное переименование, открывают DELETE handle, проверяют каждый
родительский каталог и отказ при ранее открытом DELETE handle. Контрольный случай
демонстрирует неэффективность прежнего metadata-only handle. Отдельные пустые
state/backup каталоги исключают помощь от блокировок дочерних файлов.

Тот же core fix f6de4e4 уже прошёл начальные directory/move тесты в SDK27 ветке
b86d6a6. Это не доказательство данного main-снимка: здесь нужен свой полный
local/native прогон. GUI/SDK27, OwnedDesktopImage и keeper/launcher эксперименты
в эту ветку не включены. Public install и Main33 compatibility guards не менялись.

Ссылки:
- [CreateFileW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew)
- [MS-FSA sharing checks](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fsa/8c0e3f4f-0729-49f4-a14d-7f7add593819)

Завершено: собственный5a5c6e4 full Linux1333 и Windows31-file proof прошли;
combined87468cd Windows full и Main33 двух последовательных обновлений прошли.
Все точные task/source/hash/space receipts находятся в
[итоговом отчёте](directory-sharing-review-proof-205-2026-11-13.md).
