# AkaPlayer: Architecture

Status: APPROVED 2026-12-19 (all 8 decisions in section 11). Phases 0, 1 and 2 completed. Phase 3 in progress.
Date: 2026-12-19

Scope: Tauri 2, Rust backend, SvelteKit (Svelte 5) + TypeScript frontend, SQLite. Linux (Fedora KDE) first, Windows later.

Principle: less interface, more music. Every module below exists because a roadmap phase needs it.

---

## 1. Inspection of the existing project

What was supplied: the unmodified Tauri + SvelteKit + TypeScript template. Nothing of AkaPlayer exists yet.

| Item | Finding | Action (phase) |
|---|---|---|
| `src-tauri/src/lib.rs` | Template `greet` command only. Lib name `aka_player_lib`, `main.rs` calls `aka_player_lib::run()`. Correct layout. | Replace `greet` with real commands (1) |
| `src/routes/+page.svelte` | Template demo page, light/dark CSS, logos. | Delete, replace with app shell (1, 2) |
| `src/routes/+layout.ts` | `ssr = false`. Correct for Tauri. | Keep |
| `svelte.config.js` | `adapter-static`, fallback `index.html` (SPA mode). Correct. | Keep |
| `vite.config.js` | Port 1420, strict, HMR, ignores `src-tauri`. Standard. | Keep |
| `tauri.conf.json` | `productName` and window title are `aka-player`, window 800x600 with no minimum size, `csp: null`. Identifier `com.akarui.akaplayer`. | Set name "AkaPlayer", min size, real CSP (1) |
| `capabilities/default.json` | `core:default`, `opener:default`. `opener` is not needed for the player. | Remove `opener` if unused (1) |
| `Cargo.toml` | Edition 2024 (needs Rust 1.85 or newer). Author `you`, description `A Tauri App`. Release profile already tuned (LTO, strip, `panic = "abort"`). | Fix metadata (1). See note on `panic = "abort"` below |
| `package.json` | Svelte 5, SvelteKit 2, Vite 8, TypeScript 6. Very recent majors. Frontend uses runes (`$state`). | Keep. Pin only if a toolchain error appears |
| Root `.gitignore` | Supplied content was empty. `node_modules`, `build`, `.svelte-kit` would be committed. | Fix before first commit (1) |
| `README.md` | Template text. | Rewrite (1) |
| `static/*.svg`, `app.html` | Template logos, title "Tauri + SvelteKit + Typescript App", favicon path `favicon.png`. | Replace (1, 2) |
| `src-tauri/icons/` | Referenced by `tauri.conf.json`, contents not supplied. | Need confirmation |

Note on `panic = "abort"`: in release builds a panic in any thread kills the whole app, including playback. Acceptable only if the audio thread never panics. The audio thread will be written to return errors, not unwrap, and this setting will be revisited in Phase 11.

---

## 2. Architecture overview

### 2.1 Layers

```
Svelte UI  --invoke(commands)-->  Tauri command layer (thin)  -->  Domain modules
Svelte UI  <--events-----------   Tauri command layer         <--  Domain modules
```

- The frontend renders state and sends intents ("play track 42", "seek to 90 s"). It holds no audio logic and no business rules.
- The command layer (`commands/`) only validates arguments, calls a domain module, and maps errors. No logic lives there.
- Domain modules know nothing about Tauri. They take plain Rust types and return `Result`. This keeps them testable with `cargo test` and keeps a Windows port cheap.
- The backend is the single source of truth for playback state. The frontend never guesses state; it displays the last snapshot received.

### 2.2 Threads and concurrency

| Component | Runs on | Reason |
|---|---|---|
| Audio engine | One dedicated OS thread owning the output stream and decoder chain | Output stream handles are not safely movable between threads on every platform; audio must never wait on UI or DB |
| Engine control | `std::sync::mpsc` channel of `AudioCommand` enum, UI to audio thread | No extra dependency, no shared locks in the audio path |
| Engine state to UI | Audio thread publishes `PlayerState` snapshots, command layer emits Tauri events | Frontend stays in sync without polling |
| Database | One `rusqlite` connection behind a `Mutex`, WAL mode, used from `spawn_blocking` | SQLite writes are serialized anyway; one connection is simplest and reliable |
| Long jobs (folder scan, Spotify import, matching, downloads) | Tauri async runtime (tokio) | Progress via events, cancellable |

