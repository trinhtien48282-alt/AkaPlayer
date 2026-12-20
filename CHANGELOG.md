# Changelog

## Unreleased

### Phase 3: Audio playback engine (in progress)
- Audio engine on a dedicated thread, built on rodio 0.23 (Symphonia decoding, cpal output).
- Formats: MP3, FLAC, WAV, OGG Vorbis.
- Play, pause, previous, next, seek, volume.
- Playback speed 0.5x to 2.0x with pitch preserved (Signalsmith Stretch). Exactly 1.0x passes samples through untouched.
- In-memory queue with auto-advance, gapless hand-over (next track is queued shortly before the end), and skipping of broken files.
- Clear errors for missing, unsupported and corrupt files; output device loss is detected.
- Native file picker (Rust side). Player bar is wired to the engine. Now Playing page shows the queue and the speed control.
- Backend emits `player://state` and `player://position` events. The backend is the single source of truth.

### Phase 2: UI foundation
- Design tokens and global styles (dark theme, soft corners, restrained motion).
- App shell: sidebar navigation, content area, player bar layout.
- Routes: Library, Playlists, Now Playing, Settings. Root redirects to Library.
- Settings shows About info from the Rust backend.

### Phase 1: Application foundation
- Tauri configuration cleaned up (product name, minimum window size, CSP).
- Removed unused opener plugin.
- `AppError` type serialized as `{ code, message }`.
- `app_info` command and typed frontend service.
- Root `.gitignore` and README.

### Phase 0: Architecture
- ARCHITECTURE.md approved.
