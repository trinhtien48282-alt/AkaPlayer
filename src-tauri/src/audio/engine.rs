//! The audio engine: one dedicated thread that owns the output device and the
//! playback queue. Everything else talks to it through `Engine`.
//!
//! No Tauri types here. The Tauri layer passes in an emitter closure.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use rodio::{CpalErrorKind, DeviceSinkBuilder, MixerDeviceSink, Player};

use super::error::AudioError;
use super::track::{self, MAX_SPEED, MIN_SPEED, TrackShared};
use super::types::{
    AddReport, AudioEvent, PlayerError, PlayerState, QueueItem, Rejected, Snapshot, Status,
};

/// How often the engine wakes up while playing.
const TICK: Duration = Duration::from_millis(250);
/// Start loading the next track when this little is left (output time).
const PRELOAD_MS: f32 = 8000.0;
/// "Previous" restarts the current track when it is further in than this.
const RESTART_THRESHOLD_MS: u64 = 3000;
/// How long a caller waits for the engine thread to answer.
const REPLY_TIMEOUT: Duration = Duration::from_secs(5);

pub type Emitter = Arc<dyn Fn(AudioEvent) + Send + Sync>;

// ---------------------------------------------------------------------------
// Public handle
// ---------------------------------------------------------------------------

enum Command {
    Snapshot,
    AddFiles { paths: Vec<PathBuf>, autoplay: bool },
    Play(Option<usize>),
    Pause,
    Toggle,
    Next,
    Prev,
    Seek(u64),
    SetVolume(f32),
    SetSpeed(f32),
    ClearQueue,
}

enum Response {
    Done,
    Snapshot(Snapshot),
    Added(AddReport),
    Failed(AudioError),
}

struct Request {
    command: Command,
    reply: Sender<Response>,
}

/// Cheap handle to the audio thread. Safe to share between threads.
pub struct Engine {
    tx: Sender<Request>,
}

impl Engine {
    pub fn new(emit: Emitter) -> Result<Self, AudioError> {
        let (tx, rx) = mpsc::channel::<Request>();
        thread::Builder::new()
            .name("audio-engine".into())
            .spawn(move || Worker::new(emit).run(rx))
            .map_err(|_| AudioError::EngineUnavailable)?;
        Ok(Engine { tx })
    }

    fn call(&self, command: Command) -> Result<Response, AudioError> {
        let (reply, answer) = mpsc::channel();
        self.tx
            .send(Request { command, reply })
            .map_err(|_| AudioError::EngineUnavailable)?;
        match answer.recv_timeout(REPLY_TIMEOUT) {
            Ok(Response::Failed(e)) => Err(e),
            Ok(r) => Ok(r),
            Err(_) => Err(AudioError::EngineUnavailable),
        }
    }

    fn call_done(&self, command: Command) -> Result<(), AudioError> {
        self.call(command).map(|_| ())
    }

    pub fn snapshot(&self) -> Result<Snapshot, AudioError> {
        match self.call(Command::Snapshot)? {
            Response::Snapshot(s) => Ok(s),
            _ => Err(AudioError::EngineUnavailable),
        }
    }

    /// Add files to the end of the queue. Starts playing the first added file
    /// when `autoplay` is set and nothing is playing.
    pub fn add_files(&self, paths: Vec<PathBuf>, autoplay: bool) -> Result<AddReport, AudioError> {
        match self.call(Command::AddFiles { paths, autoplay })? {
            Response::Added(r) => Ok(r),
            _ => Err(AudioError::EngineUnavailable),
        }
    }

    /// `Some(i)` plays queue item `i`; `None` resumes.
    pub fn play(&self, index: Option<usize>) -> Result<(), AudioError> {
        self.call_done(Command::Play(index))
    }
    pub fn pause(&self) -> Result<(), AudioError> {
        self.call_done(Command::Pause)
    }
    pub fn toggle(&self) -> Result<(), AudioError> {
        self.call_done(Command::Toggle)
    }
    pub fn next(&self) -> Result<(), AudioError> {
        self.call_done(Command::Next)
    }
    pub fn prev(&self) -> Result<(), AudioError> {
        self.call_done(Command::Prev)
    }
    pub fn seek(&self, position_ms: u64) -> Result<(), AudioError> {
        self.call_done(Command::Seek(position_ms))
    }
    pub fn set_volume(&self, value: f32) -> Result<(), AudioError> {
        self.call_done(Command::SetVolume(value))
    }
    pub fn set_speed(&self, value: f32) -> Result<(), AudioError> {
        self.call_done(Command::SetSpeed(value))
    }
    pub fn clear_queue(&self) -> Result<(), AudioError> {
        self.call_done(Command::ClearQueue)
    }
}

