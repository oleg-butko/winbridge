import { useRecordSelection } from "../../runtime/useRecordSelection";
import { startVisibleDataPolling } from "../../runtime/visibleDataPolling";
import { bindWorkerRequest } from "../../runtime/requestContext";
import type { BoundWorkerRequest } from "../../runtime/requestContext";
import { useEffect, useRef, useState } from "react";
import { Alert, Badge, Button, Card, Code, Group, Select, Stack, Table, Text, Textarea, TextInput, Title } from "@mantine/core";
import { expectResult, workerCall, workerMutation, workerBoundCall } from "../../runtime/adapter";
import type { ApplicationRecord, ApplicationStatus, LogCursor, WorkerInfo, WorkflowProfile, WorkflowRecord, WorkflowStepStatus, WorkflowSubmission } from "../../runtime/contracts";
import { OutputView } from "../tasks/OutputView";
import { JournalTimeline } from "../tasks/JournalTimeline";
import { statuses } from "../tasks/TaskDetail";

export type WorkflowSnapshot = { projectId: string; snapshotId: string; manifestSha256: string };
const steps: Record<string, string> = { import: "Импорт", build: "Сборка", start: "Запуск процесса", readiness: "Проверка готовности", log: "Подключение лога" };
const stepStates: Record<WorkflowStepStatus, string> = { pending: "Ожидает", running: "Выполняется", succeeded: "Подтверждено", failed: "Ошибка", cancelled: "Отменено", skipped: "Пропущено", indeterminate: "Исход неизвестен" };
const appStates: Record<ApplicationStatus, { label: string; color: string }> = { starting: { label: "Ожидается готовность", color: "blue" }, ready: { label: "Приложение готово", color: "teal" }, stopping: { label: "Остановка запрошена", color: "orange" }, stopped: { label: "Приложение остановлено", color: "gray" }, exited: { label: "Приложение завершилось", color: "gray" }, failed: { label: "Ошибка приложения", color: "red" }, indeterminate: { label: "Исход приложения неизвестен", color: "yellow" } };
const terminalApp = (app: ApplicationRecord) => !["starting", "ready", "stopping"].includes(app.status);

function ApplicationLog({ applicationId, connected }: { applicationId: string; connected: boolean }) {
  const [content, setContent] = useState("");
  const [path, setPath] = useState("");
  const [offset, setOffset] = useState(0);
  const [reset, setReset] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [confirmed, setConfirmed] = useState<number | null>(null);
  const cursor = useRef<LogCursor | null>(null);
  const decoder = useRef(new TextDecoder());
  useEffect(() => { cursor.current = null; decoder.current = new TextDecoder(); setContent(""); setReset(null); setPath(""); setConfirmed(null); }, [applicationId]);
  useEffect(() => {
    if (!connected) return;
    let disposed = false;
    async function poll() {
      try {
        const page = expectResult(await workerCall({ method: "read_application_log", applicationId, cursor: cursor.current, maxBytes: 65536 }), "log").page;
        if (disposed) return;
        if (page.resetReason) { decoder.current = new TextDecoder(); setContent(""); setReset(page.resetReason); }
        const text = decoder.current.decode(new Uint8Array(page.bytes), { stream: true });
        cursor.current = page.cursor; setPath(page.path); setOffset(page.cursor.offset); setConfirmed(Date.now()); setError(null);
        setContent((previous) => [...previous + text].slice(-65536).join(""));
      } catch (error) { if (!disposed) setError(String(error)); }
    }
    const stopPolling = startVisibleDataPolling(poll, 750);
    return () => { disposed = true; stopPolling(); };
  }, [applicationId, connected]);
  return <Stack gap="xs">
    <Title order={4}>Лог приложения</Title>
    <Text size="xs">{path || "Ожидается путь зарегистрированного лога"} · UTF-8 · offset {offset}</Text>
    <Text size="xs">Показаны последние 65 536 символов. Подтверждение: {confirmed === null ? "ещё не получено" : new Date(confirmed).toLocaleTimeString()}</Text>
    {(!connected || error) && <Alert color="yellow" title="Нет свежего чтения лога">{error ?? "Worker недоступен; сохранены последние данные."}</Alert>}
    {reset && <Alert color="orange">Курсор лога сброшен: {reset}. Показан новый файл или содержимое после изменения.</Alert>}
    <OutputView text={content} label="Лог" empty="Новых записей пока нет" />
  </Stack>;
}

