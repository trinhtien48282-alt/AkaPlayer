import { invoke } from "@tauri-apps/api/core";
import type { AppInfo, AppErrorPayload } from "$lib/types";

/** Thin typed wrapper over the Rust `app_info` command. */
export function getAppInfo(): Promise<AppInfo> {
  return invoke<AppInfo>("app_info");
}

/** Narrow an unknown thrown value to the backend error shape. */
export function isAppErrorPayload(value: unknown): value is AppErrorPayload {
  return (
    typeof value === "object" &&
    value !== null &&
    "code" in value &&
    "message" in value
  );
}