No other background processes. No polling loops. The position timer runs only while playing.

### 2.3 IPC contract (frontend/backend)

Commands (request/response, `invoke`): small, typed, one verb each, for example `player_play(track_id)`, `player_seek(ms)`, `library_import_paths(paths)`, `playlist_create(name)`.

Events (backend to frontend):

| Event | Payload | Rate |
|---|---|---|
| `player://state` | status, current track id, volume, speed, shuffle, repeat, error | on change |
| `player://position` | position ms, duration ms | about 4 per second, only while playing |
| `library://changed` | scope hint | on change |
| `job://progress` | job id, kind, done, total, message | throttled |

Types shared by both sides are defined once in Rust and mirrored in `src/lib/types.ts`. A generator (`ts-rs` or `specta`) is NOT added now; types are mirrored by hand until drift becomes a real problem.

### 2.4 Error handling

One `AppError` enum in `error.rs` (via `thiserror`), serialized to the frontend as `{ code, message }`. `code` is stable and machine-readable (`file_missing`, `decode_failed`, `auth_expired`, `rate_limited`), `message` is human-readable. Raw error strings from libraries never reach the UI. Panics are not used for control flow.

---

## 3. Audio engine

### 3.1 Requirements that decide the choice

Formats MP3, FLAC, WAV, OGG first, more later. Reliable seeking. Gapless. Speed 0.5x to 2.0x without pitch change. A processing chain (EQ, reverb, echo, distortion, enhancement) running in real time on the played samples, with parameters changeable while playing. Linux and Windows output.

### 3.2 Options

| Option | Decode | Output | Gapless | DSP and time-stretch | Verdict |
|---|---|---|---|---|---|
| A. `rodio` | Symphonia (built in) | cpal (built in) | Back-to-back queue, encoder padding trim enabled by default | Custom `Source` wrappers | Chosen for Phase 3 |
| B. `symphonia` + `cpal` directly | Symphonia | cpal | Own implementation | Own chain, full control | Fallback if A hits a wall |
| C. GStreamer (`gstreamer-rs`) | Plugins | Plugins | Built in | Plugin graph (equalizer, rubberband, etc.) | Rejected: heavy system dependency, hard on Windows packaging, large surface for a "lightweight" player |
| D. `libmpv` binding | mpv | mpv | Yes | mpv filters | Rejected: playback logic would live in a C library, poor fit for custom DSP and for "no fake functionality" control |

### 3.3 Decision

Use `rodio` as the playback layer. It wraps Symphonia and cpal, which are the standard pure-Rust decode and output stack, and it supplies seeking, a source queue for back-to-back playback, and a `Source` trait where custom DSP is a few small wrappers. Checked on docs.rs: current line is 0.22 and 0.23, decoder settings expose `gapless`, `coarse_seek` and seekability.

Everything is hidden behind our own `audio::engine` API (`AudioCommand`, `PlayerState`). No other module imports `rodio`. If rodio ever blocks a requirement, Option B replaces the inside of `audio/` without touching the rest of the app. This is the main mitigation for rodio's history of breaking API changes between minor versions.

### 3.4 Known engine facts and risks

1. Speed: rodio's own speed control resamples, so it changes pitch. Pitch-preserving speed needs a time-stretcher. Candidates: `signalsmith-stretch` (Rust wrapper of the Signalsmith Stretch C++ library, high quality, needs a C++ toolchain and libclang at build time) or `wsola` (pure Rust, simpler, lower quality at extremes). Decision deferred to Phase 3/9 with a listening test; tentative preference is Signalsmith for quality, WSOLA if the build burden is unacceptable.
2. Gapless: depends on the files. Back-to-back queueing plus padding trim is gapless for most FLAC/WAV and properly tagged MP3/AAC. Some MP3s without gapless info will still have a tiny gap. "Where possible" in the spec is accurate; we will not claim more.
3. Seeking: accurate seeking in VBR MP3 without an index can be slow or imprecise. Coarse mode is available as a fallback.
4. Format coverage: MP3, FLAC, WAV, OGG Vorbis, AAC/M4A via Symphonia feature flags. Opus: as far as I know Symphonia has no mature Opus decoder. This must be verified in Phase 3 before any promise is made. It matters because some downloaded sources arrive as Opus.
5. Missing/corrupt files: decode errors surface as `AppError`, the track is marked unplayable in the UI, playback skips to the next track, and the engine never panics.
6. Audio device changes (unplug, PipeWire restarts): the engine must detect stream errors and recover or report. Needs real-hardware testing by you.

