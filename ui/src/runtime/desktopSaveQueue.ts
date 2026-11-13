/** Renderer admission barrier only. Draining this queue does not establish a
 * backend freeze, flushed file, saved updater receipt or process exit. */
export class DesktopSaveQueue {
  private tail: Promise<void> = Promise.resolve();
  private readonly scopes = new Map<string, Promise<void>>();
  private owner: object | null = null;

  enqueue(scope: string, save: () => Promise<void>): Promise<void> {
    if (this.owner !== null) return Promise.reject(new Error("Сохранение заблокировано на время подготовки закрытия интерфейса."));
    const pending = this.tail.catch(() => {}).then(save);
    this.tail = pending;
    // Keep a failed scope until an explicit newer save of THAT scope succeeds.
    this.scopes.set(scope, pending);
    return pending;
  }

  freeze() {
    if (this.owner !== null) throw new Error("Интерфейс уже ожидает сохранения перед закрытием.");
    const owner = {};
    this.owner = owner;
    const pending = [...this.scopes.values()];
    let released = false;
    return {
      pendingCount: pending.length,
      drain: async () => {
        if (released || this.owner !== owner) throw new Error("Исходная блокировка сохранений уже снята.");
        await Promise.all(pending);
        if (released || this.owner !== owner) throw new Error("Ожидание сохранений завершилось после снятия блокировки.");
      },
      release: () => {
        if (!released && this.owner === owner) this.owner = null;
        released = true;
      },
    };
  }
}
