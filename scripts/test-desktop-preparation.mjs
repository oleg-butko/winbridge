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
let pollDelay;
let deliverSave;
let listenerAvailable = true;
let allowReady = false;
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
    if (allowReady && name === "desktop_prepare_ready") return;
    assert.equal(name, "desktop_prepare_status", "Reload must not recreate Save/Exit commands");
    if (status instanceof Error) throw status;
    return status;
  } },
  "@tauri-apps/api/event": { listen: async (name, callback) => {
    assert.equal(name, "desktop-prepare-save");
    if (!listenerAvailable) throw new Error("Cannot register Save listener");
    deliverSave = (payload) => callback({ payload });
    return () => { deliverSave = undefined; };
  } },
  "./desktopEvents": { closeDeadline: async (promise) => promise },
};
const exports = {};
vm.runInNewContext(await compile("desktopPreparation"), {
  exports, require: (name) => { assert.ok(name in modules, name); return modules[name]; },
  setTimeout: (callback, delay) => {
    assert.equal(pendingTimer, undefined); pendingTimer = callback; pollDelay = delay; return 1;
  },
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
assert.equal(pollDelay, 250, "Retry uncertain initial status promptly");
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
assert.equal(pollDelay, 250, "Track the original preparation promptly");
await assert.rejects(queue.current.enqueue("late", async () => {}), /заблокировано/);
status = new Error("IPC lost after Saved");
await poll();
assert.equal(closing.current, true);
assert.equal(hook.holdsAdmission(), true);
status = { contractVersion: 1, requestId: "original", intentSha256: "original-hash", phase: "released" };
await poll();
assert.equal(closing.current, false);
assert.equal(hook.holdsAdmission(), false);
assert.equal(pollDelay, 1000, "Return to idle once release is confirmed");
assert.equal(states[1], null);
await queue.current.enqueue("after-confirmed-release", async () => {});
assert.deepEqual(calls, Array(5).fill("desktop_prepare_status"));
cleanup();
// An explicitly observed idle backend opens the initial gate normally.
status = null;
closing.current = true;
const idle = exports.useDesktopPreparation(queue, closing, { current: false }, (value) => { closing.current = value; });
await flush();
assert.equal(closing.current, false);
assert.equal(pollDelay, 1000);
allowReady = true;
const original = { contractVersion: 1, requestId: "event", intentSha256: "event-hash",
  phase: "waiting_frontend", deadlineAtMs: Date.now() + 10000 };
deliverSave(original);
deliverSave(original);
await flush();
assert.equal(idle.holdsAdmission(), true);
assert.equal(pollDelay, 250, "Save event shortens a pending idle poll");
assert.equal(calls.filter((name) => name === "desktop_prepare_ready").length, 1);
status = { ...original, phase: "released" };
await poll();
assert.equal(idle.holdsAdmission(), false);
assert.equal(pollDelay, 1000);
cleanup();

status = null;
listenerAvailable = false;
closing.current = true;
exports.useDesktopPreparation(queue, closing, { current: false }, (value) => { closing.current = value; });
await flush();
assert.equal(closing.current, false);
assert.equal(pollDelay, 250, "Keep fast fallback when Save events are unavailable");
cleanup();
console.log("Desktop preparation: safe initial gate, original attempt without replay, fast Save events and fallback, slower idle status polling.");
