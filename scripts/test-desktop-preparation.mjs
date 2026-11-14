import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import vm from "node:vm";
import ts from "typescript";

const compile = async (name) => ts.transpileModule(
  await readFile(new URL(`../ui/src/runtime/${name}.ts`, import.meta.url), "utf8"),
  { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS } },
).outputText;
const queueExports = {};
vm.runInNewContext(await compile("desktopSaveQueue"), { exports: queueExports });
const queue = { current: new queueExports.DesktopSaveQueue() };
const closing = { current: true };
const states = [];
let cleanup;
let pendingTimer;
let status = new Error("initial IPC failure");
const calls = [];
const modules = {
  react: {
    useState: (initial) => { const i = states.push(initial) - 1; return [initial, (value) => { states[i] = value; }]; },
    useRef: (current) => ({ current }),
    useEffect: (effect) => { cleanup = effect(); },
  },
  "@tauri-apps/api/core": { invoke: async (name) => {
    calls.push(name);
    assert.equal(name, "desktop_prepare_status", "Reload must not recreate Save/Exit commands");
    if (status instanceof Error) throw status;
    return status;
  } },
  "@tauri-apps/api/event": { listen: async () => () => {} },
  "./desktopEvents": { closeDeadline: async (promise) => promise },
};
const exports = {};
vm.runInNewContext(await compile("desktopPreparation"), {
  exports, require: (name) => { assert.ok(name in modules, name); return modules[name]; },
  setTimeout: (callback) => { assert.equal(pendingTimer, undefined); pendingTimer = callback; return 1; },
  clearTimeout: () => { pendingTimer = undefined; },
});
const hook = exports.useDesktopPreparation(queue, closing, { current: false }, (value) => { closing.current = value; });
const flush = () => new Promise((resolve) => setImmediate(resolve));
async function poll() {
  const callback = pendingTimer;
  assert.ok(callback);
  pendingTimer = undefined;
  callback();
  await flush();
}
await flush();
assert.equal(closing.current, true, "Unknown initial backend state must keep editing blocked");
assert.match(states[1], /initial IPC failure/);
assert.equal(hook.holdsAdmission(), false);
status = { contractVersion: 2, requestId: "future", intentSha256: "future", phase: "saved" };
await poll();
assert.equal(closing.current, true, "An unsupported contract cannot establish an idle backend");
assert.equal(hook.holdsAdmission(), false);
status = { contractVersion: 1, requestId: "original", intentSha256: "original-hash", phase: "saved" };
await poll();
assert.equal(closing.current, true);
assert.equal(hook.holdsAdmission(), true);
await assert.rejects(queue.current.enqueue("late", async () => {}), /заблокировано/);
status = new Error("IPC lost after Saved");
await poll();
assert.equal(closing.current, true);
assert.equal(hook.holdsAdmission(), true);
status = { contractVersion: 1, requestId: "original", intentSha256: "original-hash", phase: "released" };
await poll();
assert.equal(closing.current, false);
assert.equal(hook.holdsAdmission(), false);
assert.equal(states[1], null);
await queue.current.enqueue("after-confirmed-release", async () => {});
assert.deepEqual(calls, Array(5).fill("desktop_prepare_status"));
cleanup();
// An explicitly observed idle backend opens the initial gate normally.
status = null;
closing.current = true;
exports.useDesktopPreparation(queue, closing, { current: false }, (value) => { closing.current = value; });
await flush();
assert.equal(closing.current, false);
cleanup();
console.log("Desktop preparation: initial IPC failure stays blocked, original Saved survives reload/loss without replay, confirmed release reopens editing.");
