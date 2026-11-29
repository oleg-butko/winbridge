# Структура и правила расширения

Папки отражают границы изменений. Этап 1 добавил transport/platform crates, local worker runtime и отдельный Tauri package. Runner orchestration и SQLite Store находятся в worker, project policy — в core. Этап 7 вынес общий direct/recipe resolver в modules/runner; sync и log-reader также реализованы отдельными crates. [Профили и контракт runner](guides/project-profiles.md).

| Путь | Владелец логики | Допустимые зависимости |
| --- | --- | --- |
| crates/protocol | DTO/version/errors/identifiers и TypeScript generation | serde/serde_json, sha2; optional schemars/ts-rs, без async runtime/platform/UI |
| crates/build-identity | Provenance исполняемых компонентов | Git/source manifest inputs; отдельно от общих wire DTO |
| crates/worker-runtime, crates/update-runtime, crates/controller-runtime | Переиспользуемая реализация runtime без executable metadata | Исходники apps/*/src; unit/doctests отключены здесь, тестовые входы остаются у apps |
| crates/core | Task/project policy, orchestration, Store/Runner/Delivery interfaces | protocol; инфраструктура через interfaces |
| crates/transport | Sessions, IPC, WebSocket | protocol, async runtime, platform IPC primitives |
| crates/platform | Processes/files/path handling | OS APIs; без Tauri и UI DTO |
| modules/runner | Recipe/direct command service | core, protocol, platform |
| modules/workspace-sync | Manifest/import/delivery | core, protocol, platform, adapter implementations |
| modules/log-reader | Read/tail зарегистрированных логов | core/platform; bounded reads |
| modules/attention | Attention request state | core/protocol; native presentation в desktop |
| apps/controller | Wiring Debian adapters и agent entry points | core, protocol, transport, capture/delivery |
| apps/worker | Wiring Windows runner/store/projects | core, protocol, transport/platform/modules |
| apps/update | Updater CLI, независимый journal, supervisor/keeper, source/build/activation | core/protocol/transport/platform; отдельное владение journal и процессами |
| apps/desktop | Tray/WebView/notification presentation | protocol/IPC client; domain logic в worker |
| ui/src/app | Layout/navigation/query/event integration | feature components и shared UI |
| ui/src/features | Project/task/log/attention экраны | generated contracts, UI read model |
| tests/fixtures | Локальные проекты, manifest/output/recovery fixtures | Никаких live VPS или user secrets |

Не делить каждую маленькую функцию на crate. Вынести adapter при появлении второго implementation или настоящей platform границы. Нельзя зависеть от `/home/user1/netwatch` или копировать его runtime files.

## Как добавить проект

Project configuration + зарегистрированные recipes, source allowlist и paths. Task service и UI одинаковые для разных проектов. Если нужен новый тип действия, добавить capability handler с явными inputs/events/result/cancel/recovery и экраном/renderer.

## Контракты и версии

Protocol DTO находятся только в protocol. `npm run generate:contracts` генерирует `ui/src/runtime/contracts.ts` из Rust через optional feature `typescript`; `npm run check:contracts` проверяет отсутствие drift. UI fixtures имеют собственные demo types и не являются wire schema. Tauri передаёт LocalRequest в worker; policy не дублируется в desktop/UI. Browser отчёт проходит проверку формата перед отображением.

App version в текущем исходном дереве0.2.0; protocolVersion=1 и fenced request contract=2. Worker/controller configs используют schemaVersion1, initializer установленного updater создаёт config schemaVersion4 с installation policy; readonly пример windows-update.config.json сохраняет schemaVersion3 и не включает установку. Worker journal schema19 и updater journal schema27 независимы от app/config/wire versions; готовность установленной пары проверяется через Info и конкретные контракты, а не только номер релиза. Cargo workspace, package.json и Tauri config задают app version. После [Windows gate](done/stage0-7/stage1/windows-gate-2026-10-05.md) worker объявляет `task_submit`/`task_cancel`; controller теперь объявляет эти capabilities как dispatch к worker через bounded WebSocket сессию. Handshake передаёт wire version, appVersion, pair/node/generation и capabilities; native Windows runtime/UI gate этапа 2 пройден, [доказательства](done/stage0-7/stage2/windows-session-gate-2026-10-05.md).

## Данные вне исходников

Desktop/settings JSON находятся рядом с exe; worker/controller runtime config задаётся явным локальным файлом. Journal хранится в настроенном stateDirectory на локальном диске. Shared delivery namespace и Windows workspaces задаются пользователем. Build dependencies/output не коммитить. Original proposal в context — историческая запись; текущие принципы находятся в ADR.

## Provenance и повторные сборки

Executable packages — тонкие facade над runtime crates; не переносить source-aware
metadata обратно в protocol или общую реализацию. Docs/.md/.rst не входят в
экспорт executable inputs и code revision. Для Windows используются отдельные
owned targets/source mirrors под cache/validation-v1; leases и исходные pins
не являются runtime authority. [Подробности](guides/updater-development.md).
