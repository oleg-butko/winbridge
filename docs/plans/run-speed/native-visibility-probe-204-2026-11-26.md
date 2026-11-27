# Эксперимент native/renderer visibility, .204, 26 ноября

Ветка `perf/native-visibility-probe-204`, не поставлять и не сливать до измерения.
База — отклонённый по отсутствию выигрыша5f display-polling experiment и main
с исправленным CPU измерителем. Рабочая установка de57 не меняется.

Цель: установить, совпадают ли document.hidden и реальное скрытие окна, и
прекращаются ли display polls. Не считать это заранее установленной причиной CPU.
Heartbeat содержит только bool nativeVisible/nativeMinimized/documentHidden и
счётчик начатых display polls; значения форм, команд и output не добавляются.
На Windows наблюдаем собственный HWND через IsWindowVisible/IsIconic: Tauri/Tao
может кешировать видимость после raw SW_SHOWNOACTIVATE. Ошибка HWND → null,
она не подменяется видимостью/невидимостью. Эти поля не дают authority.

Native fixture экспортирует собственные Desktop logs после подтверждённого
завершения Jobs, сохраняет UTC границы sample. Интервал22s вместо12s позволяет
получить несколько heartbeat с обычным10s периодом. Анализатор выбирает записи
только исходного Desktop PID внутри интервала. Отсутствие записей означает
отсутствие данных, не успех. Guard физического окна и исходных Jobs сохраняется.

Локально прошли strict TypeScript, UI build, polling/preparation и Python verifier
checks (включая чужой PID и запись вне интервала); rustfmt проверен отдельно для
Desktop. Full Windows compile и реальное наблюдение ещё нужны. В worktree под
основным checkout cargo fmt с Desktop manifest ошибочно находит внешний workspace;
не менять Cargo manifests ради этого, применять rustfmt к изменённому Desktop файлу.

Следующий шаг: запас диска Windows перед новой full сборкой; исходный замер
6,499,241,984 bytes (6.05GiB), cargo0. Runtime-test-204 остановлен (run18),
trackedUpdates пуст. Read-only inspect-recovery для committed root отказал:
это команда pending recovery, она не является способом проверки settled root.
Ничего не удалено. Разрешение пользователя на очистку test slot сохраняется,
но перед удалением нужны lease/ownership и пустота original owned Jobs.
