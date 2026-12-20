import * as api from "$lib/services/player";
import { isAppErrorPayload } from "$lib/services/app";
import type { PlayerState, QueueItem } from "$lib/types";

const INITIAL: PlayerState = {
  status: "stopped",
  queue: [],
  current_index: null,
  volume: 0.8,
  speed: 1,
  error: null,
};

function describe(e: unknown): string {
  return isAppErrorPayload(e) ? e.message : String(e);
}

/**
 * Frontend view of the backend player. The backend is the source of truth:
 * this store only displays the last state it received and sends intents.
 */
class PlayerStore {
  state = $state<PlayerState>(INITIAL);
  positionMs = $state(0);
  /** A message from the frontend side (skipped files, failed calls). */
  notice = $state<string | null>(null);

  #unlisten: Array<() => void> = [];
  #started = false;

  get current(): QueueItem | null {
    const i = this.state.current_index;
    return i === null ? null : (this.state.queue[i] ?? null);
  }

  get durationMs(): number | null {
    return this.current?.duration_ms ?? null;
  }

  get isPlaying(): boolean {
    return this.state.status === "playing";
  }

  /** The message to show the user, if any. */
  get message(): string | null {
    return this.notice ?? this.state.error?.message ?? null;
  }

  async init(): Promise<void> {
    if (this.#started) return;
    this.#started = true;
    try {
      // Listen first so no event is missed between the snapshot and now.
      this.#unlisten.push(await api.onState((s) => (this.state = s)));
      this.#unlisten.push(await api.onPosition((ms) => (this.positionMs = ms)));
      const snap = await api.snapshot();
      this.state = snap.state;
      this.positionMs = snap.position_ms;
    } catch (e) {
      this.notice = describe(e);
    }
  }

  destroy(): void {
    for (const stop of this.#unlisten) stop();
    this.#unlisten = [];
    this.#started = false;
  }

  async #run(fn: () => Promise<unknown>, clearNotice = true): Promise<void> {
    if (clearNotice) this.notice = null;
    try {
      await fn();
    } catch (e) {
      this.notice = describe(e);
    }
  }

  pickFiles = async (): Promise<void> => {
    this.notice = null;
    try {
      const report = await api.pickFiles();
      if (report && report.rejected.length > 0) {
        const n = report.rejected.length;
        this.notice = `Skipped ${n} file${n === 1 ? "" : "s"}: ${report.rejected[0].reason}`;
      }
    } catch (e) {
      this.notice = describe(e);
    }
  };

  toggle = () => this.#run(() => api.toggle());
  next = () => this.#run(() => api.next());
  prev = () => this.#run(() => api.prev());
  playIndex = (index: number) => this.#run(() => api.play(index));
  clearQueue = () => this.#run(() => api.clearQueue());

  seek = (ms: number) => {
    this.positionMs = ms;
    return this.#run(() => api.seek(ms), false);
  };

  setVolume = (value: number) => {
    this.state.volume = value;
    return this.#run(() => api.setVolume(value), false);
  };

  setSpeed = (value: number) => {
    this.state.speed = value;
    return this.#run(() => api.setSpeed(value), false);
  };
}

export const player = new PlayerStore();
