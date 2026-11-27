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
  page: Pick<Document, "hidden" | "addEventListener" | "removeEventListener"> = document,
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
