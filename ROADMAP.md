# AKAPLAYER
## Master Development Roadmap & Engineering Plan

**Project:** AkaPlayer  
**Type:** Minimalist Desktop Music Player  
**Primary Platform:** Fedora Linux  
**Future Platform:** Windows  
**Technology:** Tauri 2, Rust, Svelte, TypeScript, SQLite

---

# PROGRESS REPORT (updated 2026-12-19)

| Phase | Status |
|---|---|
| 0 Inspection and architecture | COMPLETED |
| 1 Application foundation | COMPLETED |
| 2 UI foundation | COMPLETED |
| 3 Audio playback engine | IN PROGRESS |
| 4 to 11 | NOT STARTED |

### Phase 0: COMPLETED
- ARCHITECTURE.md written and approved (all 8 decisions).
- Decisions: rodio behind our own `audio::engine` API (fallback: symphonia + cpal); rusqlite with hand-rolled migrations; four SvelteKit routes in SPA mode; Spotify with user-supplied Client ID, PKCE and loopback redirect; local-library adapter first, yt-dlp opt-in and off by default; extra backend modules `commands/`, `error.rs`, `state.rs`, `import/`, `settings/`, `migrations/`; time-stretching starts in Phase 3; `souvlaki` (media controls) approved as optional.
- Environment confirmed: Fedora 45 KDE, Wayland, PipeWire, Rust 1.100, Node 24.

### Phase 1: COMPLETED
- Completed: Tauri config cleanup (name, min window size, real CSP), opener plugin removed, `AppError` as `{code, message}`, `app_info` command, typed frontend wrapper, `.gitignore`, README.
- Known bugs: none reported.
- Known notes: 3 npm audit findings (2 low, 1 high), not yet reviewed. `alsa-lib-devel` installed. `clang-devel` not installed, needed only if Signalsmith is chosen in Phase 3.
- Decision: `panic = "abort"` kept in release for now, revisit in Phase 11.

### Phase 2: COMPLETED
- Completed: design tokens, app shell, sidebar (collapses to icons below 820 px), four routes, empty states, Settings About card.
- Known bugs: none reported.

### Phase 3: IN PROGRESS
- Delivered for testing: audio engine on its own thread (rodio 0.23 behind `audio::engine`), real playback of MP3/FLAC/WAV/OGG, play/pause, previous/next, seeking, volume, pitch-preserving speed 0.5x to 2.0x (Signalsmith), queue with auto-advance and gapless hand-over, error handling for missing, unsupported and corrupt files, output device loss detection, native file picker, real player bar, Now Playing page with queue and speed control.
- Verified offline in the assistant sandbox (no speakers): unit tests for pass-through, pitch preservation, seeking and speed change; engine test against a virtual null audio device. Real-speaker behaviour is NOT yet verified.
- Decisions: rodio 0.23 (Sink is now Player, OutputStream is now MixerDeviceSink); time-stretch uses `signalsmith-stretch`, which needs `clang-devel` and `gcc-c++` on Fedora; file picking happens in Rust (`tauri-plugin-dialog`, no JS permission needed); the queue is in memory until Phase 4.
- Not in this phase on purpose: shuffle and repeat (no roadmap phase owns them yet; proposed for Phase 5), persistence of volume and speed (needs the settings table, Phase 4), metadata and artwork (Phase 4), gapless at speeds other than 1.0x.

### Next milestone
- Phase 4: Local music library (use Sonnet 5.5).

### Git commit suggestions
- After Phase 2 passes: `feat(ui): add design tokens, app shell, sidebar and four routes`
- After Phase 3 passes: `feat(audio): add rodio-based playback engine with queue, seek, volume and pitch-preserving speed`
- Docs: `docs: update ROADMAP, CHANGELOG and ARCHITECTURE for phase 3`

---

# 1. PROJECT VISION

AkaPlayer is a lightweight, minimalist desktop music player.

Its purpose is simple:

Import music, organize playlists, play music, customize audio, and listen offline.

The application must prioritize:
- Reliability
- Low resource consumption
- Audio quality
- Simple navigation
- Minimalist design
- Maintainable architecture

AkaPlayer is NOT intended to compete with Spotify through social features or content discovery.

## Strict design restrictions

DO NOT implement:
- Lyrics
- Social features
- Recommendations
- Podcasts
- News feeds
- User profiles
- Unnecessary dashboards
- Unnecessary animations
- Feature bloat

The interface should remain extremely simple.

---

# 2. DEVELOPMENT RULES

Claude must follow these rules throughout development.

### Development environment

Claude does NOT have direct access to the developer's filesystem or terminal.

The developer manually applies code, runs commands, tests functionality, and reports errors.

For every implementation:

