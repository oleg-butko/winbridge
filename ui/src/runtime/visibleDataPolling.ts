type PollVisibility = {
  readonly hidden: boolean;
  addEventListener(type: "visibilitychange", listener: () => void): void;
  removeEventListener(type: "visibilitychange", listener: () => void): void;
};
let nativeVisible: boolean | null = null;
const nativeListeners = new Set<() => void>();
export const displayVisibility: PollVisibility = {
  get hidden() { return document.hidden || nativeVisible === false; },
  addEventListener(type, listener) { document.addEventListener(type, listener); nativeListeners.add(listener); },
  removeEventListener(type, listener) { document.removeEventListener(type, listener); nativeListeners.delete(listener); },
};
export function setNativeDisplayVisibility(visible: boolean | null): void {
  if (nativeVisible === visible) return;
  nativeVisible = visible;
  for (const listener of nativeListeners) listener();
}

/** One cheap native observation per second; never pauses Save/Exit or saves.
 * Unknown native state falls back to the renderer; reads remain available.
 */
export function startNativeDisplayVisibility(read: () => Promise<boolean | null>): () => void {
  let stopped = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  async function poll() {
    let visible: boolean | null = null;
    try { visible = await read(); } catch { /* Retry without blocking display reads. */ }
    if (stopped) return;
    setNativeDisplayVisibility(visible);
    timer = setTimeout(() => void poll(), 1000);
  }
  void poll();
  return () => { stopped = true; clearTimeout(timer); setNativeDisplayVisibility(null); };
}

let displayPollCount = 0;
export function readDisplayPollCount(): number { return displayPollCount; }

/** Poll display data while visible. Keep control requests and draft saves separate.
 * One initial read is allowed in the background to initialize forms. Hiding never
 * cancels an in-flight read or unmounts a component; showing requests fresh data.
 */
export function startVisibleDataPolling(
  poll: () => Promise<void | number>,
  intervalMs: number,
  initialDelayMs = 0,
  page: PollVisibility = displayVisibility,
): () => void {
  if (!Number.isFinite(intervalMs) || intervalMs <= 0) throw new RangeError("Invalid polling interval");
  let stopped = false;
  let running = false;
  let refresh = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  async function tick(initial = false) {
    timer = undefined;
    if (stopped || running || (!initial && page.hidden)) return;
    running = true;
    displayPollCount++;
    let delay = intervalMs;
    try {
      const next = await poll();
      if (typeof next === "number" && Number.isFinite(next) && next > 0) delay = next;
    } catch (error) {
      // Callers normally publish their own read error. Keep an unexpected
      // exception from leaving the scheduler permanently marked as running.
      console.error("WinBridge display polling failed", error);
    } finally {
      running = false;
      if (!stopped && !page.hidden) {
        timer = setTimeout(() => void tick(), refresh ? 0 : delay);
        refresh = false;
      }
    }
  }
  function visibilityChanged() {
    clearTimeout(timer);
    timer = undefined;
    if (page.hidden) { refresh = false; return; }
    if (running) refresh = true;
    else void tick();
  }
  page.addEventListener("visibilitychange", visibilityChanged);
  if (initialDelayMs > 0) timer = setTimeout(() => void tick(true), initialDelayMs);
  else void tick(true);
  return () => {
    stopped = true;
    clearTimeout(timer);
    page.removeEventListener("visibilitychange", visibilityChanged);
  };
}
