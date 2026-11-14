// Regression for the actual native validation expression, against Mantine and
// SnapshotWorkbench. Browser evidence only; this never proves Windows exit.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { createServer } from "vite";
import react from "@vitejs/plugin-react";
import { chromium } from "playwright";

const root = resolve(import.meta.dirname, "..");
const selection = await readFile(resolve(root, "apps/desktop/src-tauri/src/validation/desktop_select.js"), "utf8");
const adapter = `
export const expectResult = (value) => value;
export async function workerCall(request) {
  if (request.method === 'list_snapshots') return {kind:'snapshots',page:{projectId:request.projectId,sharedPath:'K:/owned-shared',snapshots:[],nextOffset:null}};
  if (request.method === 'list_imports') return {kind:'imports',imports:[]};
  throw Error('Unexpected request: '+request.method);
}
export const workerMutation = () => {throw Error('This browser regression never executes commands');};
export const workerBoundCall = workerMutation;
`;
const entry = `
import React from 'react';
import {createRoot} from 'react-dom/client';
import {MantineProvider} from '@mantine/core';
import '@mantine/core/styles.css';
import {SnapshotWorkbench} from '/ui/src/features/snapshots/SnapshotWorkbench.tsx';
window.producerCalls=[];window.foreignClicks=0;
const info={instanceId:'select-probe',platform:'windows',projects:[
  {id:'source',workspaceRoot:'K:/owned/source',recipes:[]},
  {id:'secondary',workspaceRoot:'K:/owned/доставка-🧪',recipes:[]}
]};
function Probe(){
  const [drafts,setDrafts]=React.useState([]);
  return React.createElement(MantineProvider,null,
    React.createElement('div',{style:{display:'none'}},React.createElement('div',{role:'option',value:'secondary',onClick:()=>window.foreignClicks++},'secondary')),
    React.createElement('div',{style:{height:1800}},'The real delivery field starts outside the viewport'),
    React.createElement(SnapshotWorkbench,{info,connected:true,closing:false,drafts,persist:draft=>{
      window.producerCalls.push(draft);setDrafts([draft]);return Promise.resolve();
    }}));
}
createRoot(document.getElementById('root')).render(React.createElement(Probe));
`;
const server = await createServer({
  root, configFile: false, plugins: [react(), {
    name: "native-delivery-expression-regression",
    resolveId(id) {
      if (id === "delivery-expression-entry") return "\0delivery-entry";
      if (id.endsWith("/runtime/adapter")) return "\0delivery-adapter";
    },
    load(id) {
      if (id === "\0delivery-entry") return entry;
      if (id === "\0delivery-adapter") return adapter;
    },
    configureServer(vite) {
      vite.middlewares.use("/", async (request, response, next) => {
        if (request.url !== "/") return next();
        response.setHeader("Content-Type", "text/html");
        response.end(await vite.transformIndexHtml("/", '<div id="root"></div><script type="module" src="/@id/__x00__delivery-entry"></script>'));
      });
    },
  }], server: { host: "127.0.0.1", port: 0 },
});
let browser;
try {
  await server.listen();
  const executablePath = process.env.WINBRIDGE_BROWSER ?? (existsSync("/usr/bin/chromium") ? "/usr/bin/chromium" : undefined);
  browser = await chromium.launch({ executablePath, chromiumSandbox: true });
  const page = await browser.newPage({ viewport: { width: 1000, height: 700 } });
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  await page.goto(server.resolvedUrls.local[0]);
  const input = page.getByTestId("prepare-delivery-project");
  await input.waitFor();
  await page.waitForFunction(() => !document.querySelector('[data-testid="prepare-delivery-project"]')?.disabled);
  assert.equal(await input.inputValue(), "source");
  const select = () => page.evaluate(source => {
    const field = document.querySelector('[data-testid="prepare-delivery-project"]');
    return new Function("field", "expected", source)(field, "secondary");
  }, selection);
  assert.equal(await select(), false, "A foreign mounted option cannot stand in for this field's list");
  assert.equal(await page.evaluate(() => window.foreignClicks), 0);
  // Reproduce the former false-positive click, without involving persistence.
  await page.evaluate(() => [...document.querySelectorAll('[role="option"]')].find(e => e.textContent === "secondary").click());
  assert.equal(await page.evaluate(() => window.foreignClicks), 1);
  assert.equal(await input.inputValue(), "source");
  assert.equal(await page.evaluate(() => window.producerCalls.length), 0);
  await input.evaluate(field => field.scrollIntoView({ block: "center" }));
  await input.evaluate(field => field.click());
  await page.waitForFunction(source => {
    const field = document.querySelector('[data-testid="prepare-delivery-project"]');
    return new Function("field", "expected", source)(field, "secondary");
  }, selection, { polling: 50 });
  await page.waitForFunction(() => document.querySelector('[data-testid="prepare-delivery-project"]')?.value === "secondary");
  assert.deepEqual(await page.evaluate(() => window.producerCalls), [{
    workerInstanceId: "select-probe", projectId: "secondary", workspaceRoot: "K:/owned/доставка-🧪", snapshotId: null,
  }]);
  assert.equal(await page.evaluate(() => window.foreignClicks), 1, "The actual expression never clicks a foreign option");
  assert.deepEqual(errors, []);
  console.log("Native Select expression: hidden foreign option refused; actual visible owned list produced one scoped delivery save.");
} finally {
  await browser?.close();
  await server.close();
}
