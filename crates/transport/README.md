# Local IPC и WebSocket transport

Реализованы оба транспорта и отдельные updater/control family. Task status,
queue, journal и process ownership принадлежат worker; разрыв связи не отменяет
accepted task и не повторяет неизвестный запрос.

| Семейство | Ограничения по умолчанию |
| --- | --- |
| Обычный local IPC | JSON, little-endian u32 frame,1 MiB,10s |
| Обычный WebSocket RPC |1 MiB, handshake5s, write2s, RPC8s, heartbeat5s/timeout10s |
| Фоновый запрос `Info` для публикации готовности | 30 с на ответ. Явный запрос `info` сохраняет лимит 8 с |
| Installed-update agent RPC | Отдельный command family и45s ожидание ответа, без продления startup authority |
| Supervisor IPC | Request32 KiB, response64 KiB; короткий обмен3s, control45s |

Это разные бюджеты, не единый timeout для всех операций. Источник значений —
lib.rs, websocket.rs, supervisor.rs и соответствующие family modules.

Windows named pipes используют user SID, protected user-only DACL,
first-instance protection, reject-remote-clients и OS peer checks. Unix development
socket находится в private stateDirectory. Worker ограничивает обычные клиентские
соединения; multi-controller отдельно ограничивает живые RPC handlers.
Fenced task RPC и installed management не смешиваются с readonly extensions.
Неизвестный исход — наблюдение того же key/context; fallback/replay отсутствуют.
Локальная сеть использует ws:// без TLS и без Netwatch endpoint names.

[Архитектура](../../docs/architecture.md), [MCP](../../docs/guides/mcp.md),
[текущая native приёмка](../../docs/handoff.md).