// ---------------------------------------------------------------------------
// Worker (runs on the audio thread)
// ---------------------------------------------------------------------------

struct Loaded {
    queue_id: u64,
    shared: Arc<TrackShared>,
    sample_rate: u32,
}

impl Loaded {
    fn position_ms(&self) -> u64 {
        let frames = self.shared.pos_frames.load(Ordering::Relaxed);
        frames * 1000 / self.sample_rate.max(1) as u64
    }
}

struct Worker {
    emit: Emitter,

    output: Option<MixerDeviceSink>,
    device_lost: Arc<AtomicBool>,
    player: Option<Player>,
    /// Tracks currently inside the player, in play order. Front = audible.
    loaded: VecDeque<Loaded>,

    queue: Vec<QueueItem>,
    next_id: u64,
    current: Option<usize>,
    status: Status,
    volume: f32,
    speed: Arc<AtomicU32>,
    error: Option<PlayerError>,
    /// Position to resume from after the output device was lost.
    resume_ms: u64,

    last_state: Option<PlayerState>,
    last_pos_ms: u64,
}

fn gain(volume: f32) -> f32 {
    // A squared curve feels closer to linear loudness than a raw gain.
    volume * volume
}

impl Worker {
    fn new(emit: Emitter) -> Self {
        Worker {
            emit,
            output: None,
            device_lost: Arc::new(AtomicBool::new(false)),
            player: None,
            loaded: VecDeque::new(),
            queue: Vec::new(),
            next_id: 1,
            current: None,
            status: Status::Stopped,
            volume: 0.8,
            speed: Arc::new(AtomicU32::new(1.0f32.to_bits())),
            error: None,
            resume_ms: 0,
            last_state: None,
            last_pos_ms: 0,
        }
    }