1. Identify files that need modification.
2. Request existing file contents when necessary.
3. Provide complete code for modified files.
4. Explain where each file belongs.
5. Provide terminal commands separately.
6. Explain expected results.
7. Never claim something works without testing evidence from the developer.
8. Never silently change existing architecture.
9. Avoid unnecessary dependencies.
10. Preserve existing working functionality.

### Milestone restrictions

- Develop only ONE milestone at a time.
- Do not begin another milestone until the current one passes its acceptance criteria.
- Do not implement future features prematurely.
- Maintain a clear progress report.
- Explain technical decisions before introducing major dependencies.

---

# 3. TECHNOLOGY ARCHITECTURE

Preferred stack:

### Frontend
- Svelte
- TypeScript
- CSS

### Desktop framework
- Tauri 2

### Backend
- Rust

### Database
- SQLite

### Audio engine
Research and select a suitable Rust audio playback architecture.

Evaluate:
- Supported formats
- Playback reliability
- Seeking
- Playback speed
- Gapless playback
- Audio processing compatibility
- Linux and Windows support

### Additional requirements

Keep these systems modular:

- Audio playback
- Audio processing
- Playlist management
- Source matching
- Metadata management
- Caching
- Database access
- UI state management

The frontend must not directly implement audio engine logic.

---

# 4. DEVELOPMENT ROADMAP

## PHASE 0: Project Inspection & Architecture

Status: COMPLETED

Goal: Understand the existing project before modifying anything.

Tasks:
- Inspect existing project structure.
- Inspect package.json.
- Inspect Cargo.toml.
- Inspect Tauri configuration.
- Identify existing dependencies.
- Establish architecture.
- Identify Linux system dependencies.

Deliverables:
- Architecture document.
- Directory structure proposal.
- Dependency justification.
- Development plan.

Acceptance criteria:
- Existing project understood.
- No unnecessary files generated.
- Architecture approved.

## PHASE 1: Application Foundation

Status: COMPLETED

Goal: Create the actual AkaPlayer desktop application.

Tasks:
- Configure Tauri 2.
- Configure Svelte and TypeScript.
- Establish frontend/backend communication.
- Create application window.
- Configure application metadata.
- Implement basic application startup.
- Handle application errors.

Acceptance criteria:
- Application launches successfully.
- Native desktop window works.
- No major console errors.
- Frontend communicates with Rust backend.

## PHASE 2: UI Foundation

Status: COMPLETED

Goal: Establish AkaPlayer's visual identity.

Design direction:
- Minimalist dark theme.
- Subtle gradients.
- Soft corners.
- Restrained transitions.
- Clean typography.
- Simple icons.
- Minimal visual clutter.

Main interface:
- Sidebar navigation.
- Music library.
- Playlist view.
- Now Playing section.
- Playback control bar.
- Settings page.

Acceptance criteria:
- Consistent design system.
- Navigation works.
- Responsive layout.
- No fake interactive controls.

## PHASE 3: Audio Playback Engine

Status: IN PROGRESS

Goal: Make AkaPlayer a REAL music player.

Tasks:
- Select and implement audio engine.
- Local audio file playback.
- Play and pause.
- Previous and next.
- Seeking.
- Volume control.
- Playback state management.
- Playback speed.
- Audio format detection.
- Error handling.
- Background playback.

Initially support:
- MP3
- FLAC
- WAV
- OGG

Investigate additional formats where practical.

Acceptance criteria:
- Real audio playback.
- Seeking works.
- Volume works.
- Playback state remains synchronized with UI.
- Corrupted and missing files are handled.
- No placeholder playback functionality.

## PHASE 4: Local Music Library

Status: NOT STARTED

Goal: Create a persistent music library.

Tasks:
- Import individual audio files.
- Import folders.
- Extract metadata.
- Display title, artist, album and duration.
- Album artwork where available.
- Search local library.
- Sort tracks.
- Remove tracks from library.
- SQLite persistence.

Acceptance criteria:
- Imported music survives application restarts.
- Metadata displays correctly.
- Library operations work reliably.
- Removing library entries never deletes original audio files without explicit confirmation.

## PHASE 5: Playlist Management

Status: NOT STARTED

Goal: Implement playlist functionality.

Tasks:
- Create playlists.
- Rename playlists.
- Delete playlists.
- Add tracks.
- Remove tracks.
- Reorder tracks.
- Persistent playlist storage.
- Duplicate track handling.

Acceptance criteria:
- Playlists persist after restarting.
- Track ordering remains intact.
- Playlist playback works.

## PHASE 6: Online Playlist Importing

Status: NOT STARTED

Goal: Import external playlist metadata.

Initial integration:
- Spotify Web API.

Tasks:
- Implement proper Spotify OAuth.
- Retrieve accessible playlist metadata.
- Retrieve track titles, artists and album information.
- Import playlist ordering.
- Handle unavailable tracks.
- Handle authentication errors.
- Handle API rate limits.

IMPORTANT:

Spotify integration imports playlist metadata only.

