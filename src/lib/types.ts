// Mirrors the Rust types in src-tauri/src/commands/app.rs, error.rs and audio/types.rs.
// Keep these in sync by hand until drift becomes a real problem.

export interface AppInfo {
  name: string;
  version: string;
  platform: string;
}

export interface AppErrorPayload {
  code: string;
  message: string;
}

export type PlayerStatus = "stopped" | "playing" | "paused";

export interface QueueItem {
  id: number;
  path: string;
  title: string;
  /** Known once the file has been opened for playback. */
  duration_ms: number | null;
  /** Set when the file could not be played. */
  error: string | null;
}

export interface PlayerError {
  code: string;
  message: string;
}

export interface PlayerState {
  status: PlayerStatus;
  queue: QueueItem[];
  current_index: number | null;
  /** 0.0 to 1.0 */
  volume: number;
  /** 0.5 to 2.0, pitch preserved */
  speed: number;
  error: PlayerError | null;
}

export interface Snapshot {
  state: PlayerState;
  position_ms: number;
}

export interface Rejected {
  path: string;
  reason: string;
}

export interface AddReport {
  added: number;
  rejected: Rejected[];
}