### 3.5 DSP chain (Phase 9, design only)

Order: input, speed (time-stretch), preamp and EQ (biquad filters: 3-band simple, 10-band graphic), effects (distortion, echo, reverb), enhancement, soft limiter, output. Parameters live in atomics or a lock-free parameter block so the UI never blocks the audio thread. A limiter at the end handles clipping.

"Enhancement" will be restricted to things that are honest: loudness normalization, gentle bass/treble shaping, optional stereo width, soft limiting. The UI text will not claim restoration of missing information and low-quality sources will never be labeled lossless.

---

## 4. Playlist importing and source matching

### 4.1 Hard rules

- Spotify import reads metadata only: playlist name, ordering, track title, artists, album, duration, and similar fields. No Spotify audio is ever accessed.
- No DRM circumvention, no access-control bypass, no restricted-download workarounds.
- Optional adapters that touch external services (for example yt-dlp) are off by default, require explicit user opt-in, and are the user's responsibility for what they are authorized to download. The app does not bundle yt-dlp; the user installs it and points to it.

### 4.2 Spotify import

- OAuth 2.0 Authorization Code flow with PKCE. No client secret exists in the app.
- The user registers their own Spotify developer app and pastes its Client ID in Settings. This avoids hardcoded credentials, and it matches Spotify's current rules (checked December 2026): apps start in the Personal tier, the app owner needs Spotify Premium, one Client ID per developer, a small cap on authorized users (five), and a reduced endpoint set. A shared Client ID shipped inside AkaPlayer would not work for general users.
- Redirect: loopback address `http://127.0.0.1:<port>/callback`, short-lived local listener opened only during login, random `state` parameter, closed immediately after.
- Tokens stored in the OS secret store via the `keyring` crate (Secret Service, which KWallet provides on KDE; Windows Credential Manager later). Never in SQLite, never in logs.
- Endpoints: current user playlists, then playlist items. Spotify renamed `/tracks` to `/items` in February 2026 and changed response fields, and a December 2026 changelog corrected which playlists can be read. The exact endpoints and fields will be re-verified against live documentation at Phase 6 start, not assumed from this document.
- Handled cases: expired token refresh, 401, 403, 429 with `Retry-After`, local-file items, null/unavailable items, pagination.

### 4.3 Source adapters

One trait, several adapters, each independent:

```
trait SourceAdapter {
    fn id(&self) -> &'static str;
    fn search(&self, query: &TrackQuery) -> Result<Vec<Candidate>>;
    fn resolve(&self, candidate: &Candidate) -> Result<PlayableSource>;
    fn availability(&self, source: &SourceRef) -> Availability;
}
```

Planned adapters, in order of priority:

1. Local library (Phase 7): matches an imported playlist track against files the user already owns. This is the safest and most useful source and goes first.
2. yt-dlp (optional, Phase 7/8): external process the user installed. Search and download only for content the user is authorized to access. Disabled until the user enables it and confirms.
3. Others only if you request them (for example a CC-licensed catalogue). None are planned now.

Honest limitation: there is no official public API that lets a third-party desktop app stream full commercial tracks. "Online playback where authorized" therefore means adapters that expose legitimately accessible audio. For a typical Spotify playlist of commercial music, the realistic outcome is local file matching plus whatever the user is authorized to fetch through an optional adapter.

### 4.4 Matching and confidence

Normalize first: lowercase, strip accents and punctuation, remove feature credits and bracketed noise ("remastered", "official video"), keep qualifier words separately ("live", "remix", "acoustic", "karaoke", "cover", "instrumental").

Score (initial weights, to be tuned with real data):

| Signal | Weight |
|---|---|
| Title similarity | 0.40 |
| Artist similarity | 0.30 |
| Duration difference | 0.20 |
| Album similarity | 0.10 |

Veto rules: duration difference above 10 seconds caps the score below the auto-accept line; qualifier mismatch (candidate is "live" or "karaoke" and the target is not) forces review.

Outcomes:

| Score | Status | Behavior |
|---|---|---|
| High (initial threshold 0.85, with no veto) | `matched` | Mapped automatically, confidence shown |
| Middle (0.60 to 0.85) | `needs_review` | Shown with top candidates, never mapped without the user's click |
| Low | `unmatched` | Shown as unmatched |
| Source gone | `unavailable` | Shown with reason |
| User chose it | `manual` | Never overwritten by automatic matching |