    fn run(mut self, rx: Receiver<Request>) {
        let mut next_tick = Instant::now() + TICK;
        loop {
            let request = if self.status == Status::Playing {
                // Wait for a command, but never past the next tick, even when
                // commands keep arriving (for example while dragging a slider).
                let wait = next_tick.saturating_duration_since(Instant::now());
                match rx.recv_timeout(wait) {
                    Ok(r) => Some(r),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            } else {
                // Not playing: sleep until a command arrives. No polling.
                match rx.recv() {
                    Ok(r) => Some(r),
                    Err(_) => break,
                }
            };

            let mut changed = false;
            if let Some(req) = request {
                let response = self.handle(req.command);
                let _ = req.reply.send(response);
                changed = true;
            }

            if self.status == Status::Playing {
                if Instant::now() >= next_tick {
                    changed |= self.tick();
                    next_tick = Instant::now() + TICK;
                }
            } else {
                next_tick = Instant::now() + TICK;
            }

            if changed {
                self.publish();
            }
            self.emit_position();
        }
    }

    // ----- state helpers ---------------------------------------------------

    fn speed_value(&self) -> f32 {
        f32::from_bits(self.speed.load(Ordering::Relaxed))
    }

    fn state(&self) -> PlayerState {
        PlayerState {
            status: self.status,
            queue: self.queue.clone(),
            current_index: self.current,
            volume: self.volume,
            speed: self.speed_value(),
            error: self.error.clone(),
        }
    }

    fn position_ms(&self) -> u64 {
        match self.loaded.front() {
            Some(l) => l.position_ms(),
            None if self.status == Status::Paused => self.resume_ms,
            None => 0,
        }
    }

    fn publish(&mut self) {
        let state = self.state();
        if self.last_state.as_ref() != Some(&state) {
            self.last_state = Some(state.clone());
            (self.emit)(AudioEvent::State(state));
        }
    }

    fn emit_position(&mut self) {
        let pos = self.position_ms();
        if pos != self.last_pos_ms {
            self.last_pos_ms = pos;
            (self.emit)(AudioEvent::Position(pos));
        }
    }

    fn index_of(&self, id: u64) -> Option<usize> {
        self.queue.iter().position(|q| q.id == id)
    }

    fn set_error(&mut self, e: &AudioError) {
        self.error = Some(PlayerError::from(e));
    }

    // ----- commands --------------------------------------------------------

    fn handle(&mut self, command: Command) -> Response {
        let result = match command {
            Command::Snapshot => {
                return Response::Snapshot(Snapshot {
                    state: self.state(),
                    position_ms: self.position_ms(),
                });
            }
            Command::AddFiles { paths, autoplay } => {
                self.error = None;
                return Response::Added(self.add_files(paths, autoplay));
            }
            Command::Play(Some(i)) => {
                self.error = None;
                self.play_index(i)
            }
            Command::Play(None) => {
                self.error = None;
                self.resume()
            }
            Command::Pause => self.pause(),
            Command::Toggle => {
                self.error = None;
                match self.status {
                    Status::Playing => self.pause(),
                    _ => self.resume(),
                }
            }
            Command::Next => {
                self.error = None;
                self.next()
            }
            Command::Prev => {
                self.error = None;
                self.prev()
            }
            Command::Seek(ms) => self.seek(ms),
            Command::SetVolume(v) => {
                self.set_volume(v);
                Ok(())
            }
            Command::SetSpeed(v) => {
                self.set_speed(v);
                Ok(())
            }
            Command::ClearQueue => {
                self.clear_queue();
                Ok(())
            }
        };
        match result {
            Ok(()) => Response::Done,
            Err(e) => {
                self.set_error(&e);
                Response::Failed(e)
            }
        }
    }

    fn add_files(&mut self, paths: Vec<PathBuf>, autoplay: bool) -> AddReport {
        let first_new = self.queue.len();
        let mut rejected = Vec::new();
        for path in paths {
            match track::validate_path(&path) {
                Ok(()) => {
                    let title = path
                        .file_stem()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_else(|| path.display().to_string());
                    self.queue.push(QueueItem {
                        id: self.next_id,
                        path: path.to_string_lossy().into_owned(),
                        title,
                        duration_ms: None,
                        error: None,
                    });
                    self.next_id += 1;
                }
                Err(e) => rejected.push(Rejected {
                    path: path.to_string_lossy().into_owned(),
                    reason: e.to_string(),
                }),
            }
        }
        let added = self.queue.len() - first_new;
        if autoplay && added > 0 && self.status == Status::Stopped {
            if let Err(e) = self.play_index(first_new) {
                self.set_error(&e);
            }
        }
        AddReport { added, rejected }
    }

    fn clear_queue(&mut self) {
        self.stop_playback();
        self.queue.clear();
        self.current = None;
        self.resume_ms = 0;
        self.error = None;
    }

    fn set_volume(&mut self, value: f32) {
        self.volume = value.clamp(0.0, 1.0);
        if let Some(p) = &self.player {
            p.set_volume(gain(self.volume));
        }
    }

    fn set_speed(&mut self, value: f32) {
        let v = (value.clamp(MIN_SPEED, MAX_SPEED) * 100.0).round() / 100.0;
        self.speed.store(v.to_bits(), Ordering::Relaxed);
    }

    fn pause(&mut self) -> Result<(), AudioError> {
        if self.status == Status::Playing {
            if let Some(p) = &self.player {
                p.pause();
            }
            self.status = Status::Paused;
        }
        Ok(())
    }

    fn resume(&mut self) -> Result<(), AudioError> {
        if let Some(p) = &self.player {
            p.play();
            self.status = Status::Playing;
            return Ok(());
        }
        // No player: stopped, or the output device was lost.
        let index = match self.current {
            Some(i) => i,
            None if !self.queue.is_empty() => 0,
            None => return Err(AudioError::InvalidArgument("The queue is empty".into())),
        };
        let start = std::mem::take(&mut self.resume_ms);
        self.start_track(index, start, false)
    }

    fn play_index(&mut self, index: usize) -> Result<(), AudioError> {
        if index >= self.queue.len() {
            return Err(AudioError::InvalidArgument("No such queue item".into()));
        }
        self.resume_ms = 0;
        self.start_track(index, 0, false)
    }

    fn next(&mut self) -> Result<(), AudioError> {
        let paused = self.status == Status::Paused;
        let from = self.current.map(|i| i + 1).unwrap_or(0);
        match self.start_first_playable(from, paused) {
            Ok(true) => Ok(()),
            Ok(false) => {
                self.stop_playback();
                Ok(())
            }
            Err(e) => Err(e),
        }
    }

    fn prev(&mut self) -> Result<(), AudioError> {
        let Some(cur) = self.current else {
            return Ok(());
        };
        let paused = self.status == Status::Paused;
        if self.position_ms() > RESTART_THRESHOLD_MS || cur == 0 {
            return self.restart_current(cur, paused);
        }
        for i in (0..cur).rev() {
            if self.queue[i].error.is_some() {
                continue;
            }
            match self.start_track(i, 0, paused) {
                Ok(()) => return Ok(()),
                Err(e) if e.is_track_error() => continue,
                Err(e) => return Err(e),
            }
        }
        self.restart_current(cur, paused)
    }

    fn restart_current(&mut self, index: usize, paused: bool) -> Result<(), AudioError> {
        if self.player.is_some() && !self.loaded.is_empty() {
            return self.seek(0);
        }
        self.start_track(index, 0, paused)
    }

    fn seek(&mut self, position_ms: u64) -> Result<(), AudioError> {
        let Some(player) = self.player.as_ref() else {
            return Err(AudioError::InvalidArgument("Nothing is playing".into()));
        };
        if self.device_lost.load(Ordering::Relaxed) {
            return Err(AudioError::Device("The audio device was disconnected".into()));
        }
        let mut target = position_ms;
        if let Some(duration) = self
            .current
            .and_then(|i| self.queue.get(i))
            .and_then(|q| q.duration_ms)
        {
            // Stay a little before the end so the track does not skip.
            target = target.min(duration.saturating_sub(250));
        }
        player
            .try_seek(Duration::from_millis(target))
            .map_err(|e| AudioError::SeekFailed(e.to_string()))
    }

    // ----- playback --------------------------------------------------------

    fn ensure_output(&mut self) -> Result<(), AudioError> {
        if self.output.is_some() && !self.device_lost.load(Ordering::Relaxed) {
            return Ok(());
        }
        self.player = None;
        self.loaded.clear();
        self.output = None;
        self.device_lost.store(false, Ordering::Relaxed);

        let lost = self.device_lost.clone();
        let mut sink = DeviceSinkBuilder::from_default_device()
            .map_err(|e| AudioError::Device(e.to_string()))?
            .with_error_callback(move |err| {
                if matches!(err.kind(), CpalErrorKind::DeviceNotAvailable) {
                    lost.store(true, Ordering::Relaxed);
                }
            })
            .open_sink_or_fallback()
            .map_err(|e| AudioError::Device(e.to_string()))?;
        sink.log_on_drop(false);
        self.output = Some(sink);
        Ok(())
    }

    /// Replace whatever is playing with queue item `index`.
    fn start_track(&mut self, index: usize, start_ms: u64, paused: bool) -> Result<(), AudioError> {
        let path = match self.queue.get(index) {
            Some(q) => q.path.clone(),
            None => return Err(AudioError::InvalidArgument("No such queue item".into())),
        };

        // Stop the old player first so the old and new track never overlap.
        self.player = None;
        self.loaded.clear();

        let opened = match track::open_track(Path::new(&path), self.speed.clone()) {
            Ok(o) => o,
            Err(e) => {
                if e.is_track_error() {
                    self.queue[index].error = Some(e.to_string());
                }
                self.current = Some(index);
                self.status = Status::Stopped;
                return Err(e);
            }
        };
        if let Err(e) = self.ensure_output() {
            self.status = Status::Stopped;
            return Err(e);
        }
        let Some(output) = self.output.as_ref() else {
            return Err(AudioError::Device("No output device".into()));
        };

        let player = Player::connect_new(output.mixer());
        player.set_volume(gain(self.volume));
        if paused {
            player.pause();
        }
        let queue_id = self.queue[index].id;
        player.append(opened.source);
        self.loaded.push_back(Loaded {
            queue_id,
            shared: opened.shared,
            sample_rate: opened.sample_rate,
        });

        self.queue[index].duration_ms = opened.duration.map(|d| d.as_millis() as u64);
        self.queue[index].error = None;
        self.current = Some(index);
        self.status = if paused { Status::Paused } else { Status::Playing };

        if start_ms > 0 {
            if let Err(e) = player.try_seek(Duration::from_millis(start_ms)) {
                self.error = Some(PlayerError::from(&AudioError::SeekFailed(e.to_string())));
            }
        }
        self.player = Some(player);
        Ok(())
    }

    /// Try queue items from `from` onward until one starts. Files that cannot
    /// be played are marked and skipped. `Ok(false)` means nothing was left.
    fn start_first_playable(&mut self, from: usize, paused: bool) -> Result<bool, AudioError> {
        for i in from..self.queue.len() {
            if self.queue[i].error.is_some() {
                continue;
            }
            match self.start_track(i, 0, paused) {
                Ok(()) => return Ok(true),
                Err(e) if e.is_track_error() => {
                    self.set_error(&e);
                    continue;
                }
                Err(e) => return Err(e),
            }
        }
        Ok(false)
    }

    fn stop_playback(&mut self) {
        self.player = None;
        self.loaded.clear();
        self.status = Status::Stopped;
        self.resume_ms = 0;
    }

    // ----- periodic work (only runs while playing) --------------------------

    /// Returns true when something the UI shows has changed.
    fn tick(&mut self) -> bool {
        if self.device_lost.load(Ordering::Relaxed) {
            self.handle_device_lost();
            return true;
        }
        let mut changed = false;
        while self
            .loaded
            .front()
            .is_some_and(|l| l.shared.done.load(Ordering::Acquire))
        {
            self.on_front_finished();
            changed = true;
            if self.status != Status::Playing {
                return true;
            }
        }
        changed |= self.preload_next();
        changed
    }

    fn handle_device_lost(&mut self) {
        self.resume_ms = self.position_ms();
        self.player = None;
        self.loaded.clear();
        self.output = None;
        self.device_lost.store(false, Ordering::Relaxed);
        self.status = Status::Paused;
        self.set_error(&AudioError::Device(
            "The audio device was disconnected. Press play to continue.".into(),
        ));
    }

    fn on_front_finished(&mut self) {
        let Some(done) = self.loaded.pop_front() else {
            return;
        };

        // A file that stops long before its known end is probably damaged.
        if let Some(item) = self.queue.iter().find(|q| q.id == done.queue_id) {
            if let Some(duration) = item.duration_ms {
                if done.position_ms() + 2000 < duration {
                    let msg = format!("\"{}\" ended early. The file may be damaged.", item.title);
                    self.error = Some(PlayerError {
                        code: "decode_failed".into(),
                        message: msg,
                    });
                }
            }
        }

        if let Some(next_id) = self.loaded.front().map(|l| l.queue_id) {
            // Gapless: the next track was already queued and is now audible.
            self.current = self.index_of(next_id);
            return;
        }

        let from = self.index_of(done.queue_id).map(|i| i + 1).unwrap_or(0);
        match self.start_first_playable(from, false) {
            Ok(true) => {}
            Ok(false) => self.stop_playback(),
            Err(e) => {
                self.set_error(&e);
                self.stop_playback();
            }
        }
    }

    /// Queue the next track inside the player shortly before the current one
    /// ends, so the hand-over has no gap. Returns true if the queue changed.
    fn preload_next(&mut self) -> bool {
        if self.loaded.len() != 1 || self.player.is_none() {
            return false;
        }
        let Some(front) = self.loaded.front() else {
            return false;
        };
        let Some(cur_idx) = self.index_of(front.queue_id) else {
            return false;
        };
        let Some(duration) = self.queue[cur_idx].duration_ms else {
            return false; // unknown length: fall back to start-on-finish
        };
        let remaining = duration.saturating_sub(front.position_ms()) as f32 / self.speed_value();
        if remaining > PRELOAD_MS {
            return false;
        }

        let mut changed = false;
        for i in (cur_idx + 1)..self.queue.len() {
            if self.queue[i].error.is_some() {
                continue;
            }
            match track::open_track(Path::new(&self.queue[i].path), self.speed.clone()) {
                Ok(o) => {
                    let Some(player) = self.player.as_ref() else {
                        return changed;
                    };
                    player.append(o.source);
                    self.queue[i].duration_ms = o.duration.map(|d| d.as_millis() as u64);
                    self.loaded.push_back(Loaded {
                        queue_id: self.queue[i].id,
                        shared: o.shared,
                        sample_rate: o.sample_rate,
                    });
                    return true;
                }
                Err(e) => {
                    self.queue[i].error = Some(e.to_string());
                    changed = true;
                }
            }
        }
        changed
    }
}

impl From<&AudioError> for PlayerError {
    fn from(e: &AudioError) -> Self {
        PlayerError {
            code: e.code().to_string(),
            message: e.to_string(),
        }
    }
}
