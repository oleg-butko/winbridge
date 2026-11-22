import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef, useState } from "react";
import type { MutableRefObject } from "react";
import { closeDeadline } from "./desktopEvents";
import type { DesktopSaveQueue } from "./desktopSaveQueue";

export type DesktopPreparation = {
  contractVersion: 1;
  requestId: string;
  intentSha256: string;
  sessionId: string;
  phase: "waiting_frontend" | "freezing" | "saved" | "released" | "failed" | "exit_requested";
  reason: string;
  deadlineAtMs: number;
  saved: unknown | null;
  error: string | null;
};

const activePollMs = 250;
const idlePollMs = 1000;

/** Backend-owned live attempt only. The renderer ACK drains local queues; it
 * cannot create a backend attempt, authorize an updater, or prove OS exit. */
export function useDesktopPreparation(
  queue: MutableRefObject<DesktopSaveQueue>,
  closing: MutableRefObject<boolean>,
  settingsBlocked: MutableRefObject<boolean>,
  setClosing: (closing: boolean) => void,
) {
  const [preparation, setPreparation] = useState<DesktopPreparation | null>(null);
  const [error, setError] = useState<string | null>(null);
  const owner = useRef<{ requestId: string; hash: string; freeze: ReturnType<DesktopSaveQueue["freeze"]> } | null>(null);
  useEffect(() => {
    let disposed = false;
    let initialized = false;
    let unlisten: (() => void) | undefined;
    let timer: ReturnType<typeof setTimeout> | undefined;
    function initializedStatus() {
      if (!initialized) { initialized = true; closing.current = false; setClosing(false); }
    }
    function accept(observation: DesktopPreparation) {
      if (disposed || observation.contractVersion !== 1) return;
      setPreparation(observation);
      const active = owner.current;
      if (observation.phase === "released" || observation.phase === "failed") {
        if (active?.requestId === observation.requestId && active.hash === observation.intentSha256) {
          active.freeze.release(); owner.current = null;
          closing.current = false; setClosing(false);
          if (observation.phase === "released") setError(null);
        }
        return;
      }
      if (active && observation.phase === "saved" && active.requestId === observation.requestId && active.hash === observation.intentSha256) setError(null);
      if (active) return; // Poll the original attempt; do not issue ready again.
      if (closing.current || (settingsBlocked.current && observation.phase === "waiting_frontend")) {
        void invoke("desktop_prepare_failed", { requestId: observation.requestId, intentSha256: observation.intentSha256 }).catch(() => {});
        return;
      }
      closing.current = true; setClosing(true); setError(null);
      const freeze = queue.current.freeze();
      owner.current = { requestId: observation.requestId, hash: observation.intentSha256, freeze };
      // A reloaded renderer MUST stay blocked when the backend is already
      // Freezing/Saved. It observes only and never regenerates a save ACK.
      if (observation.phase !== "waiting_frontend") return;
      void (async () => {
        try {
          const remaining = observation.deadlineAtMs - Date.now();
          if (remaining <= 0) throw new Error("Исходный срок сохранения перед обновлением истёк.");
          await closeDeadline(freeze.drain(), "saves", Math.min(10000, remaining));
          if (disposed || owner.current?.freeze !== freeze) return;
          await closeDeadline(invoke("desktop_prepare_ready", { requestId: observation.requestId, intentSha256: observation.intentSha256 }), "native", Math.min(10000, Math.max(1, observation.deadlineAtMs - Date.now())));
          // This ACK only starts the original backend save. Poll actual Saved.
        } catch (cause) {
          if (!disposed) setError(String(cause));
          // The backend refuses this if Save has already begun. In that case
          // retain admission until the SAME backend attempt resolves/expires.
          void invoke("desktop_prepare_failed", { requestId: observation.requestId, intentSha256: observation.intentSha256 }).catch(() => {});
        }
      })();
    }
    void listen<DesktopPreparation>("desktop-prepare-save", ({ payload }) => {
      // The first status query establishes the initial gate. An event before
      // it is picked up by the original backend status, without a new attempt.
      if (!initialized || disposed) return;
      accept(payload);
      // Keep Save event-driven, and observe its reply/release at the active
      // cadence even if the next idle status query was already scheduled.
      if (owner.current && timer !== undefined) {
        clearTimeout(timer);
        timer = setTimeout(() => void poll(), activePollMs);
      }
    }).then((stop) => { if (disposed) stop(); else unlisten = stop; }).catch(() => {});
    async function poll() {
      timer = undefined;
      let delayMs = activePollMs;
      try {
        const observation = await invoke<DesktopPreparation | null>("desktop_prepare_status", { requestId: owner.current?.requestId });
        if (observation !== null && observation.contractVersion !== 1) throw new Error("Неподдерживаемая версия состояния подготовки обновления.");
        if (!disposed) {
          if (!owner.current) setError(null);
          initializedStatus();
          if (observation) accept(observation);
          if (unlisten && !owner.current) delayMs = idlePollMs;
        }
      } catch (cause) {
        // The embedded frontend/backend share this contract. A failed status
        // query cannot prove the absence of an already frozen backend attempt,
        // especially after a renderer reload. Keep the initial gate closed.
        if (!disposed) setError("Не удалось подтвердить состояние подготовки обновления: " + String(cause)
          + (closing.current ? " Редактирование пока заблокировано." : ""));
      }
      if (!disposed) timer = setTimeout(() => void poll(), delayMs);
    }
    void poll();
    return () => {
      disposed = true; clearTimeout(timer); unlisten?.();
      owner.current?.freeze.release(); owner.current = null;
    };
  }, [queue, closing, settingsBlocked, setClosing]);
  return { preparation, error, holdsAdmission: () => owner.current !== null };
}
