// Mirrors the Rust types in src-tauri/src/lib.rs and src-tauri/src/error.rs.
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