Do not bypass DRM or attempt to extract protected Spotify audio streams.

Acceptance criteria:
- Spotify playlist metadata imports correctly.
- Existing local library remains intact.
- Failed imports produce understandable errors.

## PHASE 7: Audio Source Matching

Status: NOT STARTED

Goal: Find corresponding playable audio for imported tracks.

Design a modular source-adapter architecture.

Tasks:
- Source discovery.
- Metadata comparison.
- Duration comparison.
- Artist/title matching.
- Confidence scoring.
- Match verification.
- Source availability tracking.

Never silently accept a low-confidence match.

### Manual replacement

Right-click a track to access:

- Replace song.
- Retry matching.
- Refresh metadata.
- Remove track.

Replacement workflow:
1. Open search interface.
2. Search for an alternative.
3. Display candidate results.
4. Let the user select a candidate.
5. Save the new source mapping.

Preserve original playlist metadata and ordering.

Only use audio sources the user is authorized to access.

## PHASE 8: Offline Playback & Caching

Status: NOT STARTED

Goal: Make music available offline.

Tasks:
- Local audio cache.
- Configurable cache directory.
- Authorized audio downloads.
- Cache indexing.
- Missing-file detection.
- Cache size management.
- Cache cleanup.
- Offline availability indicators.

Acceptance criteria:
- Cached tracks play without internet.
- Cache metadata persists.
- Clearing cache never deletes original music files.
- Failed downloads are handled correctly.

## PHASE 9: Audio Processing

Status: NOT STARTED

Goal: Give users control over their sound.

### Equalizer

Two modes:

Simple:
- Low
- Mid
- High

Advanced:
- 10-band graphic equalizer.

### Audio effects

- Reverb.
- Echo.
- Distortion.

Requirements:
- Individual enable/disable controls.
- Adjustable parameters.
- Proper audio processing.
- Avoid clipping where possible.
- Keep processing efficient.

### Audio enhancement

Optional enhancement processing.

Do not make misleading claims about restoring information absent from the source.

### Playback speed

- Adjustable speed.
- Target range: 0.5x to 2.0x.
- Preserve pitch when technically supported.

Acceptance criteria:
- Effects work during actual playback.
- EQ changes are audible.
- Processing does not unnecessarily destabilize playback.

## PHASE 10: Quality Settings

Status: NOT STARTED

Goal: Provide playback and download quality options.

Settings:
- Original/source quality.
- High.
- Medium.
- Low.

Requirements:
- Respect source limitations.
- Display available quality information.
- Do not artificially upscale audio.
- Do not label lossy audio as lossless.

## PHASE 11: Polish & Optimization

Status: NOT STARTED

Goal: Make AkaPlayer reliable and ready for daily use.

Tasks:
- Memory optimization.
- CPU usage optimization.
- Startup performance.
- Audio stability.
- Error handling.
- Database integrity.
- UI consistency.
- Keyboard accessibility.
- Application restart handling.
- Linux packaging.
- Windows compatibility investigation.

Acceptance criteria:
- Stable daily playback.
- No major data-loss bugs.
- Reasonable resource usage.
- Installation and launching work reliably.

---

# 5. FINAL APPLICATION STRUCTURE

Suggested architecture:

AkaPlayer/
├── src/
│   ├── lib/
│   │   ├── components/
│   │   ├── stores/
│   │   ├── services/
│   │   └── styles/
│   ├── routes/
│   └── app.html
│
├── src-tauri/
│   ├── src/
│   │   ├── audio/
│   │   ├── library/
│   │   ├── playlists/
│   │   ├── matching/
│   │   ├── cache/
│   │   ├── database/
│   │   └── main.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
│
├── static/
├── package.json
├── README.md
└── .gitignore

This is a proposed structure. Adjust it when justified by actual implementation requirements.

---

# 6. DOCUMENTATION & PROGRESS TRACKING

Maintain the following documents:

- README.md
- ROADMAP.md
- ARCHITECTURE.md
- CHANGELOG.md

After completing every milestone:

1. Update ROADMAP.md.
2. Record completed functionality.
3. Record known bugs.
4. Record architectural decisions.
5. List the next milestone.
6. Provide Git commit suggestions.

Use clear milestone status:

- NOT STARTED
- IN PROGRESS
- BLOCKED
- COMPLETED

---

# 7. FIRST INSTRUCTION

DO NOT START CODING IMMEDIATELY.

Begin with PHASE 0.

Ask me to provide:
- Project directory tree.
- package.json.
- Cargo.toml.
- Tauri configuration.
- Existing source files where necessary.

Inspect the supplied information and produce the architecture proposal.

Wait for my approval before implementing Phase 1.

---

# FINAL PRINCIPLE

AkaPlayer should be a small, reliable, beautifully simple music player.

Every feature must have a reason to exist.

Do not sacrifice reliability for feature count.

Build it properly, one milestone at a time.