Rule: an uncertain match is never applied silently. Automatic retry applies to `unmatched` and `error` only, at most 3 attempts with growing delay, then it stops and shows `failed` with the reason. Every state has a visible indicator.

### 4.5 Replace, retry, refresh, remove

- Replace song: a small search dialog. Search through enabled adapters, or pick a local file. Saving changes the source mapping only. The playlist item, its position and the original imported metadata stay unchanged.
- Retry matching: re-runs matching for that track, respects `manual` status (asks first).
- Refresh metadata: re-reads tags from the local file or re-fetches imported metadata.
- Remove song: removes from the library or playlist. Never deletes a user-owned audio file without an explicit confirmation naming the file. Cache files may be removed, original files never by cache cleanup.

---

## 5. Data model (SQLite)

Database file in the app data directory. `PRAGMA journal_mode = WAL`, `foreign_keys = ON`. Migrations are numbered SQL files applied in order and tracked with `PRAGMA user_version` (no migration library).

Core idea: a track is metadata. How it plays is a separate source mapping. That is what makes "replace song" preserve position and metadata.

```
tracks(id, title, artist, album, album_artist, duration_ms, track_no, disc_no,
       year, artwork_id, origin /*local|spotify*/, external_id, added_at)

sources(id, track_id, kind /*local|cached|remote*/, adapter, location,
        external_ref, codec, container, bitrate, sample_rate, bit_depth,
        lossless, status, confidence, chosen_by /*auto|user*/,
        last_checked_at)

match_attempts(id, track_id, adapter, attempted_at, outcome, best_score, detail)

playlists(id, name, origin /*local|spotify*/, external_id, created_at, updated_at)

playlist_items(id, playlist_id, position, track_id)   -- UNIQUE(playlist_id, position)

cache_entries(source_id, path, size_bytes, state, created_at, last_played_at)

artwork(id, hash, path)

settings(key, value)   -- playback prefs, EQ, effects, quality, cache dir, limits
```

Notes: reordering renumbers positions inside one transaction (playlist sizes make this cheap). Duplicate tracks in a playlist are allowed by design, because `playlist_items` has its own id. No secrets in the database. Missing-file detection runs on demand and at startup, updating `status`; it never deletes rows by itself.

---

## 6. Directory structure

Adjusted from the roadmap's suggestion. Additions are marked and justified; modules are created only in the phase that needs them.

```
AkaPlayer/
├── src/
│   ├── app.html
│   ├── routes/
│   │   ├── +layout.ts                  (exists)
│   │   ├── +layout.svelte              app shell: sidebar, player bar
│   │   ├── library/+page.svelte
│   │   ├── playlists/+page.svelte
│   │   ├── now-playing/+page.svelte
│   │   └── settings/+page.svelte
│   └── lib/
│       ├── components/
│       ├── stores/                     *.svelte.ts rune-based state
│       ├── services/                   thin typed wrappers over invoke/listen
│       ├── styles/                     tokens.css, global.css
│       └── types.ts
│
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── capabilities/default.json
│   ├── migrations/                     numbered .sql files            (added: schema history)
│   └── src/
│       ├── main.rs
│       ├── lib.rs                      builder, plugin and state setup
│       ├── error.rs                    AppError                       (added)
│       ├── state.rs                    shared app state handles       (added)
│       ├── commands/                   thin Tauri command layer       (added: keeps domain free of Tauri)
│       ├── audio/                      engine, thread, queue, later dsp/
│       ├── library/                    scanner, tag reading, artwork
│       ├── playlists/
│       ├── import/                     spotify/ (oauth, client)       (added: roadmap had no home for it)
│       ├── matching/                   scoring, adapters/
│       ├── cache/
│       ├── database/                   connection, migrations, queries
│       └── settings/                   typed settings over `settings` table (added)
│
├── static/
├── package.json
├── README.md
├── ROADMAP.md
├── ARCHITECTURE.md
├── CHANGELOG.md
└── .gitignore
```

Frontend routing: the four main sections are real SvelteKit routes in SPA mode, so navigation state and keyboard access come from the framework instead of custom code. The player bar lives in the layout so playback UI persists across routes.

---

## 7. Dependencies and justification

Introduced only in the phase shown. Exact versions are chosen with `cargo add` / `npm install` at that time and the lockfile is committed.

