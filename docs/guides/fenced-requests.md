# Запросы с закреплённым журналом

Contract 2 реализован, [A2.4.2b native gate завершён](../plans/architecture-transition/windows-recovery-pair-gate-2026-10-14.md).
[Recovery/new pair](recovery-pair.md) — отдельная local процедура. Для actual
installed new/new route A3.2 нужен [обновлённый Windows worker](../validation/architecture-worker-update.md).

1. Прочитайте `info`. Если есть `fencedRequests`, сохраните его `context`
   вместе с создаваемым запросом и idempotency key.
2. Для нового запроса используйте contract 2. Пример envelope:

   ```json
   {
     "requestContractVersion": 2,
     "context": {
       "instanceId": "значение из info",
       "journalIncarnation": "значение из info"
     },
     "request": {
       "method": "submit",
       "request": {
         "protocolVersion": 1,
         "requestId": "новый-correlation-id",
         "projectId": "зарегистрированный-проект",
         "idempotencyKey": "ключ-логической-операции",
         "timeoutMs": 60000,
         "command": {
           "kind": "recipe",
           "recipeId": "зарегистрированный-рецепт",
           "arguments": []
         }
       }
     }
   }
   ```

3. CLI: `winbridge-controller --config CONFIG invoke-v2 ENVELOPE.json`.
   MCP: `winbridge_invoke_fenced` с этим envelope в arguments.
4. Сохраните Task ID из `response.task`, читайте status/output до terminal outcome.
   `outcome: responded` и exit 0 CLI означают получение ответа RPC, не успех команды.
5. Если ответ потерян, сохраните весь envelope. Повтор использует исходные
   context/key. Новый Info или обновлённый config не заменяют incarnation
   ожидающего запроса. `unconfirmed` — исход пока неизвестен.

При отказе по другой incarnation не направляйте прежний request в новую область.
Новый запрос после recovery — отдельное явное действие после безопасного cutover.
Историю прежней пары сохраняют в архиве. Автоматического fallback на v1 нет.
Maintenance/config save/cleanup доступны только через local Windows IPC.

## Отказ до приёма и потеря ответа

Для `submit`, `submit_workflow`, `import_snapshot` и `import_delta_snapshot`
Desktop фиксирует параметры, метод, ключ и контекст журнала до отправки.
Решение о доступности формы зависит от результата RPC и типа ответа.

| Ответ с контрактом 2 | Что делает Desktop |
| --- | --- |
| `responded`, исходный контекст, запись ожидаемого типа | Показывает полученную запись. Повтор с тем же ключом возвращает сохранённую операцию. |
| `responded`, исходный контекст, `error` | Показывает причину отказа. Форму можно исправить и отправить как новый запрос. |
| `unconfirmed`, обрыв связи или потеря ответа | Оставляет исходный запрос для явной проверки приёма. |
| `rejected_before_dispatch`, другой журнал или неизвестный исход RPC | Сохраняет исходный запрос. Отказ обработать повтор не устанавливает судьбу первой отправки. |

Воркер подтверждает отказ при проверке параметров только после успешного
поиска, показавшего отсутствие ключа. Перед записью он снова проверяет ключ
в транзакции. Если проект удерживается обновлением, приём приостановлен
или исчерпан лимит очереди, воркер возвращает причину до вставки записи.
Конфликт ключа с другим содержимым и ошибки при чтении или записи журнала
оставляют исход неподтверждённым. При ошибке старого протокола без контекста
у Desktop также нет подтверждения отказа для исходного журнала.

[Контракт, ревью и границы готовности](../plans/architecture-transition/fenced-requests.md).
