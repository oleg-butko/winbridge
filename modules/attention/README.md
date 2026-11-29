# Attention

Persisted attention event, severity, dedup, acknowledged/missed state. Presentation выполняет Tauri companion: popup, tray badge, встроенный soundId. Quiet hours и rate limits задаёт пользователь. Этап 5.

Первый рабочий сценарий реализован в protocol/core/worker и UI: durable task attention,
request dedup, explicit acknowledgement, paging и task links. См. [контракт](../../docs/guides/attention.md).
Native popup/tray/sound, quiet hours и настройки реализованы в Desktop; звук по умолчанию выключен. Эта папка не отдельный Cargo package; состояние остаётся в worker/core, а presentation — в Tauri. [Companion](../../docs/guides/companion.md).