| Dependency | Phase | Why | Alternative considered |
|---|---|---|---|
| `tauri`, `tauri-build` | 1 (exists) | Shell | none |
| `serde`, `serde_json` | 1 (exists) | IPC types | none |
| `thiserror` | 1 | `AppError` | hand-written impls, more code |
| `tauri-plugin-dialog` | 3/4 | Native file and folder picker | custom picker, worse |
| `rodio` | 3 | Playback, queue, seek (wraps cpal + Symphonia) | Option B, see 3.2 |
| `rusqlite` (feature `bundled`) | 4 | SQLite, synchronous, small | `sqlx` (async, macros, heavier, unneeded) |
| `lofty` | 4 | Tags and embedded artwork for all target formats | `symphonia` metadata only, weaker tag coverage |
| `walkdir` | 4 | Folder scan | `std::fs` recursion, more code and edge cases |
| `reqwest` (rustls) | 6 | Spotify HTTP | `ureq` is smaller but blocking; async is needed for jobs |
| `keyring` | 6 | OAuth token storage | file storage, rejected as insecure |
| `sha2`, `rand`, `base64` | 6 | PKCE verifier and challenge, `state` | none |
| `tokio` (via Tauri runtime) | 6 | Jobs, loopback listener | none |
| time-stretch crate | 3 or 9 | Pitch-preserving speed | see 3.4 |
| `souvlaki` | proposal | MPRIS (KDE media controls, media keys) and Windows SMTC | none; needs your approval, not in the roadmap |

Frontend: no UI framework, no component library, no icon pack. A small set of inline SVG icons. System font stack or one bundled font file. This keeps the bundle and CPU use small.

---

## 8. Linux system dependencies (Fedora)

To be confirmed against your machine with the Phase 0 commands. Expected set:

- Tauri 2 build: `webkit2gtk4.1-devel`, `openssl-devel`, `curl`, `wget`, `file`, `libappindicator-gtk3-devel`, `librsvg2-devel`, `libxdo-devel`, and the C development group (`sudo dnf group install "c-development"`).
- Audio output (cpal): `alsa-lib-devel`. Runtime audio goes through PipeWire's ALSA/Pulse compatibility.
- Time-stretch with Signalsmith (only if chosen): `clang`, `clang-devel` (libclang for bindgen), C++ compiler.
- Rust: 1.85 or newer (edition 2024). Node: current LTS.
- Optional later: `yt-dlp` (user-installed) and `ffmpeg` only if a transcoding feature is approved. ffmpeg is NOT assumed.

---

## 9. Technical limitations (stated up front)

1. No official way to stream or download Spotify audio. Spotify is metadata only, by design and by rule.
2. Spotify access is restricted: Premium on the developer account, one Client ID, five authorized users, reduced endpoints that changed twice in 2026. Import code may need maintenance when Spotify changes the API again.
3. Matching quality depends on adapters. Without an optional online adapter, only locally owned files can match.
4. Gapless is best effort per file (see 3.4).
5. Opus support is unverified (see 3.4).
6. Quality settings (high, medium, low) apply to sources that offer multiple qualities. Local files are always "original". Downloading at a chosen quality is limited to what the adapter exposes; transcoding would need ffmpeg and is not planned. Reported source info (codec, bitrate, sample rate, lossless or lossy) comes from the actual file or adapter metadata.
7. Pitch-preserving speed adds latency and some artifacts at extreme rates, especially on percussive material.
8. WebKitGTK is the Linux webview. Heavy CSS (large blurs, many gradients, continuous animation) costs CPU there. The visual design will use static gradients and short transitions, and the position display updates at about 4 Hz.
9. `panic = "abort"` in release (see section 1).
10. Windows is not tested during development. Code stays portable, but real Windows validation waits for Phase 11.

---

## 10. Milestones

Roadmap phases are the milestones. One at a time. A phase is closed only when its acceptance criteria pass on your machine and you report the result.

