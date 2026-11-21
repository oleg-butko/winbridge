import { Alert, Button, Card, Checkbox, Code, Group, NumberInput, Select, Stack, Text, TextInput, Title } from "@mantine/core";
import type { CompanionStatus, DesktopUpdateState, NotificationPreferences } from "../../runtime/contracts";
import type { DesktopLogStatus } from "../../runtime/desktopEvents";

const time = (minute: number) => `${String(Math.floor(minute / 60)).padStart(2, "0")}:${String(minute % 60).padStart(2, "0")}`;
const minute = (value: string) => { const [h, m] = value.split(":").map(Number); return h * 60 + m; };

const updateLabels: Record<DesktopUpdateState, string> = {
  in_progress: "Обновление выполнялось",
  awaiting_worker_confirmation: "Ожидается подтверждение запуска worker",
  activation_unknown: "Результат запуска worker неизвестен",
  worker_confirmed: "Запуск обновлённого worker подтверждён",
  deferred: "Обновление отложено",
  failed_before_cutover: "Обновление остановлено до переключения runtime",
  manual_intervention: "Требуется ручное восстановление",
};

const updateRecovery: Partial<Record<DesktopUpdateState, string>> = {
  activation_unknown: "Оставьте процессы запущенными. Проверьте в журнале подтверждение того же обновления перед любым повтором.",
  failed_before_cutover: "Проверьте причину остановки в журнале. Если обновление прервалось после доставки исходников, сверьте исходники с запущенной версией worker перед повтором.",
  manual_intervention: "Сохраните журнал и каталог runtime для разбора. В журнале найдите последний подтверждённый этап перед ручным восстановлением.",
};

