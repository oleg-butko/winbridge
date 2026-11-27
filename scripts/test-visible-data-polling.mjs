import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import vm from "node:vm";
import ts from "typescript";

const source = await readFile(new URL("../ui/src/runtime/visibleDataPolling.ts", import.meta.url), "utf8");
const compiled = ts.transpileModule(source, { compilerOptions: {
  target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS,
} }).outputText;
const timers = new Map();
const errors = [];
let nextTimer = 0;
const exports = {};
vm.runInNewContext(compiled, {
  exports, document: page(), console: { error: (...args) => errors.push(args) },
  setTimeout: (callback, delay) => { const id = ++nextTimer; timers.set(id, { callback, delay }); return id; },
  clearTimeout: (id) => timers.delete(id),
});
const start = exports.startVisibleDataPolling;
const flush = () => new Promise((resolve) => setImmediate(resolve));
function page(hidden = false) {
  const listeners = new Set();
  return {
    hidden, listeners,
    addEventListener: (type, callback) => { assert.equal(type, "visibilitychange"); listeners.add(callback); },
    removeEventListener: (type, callback) => { assert.equal(type, "visibilitychange"); listeners.delete(callback); },
    visibility(value) { this.hidden = value; for (const callback of listeners) callback(); },
  };
}
async function next(delay) {
  assert.equal(timers.size, 1);
  const [id, timer] = timers.entries().next().value;
  assert.equal(timer.delay, delay);
  timers.delete(id); timer.callback(); await flush();
}
function clean(stop, doc) {
  stop(); assert.equal(timers.size, 0); assert.equal(doc.listeners.size, 0);
}

// Background initialization reads once, but repeated hidden polling stops.
const hidden = page(true); let calls = 0;
const stop = start(async () => { calls++; }, 750, 0, hidden);
await flush(); assert.equal(calls, 1); assert.equal(timers.size, 0);
hidden.visibility(false); await flush(); assert.equal(calls, 2);
await next(750); assert.equal(calls, 3);
hidden.visibility(true); assert.equal(timers.size, 0);
hidden.visibility(false); await flush(); assert.equal(calls, 4);
clean(stop, hidden);

// Showing while an old read is in flight requests one fresh read, without overlap.
const doc = page(); const pending = []; let active = 0; let maxActive = 0;
const finish = start(() => { active++; maxActive = Math.max(maxActive, active);
  return new Promise((resolve) => pending.push((value) => { active--; resolve(value); }));
}, 1000, 0, doc);
doc.visibility(true); doc.visibility(false); doc.visibility(false);
assert.equal(pending.length, 1);
pending.shift()(10); await flush(); await next(0);
assert.equal(pending.length, 1); assert.equal(maxActive, 1);
clean(finish, doc); pending.shift()(); await flush(); assert.equal(timers.size, 0);

// Keep the existing history debounce and adaptive output drain intervals.
const history = page(); let historyCalls = 0;
const stopHistory = start(async () => { historyCalls++; return 10; }, 3000, 200, history);
assert.equal(historyCalls, 0); await next(200); assert.equal(historyCalls, 1);
await next(10); assert.equal(historyCalls, 2); clean(stopHistory, history);

// An unexpected failed read must not permanently wedge future visible refreshes.
const failed = page(); let failures = 0;
const stopFailed = start(async () => { if (++failures === 1) throw new Error("IPC unavailable"); }, 1000, 0, failed);
await flush(); assert.equal(errors.length, 1); await next(1000); assert.equal(failures, 2);
clean(stopFailed, failed);
console.log("Visible data polling: initialization, hide/show, in-flight ownership, cleanup, delays and error recovery passed");

// Real WebView2 can report document.hidden=false while Win32 hides the window.
let nativeCalls = 0;
exports.setNativeDisplayVisibility(false);
const nativeStop = start(async () => { nativeCalls++; }, 1000);
await flush(); assert.equal(nativeCalls, 1); assert.equal(timers.size, 0);
exports.setNativeDisplayVisibility(true);
await flush(); assert.equal(nativeCalls, 2); await next(1000);
exports.setNativeDisplayVisibility(false); assert.equal(timers.size, 0);
exports.setNativeDisplayVisibility(null); // Failed observation must not wedge reads.
await flush(); assert.equal(nativeCalls, 4);
nativeStop(); assert.equal(timers.size, 0);

// A late native reply after hook cleanup cannot hide a newly mounted workbench.
let reply;
const stopNative = exports.startNativeDisplayVisibility(() => new Promise((resolve) => { reply = resolve; }));
stopNative(); reply(false); await flush();
let restoredCalls = 0;
const stopRestored = start(async () => { restoredCalls++; }, 1000);
await flush(); await next(1000); assert.equal(restoredCalls, 2);
stopRestored(); assert.equal(timers.size, 0);
console.log("Native hidden/renderer-visible, recovery and late observation checks passed");