| Phase | Name | Main output | Status |
|---|---|---|---|
| 0 | Inspection and architecture | This document | COMPLETED |
| 1 | Application foundation | Clean Tauri shell, `invoke` round trip, error type, config fixes | COMPLETED |
| 2 | UI foundation | Design tokens, shell, four routes, no fake controls | COMPLETED |
| 3 | Audio playback engine | Real playback, seek, volume, speed, state sync | IN PROGRESS |
| 4 | Local music library | Import, tags, artwork, search, SQLite | NOT STARTED |
| 5 | Playlist management | CRUD, reorder, persistence | NOT STARTED |
| 6 | Spotify metadata import | PKCE OAuth, ordered import | NOT STARTED |
| 7 | Source matching | Adapters, scoring, review, replace flow | NOT STARTED |
| 8 | Offline and caching | Cache, indexing, cleanup | NOT STARTED |
| 9 | Audio processing | EQ, effects, enhancement, speed quality | NOT STARTED |
| 10 | Quality settings | Quality selection and source info | NOT STARTED |
| 11 | Polish and optimization | Stability, packaging, Windows investigation | NOT STARTED |

One boundary decision for approval: the roadmap puts "playback speed" in Phase 3 and "pitch preserved where supported" in Phase 9. Proposal: Phase 3 ships speed control with the best available time-stretcher so the 0.5x to 2.0x control is real from day one, and Phase 9 only tunes it. This avoids shipping a control that changes pitch.

---

## 11. Decisions that need your approval

1. Audio engine: `rodio` behind our own `audio::engine` API, with Option B as the fallback (section 3.3).
2. SQLite access via `rusqlite` with hand-rolled migrations, not `sqlx` (section 7).
3. Frontend: four SvelteKit routes in SPA mode, rune-based stores, no UI or icon library (section 6).
4. Spotify: user-supplied Client ID, PKCE, loopback redirect, `keyring` for tokens (section 4.2).
5. Source adapters: local library first; yt-dlp as an opt-in, user-installed, off-by-default adapter (section 4.3).
6. Directory additions: `commands/`, `error.rs`, `state.rs`, `import/`, `settings/`, `migrations/` (section 6).
7. Time-stretching starts in Phase 3 rather than Phase 9 (section 10).
8. Optional, can be refused: `souvlaki` for KDE media controls and media keys.

---

## 12. Phase 3 implementation notes

Written while building Phase 3. These describe what the code does, not promises.

- Library versions: rodio 0.23 (in this line `Sink` became `Player` and `OutputStream` became `MixerDeviceSink`; it uses cpal 0.18), Symphonia 0.5.5, signalsmith-stretch 0.1.3. Enabled decoders: MP3, FLAC, WAV (PCM), OGG Vorbis. AAC/M4A and Opus are not enabled.
- Only `src-tauri/src/audio/` imports rodio and the stretcher. The Tauri layer (`commands/player.rs`) calls the `Engine` handle; the engine reports through an emitter closure, so `audio/` has no Tauri dependency.
- Threading: one thread named `audio-engine` owns the output device, the player and the queue. While paused or stopped it blocks on its command channel (no polling). While playing it wakes every 250 ms on a fixed deadline, even if commands keep arriving.
- Speed: `StretchSource` wraps the decoder. At exactly 1.0x samples pass through unchanged. At other speeds blocks go through Signalsmith, whose input and output lengths differ. Position is tracked in source time (frames read), so the seek bar is correct at any speed. Offline tests confirm pitch stays within a few Hz of the original from 0.5x to 2.0x.
- Gapless: when a track's duration is known and less than 8 s (output time) remains, the next playable track is opened and queued inside the same player, so rodio hands over without a gap. If the duration is unknown the next track starts when the current one finishes, which can leave a short gap. At speeds other than 1.0x the next track's stretcher has a warm-up of roughly 60 ms.
- Errors: files are validated when added (exists, is a file, supported extension). Decode problems appear when a file is opened. Such files are marked in the queue and skipped during auto-advance. A track that stops far earlier than its known duration reports "ended early".
- Output device: opened on first play, not at startup. A cpal "device not available" error pauses playback and keeps the position; pressing play reopens the default device and resumes. The output stream stays open while stopped.
- Known limits: volume and speed reset on restart (settings table arrives with the database); titles come from file names and durations are known only after a file has been opened (Phase 4 adds tags); no shuffle or repeat yet; seeking blocks the engine thread until the audio callback answers, so a dead device could stall it (callers time out after 5 s).
- Build requirement: signalsmith-stretch compiles C++ and uses bindgen. Fedora needs `clang-devel` and `gcc-c++`. Windows will need LLVM (revisit in Phase 11).
- Tests: `cargo test` runs offline unit tests (pass-through, pitch, seek, speed change, error cases). `cargo test --test engine -- --ignored` runs an engine test that opens the real audio output and plays short tones.
