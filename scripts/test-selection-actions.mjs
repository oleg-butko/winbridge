// Mount the real workbenches with a controlled Tauri transport. Never contact a worker.
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { chromium } from "playwright";
import { createServer } from "vite";

const server = await createServer({
  cacheDir: "../node_modules/.vite-selection-test",
  server: { host: "127.0.0.1", port: 0 },
  plugins: [{
    name: "selection-test", enforce: "pre",
    transform(_, id) {
      if (!id.endsWith("/src/main.tsx")) return;
      return `
        import { createRoot } from "react-dom/client";
        import { MantineProvider } from "@mantine/core";
        import "@mantine/core/styles.css";
        import { WorkflowWorkbench } from "./features/workflows/WorkflowWorkbench";
        import { SnapshotWorkbench } from "./features/snapshots/SnapshotWorkbench";
        const info = { instanceId: "test", projects: [], fencedRequests: { context: {
          instanceId: "test", journalIncarnation: "journal" } } };
        createRoot(document.getElementById("root")).render(<MantineProvider>
          <WorkflowWorkbench connected info={info} profiles={[]} />
          <SnapshotWorkbench connected info={info} drafts={[]} />
        </MantineProvider>);
      `;
    },
  }],
});
let browser;
try {
  await server.listen();
  const executablePath = process.env.WINBRIDGE_BROWSER ?? (existsSync("/usr/bin/chromium") ? "/usr/bin/chromium" : undefined);
  browser = await chromium.launch({ executablePath, chromiumSandbox: true });
  for (const [kind, label, action, method] of [
    ["application", "приложений", "Остановить приложение", "stop_application"],
    ["workflow", "workflow", "Отменить workflow", "cancel_workflow"],
    ["import", "импортов", "Отменить импорт", "cancel_import"],
  ]) {
    const page = await browser.newPage();
    page.setDefaultTimeout(8000);
    page.on("pageerror", console.error);
    await page.addInitScript((target) => {
      window.isTauri = true;
      window.actions = [];
      const records = (kind) => ["A", "B"].map(id => ({
        [kind + "Id"]: id, status: kind === "application" ? "ready" : "running",
        submission: { name: "test", projectId: "test" }, projectId: "test", steps: [], events: [],
        applicationId: kind === "import" ? null : id,
      }));
      const gate = new Promise(resolve => { window.release = resolve; });
      const correctId = new Promise(resolve => { window.confirmId = resolve; });
      const actionGate = new Promise(resolve => { window.finishAction = resolve; });
      window.__TAURI_INTERNALS__ = { invoke: async (command, { request }) => {
        if (command === "worker_rpc_fenced") {
          const { method, ...ids } = request.request;
          window.actions.push({ method, ...ids });
          await actionGate;
          const kind = method.split("_")[1];
          const response = { kind, [kind]: records(kind).find(r => r[kind + "Id"] === ids[kind + "Id"]) };
          return { requestContractVersion: 2, context: request.context, outcome: "responded", response };
        }
        if (request.method === "read_application_log") return { kind: "log", page: { bytes: [], cursor: { offset: 0 } } };
        const [verb, kind] = request.method.split("_");
        if (verb === "list") return { kind, [kind]: records(kind.slice(0, -1)) };
        if (verb !== "get") throw new Error(request.method);
        const id = request[kind + "Id"];
        if (kind === target && id === "B") {
          window.waiting = true;
          await gate;
          if (!window.mismatched) {
            window.mismatched = true;
            return { kind, [kind]: records(kind)[0] };
          }
          await correctId;
        }
        return { kind, [kind]: records(kind).find(r => r[kind + "Id"] === id) };
      }};
    }, kind);
    await page.goto(server.resolvedUrls.local[0]);
    const confirmed = id => page.locator(`[data-confirmed-${kind}-id="${id}"]`);
    await confirmed("A").waitFor();
    const select = page.getByRole("textbox", { name: "Последние 10 " + label, exact: true });
    await select.click();
    await page.getByRole("option", { name: /· B$/ }).click();
    await page.waitForFunction(() => window.waiting);
    const button = page.getByRole("button", { name: action, exact: true });
    if (await button.isVisible() && await button.isEnabled()) await button.click();
    assert.deepEqual(await page.evaluate(() => window.actions), [], kind + " acted before confirmation");
    assert.equal(await confirmed("A").count(), 0);
    if (kind === "workflow") assert.equal(await page.locator("[data-confirmed-application-id]").count(), 0);
    await page.evaluate(() => window.release());
    await page.getByText(/Получен(о)? друг(ой|ое) /).first().waitFor();
    assert.equal(await confirmed("A").count(), 0);
    assert.equal(await button.count(), 0);
    await page.evaluate(() => window.confirmId());
    await confirmed("B").waitFor();
    await button.click();
    assert.deepEqual(await page.evaluate(() => window.actions), [{ method, [kind + "Id"]: "B" }]);
    // The response to B must not replace A after the user switches back.
    await select.click();
    await page.getByRole("option", { name: /· A$/ }).click();
    await confirmed("A").waitFor();
    await page.evaluate(() => window.finishAction());
    await page.waitForFunction(name => [...document.querySelectorAll("button")].some(
      element => element.textContent === name && !element.disabled), action);
    assert.equal(await confirmed("A").count(), 1);
    assert.equal(await confirmed("B").count(), 0);
    await page.close();
    console.log(kind, "selection verified");
  }
} finally {
  await browser?.close();
  await server.close();
}
