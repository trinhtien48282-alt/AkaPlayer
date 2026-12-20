import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { AddReport, PlayerState, Snapshot } from "$lib/types";

// Thin typed wrappers over the Rust player commands and events.
// All playback logic lives in the backend.

export const snapshot = () => invoke<Snapshot>("player_snapshot");
export const pickFiles = () => invoke<AddReport | null>("player_pick_files");
export const play = (index?: number) =>
  invoke<void>("player_play", { index: index ?? null });
export const pause = () => invoke<void>("player_pause");
export const toggle = () => invoke<void>("player_toggle");
export const next = () => invoke<void>("player_next");
export const prev = () => invoke<void>("player_prev");
export const seek = (positionMs: number) =>
  invoke<void>("player_seek", { positionMs });
export const setVolume = (value: number) =>
  invoke<void>("player_set_volume", { value });
export const setSpeed = (value: number) =>
  invoke<void>("player_set_speed", { value });
export const clearQueue = () => invoke<void>("player_clear_queue");

export const onState = (cb: (state: PlayerState) => void): Promise<UnlistenFn> =>
  listen<PlayerState>("player://state", (e) => cb(e.payload));

export const onPosition = (cb: (positionMs: number) => void): Promise<UnlistenFn> =>
  listen<number>("player://position", (e) => cb(e.payload));
