# Changelog

## Unreleased

### Phase 2: UI foundation (in progress)
- Design tokens and global styles (dark theme, soft corners, restrained motion).
- App shell: sidebar navigation, content area, player bar layout.
- Routes: Library, Playlists, Now Playing, Settings. Root redirects to Library.
- Settings shows About info from the Rust backend.
- Player bar controls are disabled until Phase 3.

### Phase 1: Application foundation
- Tauri configuration cleaned up (product name, minimum window size, CSP).
- Removed unused opener plugin.
- `AppError` type serialized as `{ code, message }`.
- `app_info` command and typed frontend service.
- Root `.gitignore` and README.

### Phase 0: Architecture
- ARCHITECTURE.md approved.