export function WorkflowWorkbench({ navigation, info, connected, closing, snapshot, profiles, persist, onTask }: { navigation?: {sequence:number;workflowId:string;applicationId:string|null} | null; info: WorkerInfo; connected: boolean; closing: boolean; snapshot: WorkflowSnapshot | null; profiles: WorkflowProfile[] | null; persist: (profile: WorkflowProfile) => Promise<void>; onTask: (id: string) => void }) {
  const [profile, setProfile] = useState("");
  const [projectId, setProjectId] = useState<string | null>(null);
  const [profileName, setProfileName] = useState("");
  const [saveState, setSaveState] = useState("");
  const loaded = useRef(false);
  const loadedScope = useRef<string | null>(null);
  const saveSequence = useRef(0);
  const scope = (id: string) => ({ workerInstanceId: info.instanceId, projectId: id, workspaceRoot: info.projects.find((p) => p.id === id)!.workspaceRoot });
  const scoped = profiles?.filter((p) => p.workerInstanceId === info.instanceId && p.projectId === projectId && p.workspaceRoot === info.projects.find((r) => r.id === projectId)?.workspaceRoot) ?? [];
  useEffect(() => {
    if (loaded.current || profiles === null) return;
    loaded.current = true;
    const saved = [...profiles].reverse().find((p) => p.name === "" && p.workerInstanceId === info.instanceId && info.projects.some((r) => r.id === p.projectId && r.workspaceRoot === p.workspaceRoot));
    if (saved) { setProjectId(saved.projectId); setProfile(saved.parametersJson); }
    else setProjectId(info.projects[0]?.id ?? null);
  }, [profiles, info]);
  const projectRoot = info.projects.find((p) => p.id === projectId)?.workspaceRoot;
  useEffect(() => {
    if (profiles === null || !projectId || !projectRoot) return;
    const key = JSON.stringify([info.instanceId, projectId, projectRoot]);
    if (loadedScope.current === key) return;
    loadedScope.current = key;
    const saved = profiles.find((p) => p.name === "" && p.workerInstanceId === info.instanceId && p.projectId === projectId && p.workspaceRoot === projectRoot);
    setProfile(saved?.parametersJson ?? ""); setProfileName("");
  }, [info.instanceId, projectId, projectRoot, profiles]);
  function changeProfile(text: string, id = projectId) {
    if (!id || !info.projects.some((p) => p.id === id)) { setError("Проект профиля больше не зарегистрирован; выберите текущий проект"); return; }
    setProfile(text);
    setProjectId(id);
    const sequence = ++saveSequence.current; setSaveState("Сохранение черновика…");
    void persist({ ...scope(id), name: "", parametersJson: text }).then(() => {
      if (sequence === saveSequence.current) setSaveState("Черновик сохранён");
    }).catch((error) => { if (sequence === saveSequence.current) setSaveState(`Черновик не сохранён: ${error}`); });
  }
  async function saveNamed() {
    if (!projectId || !profileName.trim()) return;
    try {
      const parsed: unknown = JSON.parse(profile);
      if (!parsed || typeof parsed !== "object" || Array.isArray(parsed) || (parsed as { projectId?: string }).projectId !== projectId) throw new Error("projectId в JSON должен совпадать с выбранным проектом");
      await persist({ ...scope(projectId), name: profileName.trim(), parametersJson: profile });
      setSaveState("Именованный профиль сохранён");
    } catch (error) { setSaveState(`Профиль не сохранён: ${error}`); }
  }
  const [flows, setFlows] = useState<WorkflowRecord[]>([]);
  const choice = useRecordSelection<{ selected: string | null; appId: string | null }>({ selected: null, appId: null });
  const { selected, appId } = choice.value;
  const [record, setRecord] = useState<WorkflowRecord | null>(null);
  const [applications, setApplications] = useState<ApplicationRecord[]>([]);
  const [application, setApplication] = useState<ApplicationRecord | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [pollError, setPollError] = useState<string | null>(null);
  const [pending, setPending] = useState<BoundWorkerRequest<{ method: "submit_workflow"; request: WorkflowSubmission }> | null>(null);
  const [busy, setBusy] = useState(false);
  function selectFlow(id: string | null, applicationId: string | null = null, accepted: WorkflowRecord | null = null) {
    choice.select({ selected: id, appId: applicationId });
    setRecord(accepted);
    setApplication(null);
    setPollError(null);
  }
  function selectApplication(id: string | null) {
    choice.select({ selected, appId: id });
    setApplication(null);
    setPollError(null);
  }
  useEffect(() => {
    if (navigation) selectFlow(navigation.workflowId, navigation.applicationId);
  }, [navigation]);
  const snapshotKey = snapshot ? JSON.stringify([info.instanceId, snapshot, info.projects.find((p) => p.id === snapshot.projectId)?.workspaceRoot]) : null;
  useEffect(() => {
    if (!snapshot) return;
    const project = info.projects.find((p) => p.id === snapshot.projectId); if (!project) return;
    const separator = info.platform === "windows" ? "\\" : "/";
    const join = (...parts: string[]) => [project.workspaceRoot.replace(/[\\/]$/, ""), ...parts].join(separator);
    changeProfile(JSON.stringify({ name: `${project.id} · build/start`, ...snapshot, timeoutMs: 180000,
      build: project.recipes.some((r) => r.id === "snapshot-build") ? { kind: "recipe", recipeId: "snapshot-build", arguments: [] }
        : { kind: "direct", executable: "cargo", arguments: ["build", "--locked", "--offline", "--target-dir", join("build-cache")], workingDirectory: "." },
      start: { kind: "direct", executable: join("build-cache", "debug", `snapshot-fixture${info.platform === "windows" ? ".exe" : ""}`), arguments: ["serve", join("logs", "app.log"), "ready"], workingDirectory: "." },
      readiness: { stdoutContains: "READY Привет ✓", timeoutMs: 10000 }, logPath: "logs/app.log" }, null, 2), project.id);
  }, [snapshotKey]);
  useEffect(() => {
    let disposed = false;
    async function poll() {
      try {
        const flows = expectResult(await workerCall({ method: "list_workflows" }), "workflows").workflows;
        const id = selected ?? flows[0]?.workflowId;
        const flow = id ? expectResult(await workerCall({ method: "get_workflow", workflowId: id }), "workflow").workflow : null;
        if (disposed || !choice.isCurrent()) return;
        if (id && flow?.workflowId !== id) throw new Error("Получен другой workflow");
        const list = expectResult(await workerCall({ method: "list_applications" }), "applications").applications;
        const applicationId = appId ?? flow?.applicationId;
        const current = applicationId ? expectResult(await workerCall({ method: "get_application", applicationId }), "application").application : null;
        if (applicationId && current?.applicationId !== applicationId) throw new Error("Получено другое приложение");
        if (!disposed && choice.isCurrent()) { setFlows(flows); setRecord(flow); setApplications(list); setApplication(current); setPollError(null); }
      } catch (error) { if (!disposed && choice.isCurrent()) setPollError(String(error)); }
    }
    const stopPolling = startVisibleDataPolling(poll, 750);
    return () => { disposed = true; stopPolling(); };
  }, [choice.token]);
  async function send(request: WorkflowSubmission, bound?: BoundWorkerRequest<{ method: "submit_workflow"; request: WorkflowSubmission }>) {
    const pinned = bound ?? bindWorkerRequest({ method: "submit_workflow", request }, info.fencedRequests?.context);
    setBusy(true); setPending(pinned); setError(null);
    try {
      const response = await workerBoundCall(pinned);
      if (response.kind === "error") {
        if (!pinned.context) throw new Error(response.message);
        setPending(null);
        setError(`Worker отклонил запрос до записи в журнал. Параметры можно изменить. ${response.message}`);
        return;
      }
      const accepted = expectResult(response, "workflow").workflow;
      if (choice.isCurrent()) selectFlow(accepted.workflowId, null, accepted);
      setPending(null);
    } catch (error) { setError(String(error)); }
    finally { setBusy(false); }
  }
  async function submit() {
    try {
      if (profile.length > 65536) throw new Error("Профиль workflow превышает 64 KiB");
      const parsed: unknown = JSON.parse(profile);
      if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) throw new Error("Профиль должен быть JSON-объектом");
      if ((parsed as {projectId?: string}).projectId !== projectId) throw new Error("projectId в JSON должен совпадать с выбранным проектом профиля");
      if (!projectRoot) throw new Error("Выберите текущий зарегистрированный проект");
      const extended = parsed as { artifacts?: unknown[]; readiness?: { netwatch?: unknown } };
      if (extended.artifacts?.length && !info.workflowFeatures?.includes("artifacts")) throw new Error("Worker требует обновления для проверки artifacts; запрос не отправлен");
      if (extended.readiness?.netwatch && !info.workflowFeatures?.includes("netwatch_health")) throw new Error("Worker требует обновления для Netwatch IPC probe; запрос не отправлен");
      await send({ ...parsed, protocolVersion: info.protocolVersion, requestId: crypto.randomUUID(), idempotencyKey: crypto.randomUUID() } as WorkflowSubmission);
    } catch (error) { setError(String(error)); }
  }
  async function cancel() {
    if (!record || !choice.isCurrent() || (selected ?? record.workflowId) !== record.workflowId) return;
    const workflowId = record.workflowId;
    setBusy(true);
    try {
      const result = expectResult(await workerMutation({ method: "cancel_workflow", workflowId }, info.fencedRequests?.context), "workflow").workflow;
      if (result.workflowId !== workflowId) throw new Error("Ответ worker содержит другой ID");
      if (choice.isCurrent()) setRecord(current => current?.workflowId === workflowId ? result : current);
    } catch (error) { setError(String(error)); } finally { setBusy(false); }
  }
  async function stop() {
    if (!application || !choice.isCurrent() || (appId ?? record?.applicationId ?? application.applicationId) !== application.applicationId) return;
    const applicationId = application.applicationId;
    setBusy(true);
    try {
      const result = expectResult(await workerMutation({ method: "stop_application", applicationId }, info.fencedRequests?.context), "application").application;
      if (result.applicationId !== applicationId) throw new Error("Ответ worker содержит другой ID");
      if (choice.isCurrent()) setApplication(current => current?.applicationId === applicationId ? result : current);
    } catch (error) { setError(String(error)); } finally { setBusy(false); }
  }
  function restoreProfile() {
    if (!record) return;
    const { protocolVersion: _version, requestId: _request, idempotencyKey: _key, ...saved } = record.submission;
    changeProfile(JSON.stringify(saved, null, 2), saved.projectId);
  }
  return <Card id="native-workflow-detail" tabIndex={-1} withBorder><Stack>
    <Title order={3}>Цикл разработки</Title>
    <Text size="sm">Импорт → сборка → запуск → готовность → лог. Ошибка блокирует следующие шаги. Worker сохраняет принятый профиль и ID; закрытие окна или потеря controller не повторяет команды.</Text>
    <Text size="sm">Выберите snapshot в «Доставка исходников» и нажмите «Использовать в workflow». Шаблон настроен для snapshot-fixture; его параметры можно изменить или восстановить из истории.</Text>
    <Select label="Проект профиля" value={projectId} data={info.projects.map((p) => p.id)} allowDeselect={false} disabled={profiles === null || busy || pending !== null || closing} onChange={(id) => { if (!id) return; setProjectId(id); setProfileName(""); const saved = profiles?.find((p) => p.name === "" && p.workerInstanceId === info.instanceId && p.projectId === id && p.workspaceRoot === scope(id).workspaceRoot); changeProfile(saved?.parametersJson ?? "", id); }} />
    <Select label="Сохранённые профили" value={scoped.some((p) => p.name === profileName && p.name) ? profileName : null} data={scoped.filter((p) => p.name).map((p) => p.name)} searchable disabled={busy || pending !== null || closing} onChange={(name) => { const saved = scoped.find((p) => p.name === name); if (saved) { setProfileName(saved.name); changeProfile(saved.parametersJson); } }} />
    <Group align="end"><TextInput data-testid="prepare-profile-name" label="Имя профиля" value={profileName} onChange={(e) => setProfileName(e.currentTarget.value)} maxLength={160} disabled={busy || pending !== null || closing} /><Button data-testid="prepare-profile-save" variant="light" onClick={() => void saveNamed()} disabled={!profileName.trim() || !profile || busy || closing}>Сохранить профиль</Button></Group>
    <Text size="xs">{saveState || "Выбор профиля только заполняет форму. Запуск требует отдельной кнопки."}</Text>
    <Textarea data-testid="prepare-workflow-json" label="Параметры workflow — JSON" description="Проверьте команды, snapshot, общий timeout, проверку готовности и путь UTF-8 лога внутри проекта. Незаконченный черновик сохраняется. Приложение работает до явной остановки или своего завершения." value={profile} onChange={(e) => changeProfile(e.currentTarget.value)} autosize minRows={5} maxRows={15} disabled={profiles === null || busy || pending !== null || closing} />
    <Button onClick={() => void submit()} loading={busy} disabled={!connected || !!info.journalRecoveryRequired || !profile || pending !== null || closing}>Запустить workflow</Button>
    {pending && <Alert color="yellow" title="Приём workflow не подтверждён">Повтор использует те же параметры и ключ; новую цепочку не создаёт.
      <Button onClick={() => void send(pending.request.request, pending)} loading={busy} disabled={!connected || !!info.journalRecoveryRequired || closing}>Проверить приём workflow</Button></Alert>}
    {error && <Alert color="yellow" title="Ошибка workflow">{error}</Alert>}
    {(pollError || !connected) && <Alert color="yellow" title="Нет свежего состояния workflow">{pollError ?? "Worker недоступен; показаны последние известные записи."}</Alert>}
    <Select label="Последние 10 workflow" value={selected ?? record?.workflowId ?? null} onChange={(id) => selectFlow(id)} data={(record && !flows.some((f)=>f.workflowId===record.workflowId) ? [record,...flows] : flows).map((f) => ({ value: f.workflowId, label: `${f.submission.name} · ${statuses[f.status].label} · ${f.workflowId}` }))} searchable />
    {selected && !record && !pollError && <Text size="sm" role="status">Ожидается подтверждение workflow от worker…</Text>}
    {record && <Stack data-confirmed-workflow-id={record.workflowId}>
      <Group><Badge color={statuses[record.status].color}>{statuses[record.status].label}</Badge><Text>Workflow ID: {record.workflowId}</Text></Group>
      <Text size="xs">Snapshot {record.submission.snapshotId} · manifest {record.submission.manifestSha256}</Text>
      {record.artifacts?.length > 0 && <Stack gap="xs"><Title order={4}>Результаты сборки</Title><Text size="xs">Файлы проверены перед запуском. Это запись на указанное время; последующая сборка может изменить файл по тому же пути.</Text>
        {record.artifacts.map((a) => <Card withBorder key={a.path}><Text>{a.name} · {a.bytes} байт</Text><Code block>{a.path}</Code><Text size="xs">SHA-256: {a.sha256}</Text><Text size="xs">Commit {a.sourceCommit} · build task {a.buildTaskId} · {new Date(a.recordedAtMs).toLocaleString()}</Text></Card>)}
      </Stack>}
      {(record.recipePins?.length ?? 0) > 0 && <Stack gap="xs"><Text fw={600}>Определения рецептов, сохранённые при принятии workflow</Text>
        {record.recipePins?.map((pin)=><Card withBorder key={pin.stepName}><Text size="sm">{steps[pin.stepName] ?? pin.stepName}: {pin.recipeId} · {pin.origin.profileLabel ?? "локальная конфигурация проекта"}</Text><Code block>{JSON.stringify(pin.command,null,2)}</Code><Text size="xs">Cwd относительный; фактическая команда появится в задаче шага после проверки snapshot. Изменённый рецепт требует нового явного workflow.</Text></Card>)}
      </Stack>}
      {record.reason && <Alert color={statuses[record.status].color}>{record.reason}</Alert>}
      <Group><Button variant="light" onClick={restoreProfile} disabled={busy || pending !== null || closing}>Заполнить профиль из workflow</Button>
        <Button color="orange" variant="light" onClick={() => void cancel()} disabled={!connected || !!info.journalInspection || busy || record.cancelRequested || !["queued", "running"].includes(record.status) || closing}>Отменить workflow</Button></Group>
      {record.cancelRequested && !record.finishedAtMs && <Text>Запрошена отмена; ожидается остановка дочерних операций.</Text>}
      <Table.ScrollContainer minWidth={500}><Table><Table.Thead><Table.Tr><Table.Th>Шаг</Table.Th><Table.Th>Состояние</Table.Th><Table.Th>Результат</Table.Th></Table.Tr></Table.Thead><Table.Tbody>
        {record.steps.map((step) => <Table.Tr key={step.stepId}><Table.Td>{steps[step.name] ?? step.name}<Text size="xs">{step.stepId}</Text></Table.Td><Table.Td>{stepStates[step.status]}</Table.Td><Table.Td>{step.reason}
          {step.operationId && <Text size="xs">Operation ID: {step.operationId}</Text>}
          {step.operationId && ["build", "start"].includes(step.name) && <Button size="xs" variant="light" onClick={() => onTask(step.operationId!)}>Открыть задачу {step.name}</Button>}
        </Table.Td></Table.Tr>)}
      </Table.Tbody></Table></Table.ScrollContainer>
      <JournalTimeline events={record.events} />
    </Stack>}
    <Title order={4}>Приложения</Title>
    <Select label="Последние 10 приложений" value={appId ?? application?.applicationId ?? null} onChange={selectApplication} data={(application && !applications.some((a)=>a.applicationId===application.applicationId) ? [application,...applications] : applications).map((a) => ({ value: a.applicationId, label: `${a.projectId} · ${appStates[a.status].label} · ${a.applicationId}` }))} />
    {appId && !application && !pollError && <Text size="sm" role="status">Ожидается подтверждение приложения от worker…</Text>}
    {application && <Stack data-confirmed-application-id={application.applicationId}>
      <Group><Badge color={appStates[application.status].color}>{appStates[application.status].label}</Badge><Text size="sm">PID: {application.processId ?? "ещё не подтверждён"}</Text></Group>
      <Text size="xs">Application ID: {application.applicationId} · workflow {application.workflowId} · task {application.taskId}</Text>
      <Text size="sm">Готовность: {application.readyAtMs === null ? "не подтверждена" : new Date(application.readyAtMs).toLocaleString()}</Text>
      {application.reason && <Alert color={appStates[application.status].color}>{application.reason}</Alert>}
      <Button color="orange" variant="light" onClick={() => void stop()} disabled={!connected || !!info.journalInspection || busy || terminalApp(application) || application.status === "stopping" || closing}>Остановить приложение</Button>
      <ApplicationLog key={application.applicationId} applicationId={application.applicationId} connected={connected} />
    </Stack>}
  </Stack></Card>;
}