export function CompanionPanel({ status, preferences: p, closing, error, companionError, preferencesStatus, persist, close, desktopLog }: {
  status: CompanionStatus | null; preferences: NotificationPreferences | null; closing: boolean;
  error: string | null; companionError: string | null; preferencesStatus: string; persist: (p: NotificationPreferences) => void; close: (quit: boolean) => void;
  desktopLog: DesktopLogStatus | null;
}) {
  const earlyAttempt = status?.desktopEarlyUpdateAttempt;
  const update = status?.desktopUpdate;
  const recovery = update && updateRecovery[update.state];
  return <Card id="native-companion" tabIndex={-1} withBorder><Stack>
    <Title order={3}>Tray и уведомления</Title>
    <Text size="sm">Закрытие окна сохраняет формы и скрывает desktop. Worker выполняет принятые задачи независимо от интерфейса. Сигналы читает фоновый Rust-процесс даже при скрытом окне.</Text>
    <Text size="sm">Tray: {status?.trayReady ? "готов" : "ещё не подтверждён"} · непрочитанное внимание: {status?.pendingCount ?? "неизвестно"} · в очереди / выполняются: {status?.activeTaskCount ?? "неизвестно"}</Text>
    <Text size="xs" c="dimmed">Фоновое подтверждение worker: {status?.lastConfirmedAtMs ? new Date(status.lastConfirmedAtMs).toLocaleString() : "ещё не получено"}{status && !status.workerConnected ? " · нет свежего соединения" : ""}</Text>
    {earlyAttempt && <Alert data-testid="desktop-early-update-attempt" color="yellow" title={
      earlyAttempt.update?.state === "manual_intervention" ? "Требуется ручное восстановление"
      : earlyAttempt.update ? "Итог обновления не подтверждён" : "Попытка обновления требует проверки"
    }>
      <Text size="sm">{earlyAttempt.detail}</Text>
      <Text size="xs">{new Date(earlyAttempt.reportedAtMs).toLocaleString()} · commit {earlyAttempt.targetSourceCommit.slice(0, 12)}</Text>
      {earlyAttempt.update && <Text size="xs">ID обновления <Code>{earlyAttempt.update.updateId}</Code></Text>}
      {earlyAttempt.update && !status?.workerConnected ? <>
        <Text size="sm">Из каталога runtime прочитайте журнал этой попытки в PowerShell.</Text>
        <Code block>{`.\\winbridge-update.exe journal status ${earlyAttempt.update.updateId}`}</Code>
        <Text size="sm">Сохраните вывод журнала и ключ запроса для восстановления.</Text>
      </> :
        <Text size="sm">Передайте ключ в команду worker <Code>update-status</Code>, чтобы проверить эту попытку.</Text>}
      <Code block>{earlyAttempt.key}</Code>
    </Alert>}
    {update && <Alert data-testid="desktop-update-status" color={recovery ? "yellow" : undefined} title="Последняя запись об обновлении">
      {updateLabels[update.state]}
      <Text size="xs">{new Date(update.updatedAtMs).toLocaleString()} · commit {update.targetSourceCommit.slice(0, 12)} · ID {update.updateId}</Text>
      {recovery && <Stack gap="xs" mt="sm">
        <Text size="sm">{recovery}</Text>
        <Text size="sm">Из каталога runtime откройте журнал в PowerShell.</Text>
        <Code block>{`.\\winbridge-update.exe journal status ${update.updateId}`}</Code>
      </Stack>}
    </Alert>}
    {status?.desktopUpdateError && <Alert data-testid="desktop-update-error" color="yellow" title="Отчёт об обновлении недоступен">
      Не удалось прочитать локальный результат обновления.
    </Alert>}
    {desktopLog?.path && <Text size="xs">Журнал desktop: {desktopLog.path} · пропущено событий: {desktopLog.droppedRecords}</Text>}
    {desktopLog?.error && <Alert color="yellow" title="Журнал desktop недоступен">{desktopLog.error}</Alert>}
    {status?.error && <Alert color="yellow" title="Фоновый companion требует внимания">{status.error}</Alert>}
    {companionError && <Alert color="yellow" title="Нет свежего состояния companion">{companionError}</Alert>}
    {p && <Stack gap="sm">
      <Checkbox label="Показывать popup" checked={p.popupEnabled} disabled={closing} onChange={(e) => persist({ ...p, popupEnabled: e.currentTarget.checked })} />
      <Checkbox label="Встроенный звук Windows" checked={p.soundEnabled} disabled={closing} onChange={(e) => persist({ ...p, soundEnabled: e.currentTarget.checked })} />
      <Group grow>
        <NumberInput data-testid="prepare-volume" label="Громкость сигнала, %" value={p.volumePercent} min={0} max={100} disabled={closing} onChange={(n) => persist({ ...p, volumePercent: Number(n) })} />
        <NumberInput label="Интервал сигналов, секунд" value={p.minimumIntervalSeconds} min={1} max={3600} disabled={closing} onChange={(n) => persist({ ...p, minimumIntervalSeconds: Number(n) })} />
        <Select label="Минимальная важность" value={p.minimumSeverity} data={[{value:"info",label:"Информация"},{value:"warning",label:"Предупреждение"},{value:"error",label:"Ошибка"}]} disabled={closing} onChange={(s) => { if (s) persist({...p, minimumSeverity:s as NotificationPreferences["minimumSeverity"]}); }} />
      </Group>
      <Checkbox label="Тихие часы" checked={p.quietHoursEnabled} disabled={closing} onChange={(e) => persist({ ...p, quietHoursEnabled: e.currentTarget.checked })} />
      <Group grow>
        <TextInput type="time" label="Начало тихих часов" value={time(p.quietStartMinute)} disabled={closing || !p.quietHoursEnabled} onChange={(e) => { if (e.currentTarget.value) persist({...p, quietStartMinute:minute(e.currentTarget.value)}); }} />
        <TextInput type="time" label="Конец тихих часов" value={time(p.quietEndMinute)} disabled={closing || !p.quietHoursEnabled} onChange={(e) => { if (e.currentTarget.value) persist({...p, quietEndMinute:minute(e.currentTarget.value)}); }} />
      </Group>
      <Text size="xs" c="dimmed">Время Windows; переход через полночь поддерживается. Начало и конец должны различаться. Popup объединяет события за интервал; все записи остаются в журнале. Открытие или скрытие popup не отмечает внимание прочитанным.</Text>
      {error && <Alert color="yellow" title="Настройки уведомлений не сохранены">{error}</Alert>}
      <Text size="xs" c="dimmed">{preferencesStatus}</Text>
    </Stack>}
    <Group>
      <Button data-testid="companion-hide" variant="light" disabled={closing || !status?.trayReady} onClick={() => close(false)}>Скрыть в tray</Button>
      <Button data-testid="companion-quit" variant="subtle" disabled={closing} onClick={() => close(true)}>Завершить интерфейс</Button>
    </Group>
  </Stack></Card>;
}
