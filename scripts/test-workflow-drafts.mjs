// Exercise the real editor across worker/root changes without submitting commands.
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { chromium } from "playwright";
import { createServer } from "vite";

const server = await createServer({
  cacheDir: "../node_modules/.vite-workflow-drafts",
  server: { host: "127.0.0.1", port: 0 },
  plugins: [{
    name: "workflow-draft-test", enforce: "pre",
    transform(_, id) {
      if (!id.endsWith("/src/main.tsx")) return;
      return `
        import { StrictMode, useRef, useState } from "react";
        import { createRoot } from "react-dom/client";
        import { MantineProvider } from "@mantine/core";
        import "@mantine/core/styles.css";
        import { WorkflowWorkbench } from "./features/workflows/WorkflowWorkbench";
        window.writes = [];
        function Editor() {
          const [profiles, setProfiles] = useState([]);
          const applyTemplate = useRef(null);
          const [closing, setClosing] = useState(false);
          const [[instanceId, workspaceRoot], setScope] = useState(["one", "/a"]);
          const info = { instanceId, platform: "linux", projects: [
            { id: "fixture", workspaceRoot, recipes: [] },
            { id: "other", workspaceRoot: "/other", recipes: [] },
          ] };
          async function persist(draft) {
            window.writes.push(draft);
            setProfiles(old => [...old.filter(p =>
              p.workerInstanceId !== draft.workerInstanceId || p.workspaceRoot !== draft.workspaceRoot ||
              p.projectId !== draft.projectId || p.name !== draft.name), draft]);
            if (window.delayWrite) {
              window.delayWrite = false;
              await new Promise(resolve => { window.finishWrite = resolve; });
            }
          }
          return <>
            <button onClick={() => setScope(["one", "/a"])}>original</button>
            <button onClick={() => setScope(["one", "/b"])}>root</button>
            <button onClick={() => setScope(["two", "/a"])}>worker</button>
            <button onClick={() => applyTemplate.current({ projectId: "fixture", snapshotId: "s1", manifestSha256: "a".repeat(64) })}>template</button>
            <button onClick={() => setClosing(true)}>close</button>
            <WorkflowWorkbench closing={closing} ref={applyTemplate} profiles={profiles} info={info} persist={persist} />
          </>;
        }
        createRoot(document.getElementById("root")).render(<StrictMode><MantineProvider><Editor /></MantineProvider></StrictMode>);
      `;
    },
  }],
});
let browser;
try {
  await server.listen();
  const executablePath = process.env.WINBRIDGE_BROWSER ?? (existsSync("/usr/bin/chromium") ? "/usr/bin/chromium" : undefined);
  browser = await chromium.launch({ executablePath, chromiumSandbox: true });
  const page = await browser.newPage();
  page.setDefaultTimeout(8000);
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  await page.goto(server.resolvedUrls.local[0]);
  const field = page.getByTestId("prepare-workflow-json");
  const click = name => page.getByRole("button", { name, exact: true }).click();
  const writes = () => page.evaluate(() => window.writes);
  await click("template");
  const template = await field.inputValue();
  assert.equal(JSON.parse(template).snapshotId, "s1");
  assert.equal((await writes()).length, 1);
  await page.evaluate(() => { window.delayWrite = true; });
  await field.fill('{"manual": "A"');
  for (const scope of ["root", "worker"]) {
    const before = (await writes()).length;
    await click(scope);
    assert.equal((await writes()).length, before, scope + " switch wrote a template");
    assert.equal(await field.inputValue(), "");
    if (scope === "root") {
      await page.evaluate(() => window.finishWrite());
      assert.equal(await page.getByText("Черновик сохранён", { exact: true }).count(), 0);
    }
    await field.fill("manual " + scope);
    await click("original");
    assert.equal(await field.inputValue(), '{"manual": "A"');
    await click(scope);
    assert.equal(await field.inputValue(), "manual " + scope);
    await click("original");
    assert.equal((await writes()).length, before + 1);
  }
  const project = page.getByRole("textbox", { name: "Проект профиля", exact: true });
  for (const id of ["other", "fixture"]) {
    await project.click();
    await page.getByRole("option", { name: id, exact: true }).click();
    assert.equal(await field.inputValue(), id === "other" ? "" : '{"manual": "A"');
  }
  assert.deepEqual((await writes()).map(d => [d.workerInstanceId, d.workspaceRoot, d.parametersJson]), [
    ["one", "/a", template], ["one", "/a", '{"manual": "A"'],
    ["one", "/b", "manual root"], ["two", "/a", "manual worker"],
  ]);
  await click("template");
  assert.equal(await field.inputValue(), template);
  assert.equal((await writes()).length, 5);
  await field.fill("keep during close");
  await click("close");
  await click("template");
  assert.equal(await field.inputValue(), "keep during close");
  assert.equal((await writes()).length, 6);
  assert.deepEqual(errors, []);
  console.log("Drafts restored across root, worker and project switches. One write per explicit template click.");
} finally {
  await browser?.close();
  await server.close();
}
