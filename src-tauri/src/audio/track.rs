//! Opening one audio file and wrapping its decoder so the playback speed can
//! change without changing the pitch.
//!
//! At exactly 1.0x the samples pass through untouched (bit-exact). At any
//! other speed they go through the Signalsmith time-stretcher.

use std::fs::File;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::Duration;

use rodio::decoder::DecoderError;
use rodio::source::SeekError;
use rodio::{ChannelCount, Decoder, Sample, SampleRate, Source};
use signalsmith_stretch::Stretch;

use super::error::AudioError;

pub const SUPPORTED_EXTENSIONS: [&str; 4] = ["mp3", "flac", "wav", "ogg"];
pub const MIN_SPEED: f32 = 0.5;
pub const MAX_SPEED: f32 = 2.0;

/// Output frames produced per refill. About 23 ms at 44.1 kHz.
const BLOCK_FRAMES: usize = 1024;

/// State shared between the audio callback and the engine thread.
#[derive(Debug, Default)]
pub struct TrackShared {
    /// Source-time position: frames read from the decoder so far.
    pub pos_frames: AtomicU64,
    /// Set once the decoder is exhausted and the stretcher is drained.
    pub done: AtomicBool,
}

pub struct OpenedTrack {
    pub source: StretchSource,
    pub shared: Arc<TrackShared>,
    pub sample_rate: u32,
    pub duration: Option<Duration>,
}

fn file_label(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

pub fn extension_of(path: &Path) -> Option<String> {
    path.extension().map(|e| e.to_string_lossy().to_lowercase())
}

/// Cheap checks that do not decode anything: exists, is a file, known extension.
pub fn validate_path(path: &Path) -> Result<(), AudioError> {
    match std::fs::metadata(path) {
        Ok(m) if m.is_file() => {}
        Ok(_) => return Err(AudioError::FileMissing(file_label(path))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(AudioError::FileMissing(file_label(path)));
        }
        Err(e) => return Err(AudioError::Io(format!("{}: {e}", file_label(path)))),
    }
    match extension_of(path) {
        Some(ext) if SUPPORTED_EXTENSIONS.contains(&ext.as_str()) => Ok(()),
        Some(ext) => Err(AudioError::UnsupportedFormat(format!(
            ".{ext} files ({})",
            file_label(path)
        ))),
        None => Err(AudioError::UnsupportedFormat(format!(
            "{} has no file extension",
            file_label(path)
        ))),
    }
}

fn map_decoder_error(path: &Path, e: DecoderError) -> AudioError {
    match e {
        DecoderError::UnrecognizedFormat => AudioError::UnsupportedFormat(format!(
            "{} is not a recognised audio file",
            file_label(path)
        )),
        other => AudioError::DecodeFailed(format!("{}: {other}", file_label(path))),
    }
}

/// Open a file for playback. `speed` is the shared speed cell (f32 bits).
pub fn open_track(path: &Path, speed: Arc<AtomicU32>) -> Result<OpenedTrack, AudioError> {
    validate_path(path)?;
    let ext = extension_of(path).unwrap_or_default();

    let file = File::open(path).map_err(|e| AudioError::Io(format!("{}: {e}", file_label(path))))?;
    let len = file
        .metadata()
        .map_err(|e| AudioError::Io(format!("{}: {e}", file_label(path))))?
        .len();

    let inner = Decoder::builder()
        .with_data(file)
        .with_byte_len(len)
        .with_seekable(true)
        .with_hint(&ext)
        .with_gapless(true)
        .build()
        .map_err(|e| map_decoder_error(path, e))?;

    let channels = inner.channels().get() as usize;
    let sample_rate = inner.sample_rate().get();
    let duration = inner.total_duration();
    let shared = Arc::new(TrackShared::default());

    let source = StretchSource {
        inner,
        channels,
        sample_rate,
        stretch: None,
        stretching: false,
        flushed: false,
        ended: false,
        speed,
        shared: shared.clone(),
        frames_read: 0,
        in_buf: Vec::new(),
        out: Vec::new(),
        out_pos: 0,
    };

    Ok(OpenedTrack {
        source,
        shared,
        sample_rate,
        duration,
    })
}

pub struct StretchSource {
    inner: Decoder<File>,
    channels: usize,
    sample_rate: u32,
    /// Created the first time a speed other than 1.0x is used.
    stretch: Option<Stretch>,
    /// True while the stretcher holds buffered audio.
    stretching: bool,
    flushed: bool,
    ended: bool,
    speed: Arc<AtomicU32>,
    shared: Arc<TrackShared>,
    frames_read: u64,
    in_buf: Vec<f32>,
    out: Vec<f32>,
    out_pos: usize,
}

impl StretchSource {
    /// Read up to `frames` frames from the decoder into `in_buf`.
    /// Returns the number of whole frames read.
    fn read_input(&mut self, frames: usize) -> usize {
        self.in_buf.clear();
        let want = frames * self.channels;
        while self.in_buf.len() < want {
            match self.inner.next() {
                Some(s) => self.in_buf.push(s),
                None => break,
            }
        }
        let got = self.in_buf.len() / self.channels;
        self.in_buf.truncate(got * self.channels);
        self.frames_read += got as u64;
        self.shared
            .pos_frames
            .store(self.frames_read, Ordering::Relaxed);
        got
    }

    /// Move whatever the stretcher still holds into `out`, then reset it.
    fn drain_stretcher(&mut self) {
        self.out.clear();
        if let Some(st) = self.stretch.as_mut() {
            let n = st.output_latency();
            self.out.resize(n * self.channels, 0.0);
            st.flush(&mut self.out);
            st.reset();
        }
        self.stretching = false;
    }

    fn finish(&mut self) {
        self.ended = true;
        self.out.clear();
        self.out_pos = 0;
        self.shared.done.store(true, Ordering::Release);
    }

    fn refill(&mut self) {
        self.out.clear();
        self.out_pos = 0;

        let speed = f32::from_bits(self.speed.load(Ordering::Relaxed)).clamp(MIN_SPEED, MAX_SPEED);

        // Exactly 1.0x: pass the samples through untouched.
        if (speed - 1.0).abs() < 0.005 {
            if self.stretching {
                self.drain_stretcher();
                if !self.out.is_empty() {
                    return;
                }
            }
            let got = self.read_input(BLOCK_FRAMES);
            if got == 0 {
                self.finish();
                return;
            }
            std::mem::swap(&mut self.out, &mut self.in_buf);
            return;
        }

        self.stretching = true;
        let want_in = ((BLOCK_FRAMES as f32) * speed).round().max(1.0) as usize;
        let got = self.read_input(want_in);

        if got == 0 {
            if !self.flushed {
                self.flushed = true;
                self.drain_stretcher();
                if !self.out.is_empty() {
                    return;
                }
            }
            self.finish();
            return;
        }

        let out_frames = if got == want_in {
            BLOCK_FRAMES
        } else {
            ((got as f32) / speed).round().max(1.0) as usize
        };

        let (channels, rate) = (self.channels as u32, self.sample_rate);
        let st = self
            .stretch
            .get_or_insert_with(|| Stretch::preset_default(channels, rate));
        self.out.resize(out_frames * self.channels, 0.0);
        st.process(&self.in_buf, &mut self.out);
    }
}

impl Iterator for StretchSource {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        if self.out_pos >= self.out.len() {
            if self.ended {
                return None;
            }
            self.refill();
            if self.out.is_empty() {
                return None;
            }
        }
        let s = self.out[self.out_pos];
        self.out_pos += 1;
        Some(s)
    }
}

impl Source for StretchSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        self.inner.channels()
    }

    fn sample_rate(&self) -> SampleRate {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.inner.try_seek(pos)?;
        if let Some(st) = self.stretch.as_mut() {
            st.reset();
        }
        self.stretching = false;
        self.flushed = false;
        self.ended = false;
        self.out.clear();
        self.out_pos = 0;
        self.frames_read = (pos.as_secs_f64() * self.sample_rate as f64) as u64;
        self.shared
            .pos_frames
            .store(self.frames_read, Ordering::Relaxed);
        self.shared.done.store(false, Ordering::Release);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn speed_cell(v: f32) -> Arc<AtomicU32> {
        Arc::new(AtomicU32::new(v.to_bits()))
    }

    /// Write a 16-bit PCM WAV with a sine tone. Returns the path.
    fn make_wav(name: &str, secs: f32, freq: f32, channels: u16, rate: u32) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("akaplayer-test-{name}.wav"));
        let frames = (secs * rate as f32) as usize;
        let mut data = Vec::with_capacity(frames * channels as usize * 2);
        for n in 0..frames {
            let v = (2.0 * std::f32::consts::PI * freq * n as f32 / rate as f32).sin() * 0.5;
            let s = (v * i16::MAX as f32) as i16;
            for _ in 0..channels {
                data.extend_from_slice(&s.to_le_bytes());
            }
        }
        let mut f = File::create(&path).unwrap();
        let data_len = data.len() as u32;
        f.write_all(b"RIFF").unwrap();
        f.write_all(&(36 + data_len).to_le_bytes()).unwrap();
        f.write_all(b"WAVEfmt ").unwrap();
        f.write_all(&16u32.to_le_bytes()).unwrap();
        f.write_all(&1u16.to_le_bytes()).unwrap();
        f.write_all(&channels.to_le_bytes()).unwrap();
        f.write_all(&rate.to_le_bytes()).unwrap();
        f.write_all(&(rate * channels as u32 * 2).to_le_bytes()).unwrap();
        f.write_all(&(channels * 2).to_le_bytes()).unwrap();
        f.write_all(&16u16.to_le_bytes()).unwrap();
        f.write_all(b"data").unwrap();
        f.write_all(&data_len.to_le_bytes()).unwrap();
        f.write_all(&data).unwrap();
        path
    }

    /// Frequency of the first channel by counting rising zero crossings.
    fn estimate_freq(samples: &[f32], channels: usize, rate: u32) -> f32 {
        let mono: Vec<f32> = samples.iter().step_by(channels).copied().collect();
        let mut crossings = 0usize;
        for w in mono.windows(2) {
            if w[0] <= 0.0 && w[1] > 0.0 {
                crossings += 1;
            }
        }
        crossings as f32 / (mono.len() as f32 / rate as f32)
    }

    fn render_all(path: &Path, speed: f32) -> (Vec<f32>, OpenedTrack) {
        let mut t = open_track(path, speed_cell(speed)).unwrap();
        let samples: Vec<f32> = (&mut t.source).collect();
        (samples, t)
    }

    #[test]
    fn unity_speed_is_passthrough() {
        let p = make_wav("unity", 2.0, 440.0, 2, 44100);
        let (s, t) = render_all(&p, 1.0);
        assert_eq!(s.len(), 2 * 44100 * 2);
        assert!(t.shared.done.load(Ordering::Acquire));
        assert_eq!(t.shared.pos_frames.load(Ordering::Relaxed), 88200);
        let f = estimate_freq(&s, 2, 44100);
        assert!((f - 440.0).abs() < 3.0, "freq {f}");
    }

    #[test]
    fn speed_changes_length_but_not_pitch() {
        let p = make_wav("pitch", 6.0, 440.0, 2, 44100);
        for speed in [0.5_f32, 0.75, 1.25, 1.5, 2.0] {
            let (s, _) = render_all(&p, speed);
            let secs = s.len() as f32 / 2.0 / 44100.0;
            let expected = 6.0 / speed;
            assert!(
                (secs - expected).abs() < 0.3,
                "speed {speed}: {secs}s vs {expected}s"
            );
            // Ignore the first and last half second (stretcher warm-up/tail).
            let skip = 22050 * 2;
            let mid = &s[skip..s.len() - skip];
            let f = estimate_freq(mid, 2, 44100);
            assert!((f - 440.0).abs() < 8.0, "speed {speed}: freq {f}");
        }
    }

    #[test]
    fn seek_sets_position_and_continues() {
        let p = make_wav("seek", 4.0, 440.0, 2, 44100);
        let mut t = open_track(&p, speed_cell(1.0)).unwrap();
        for _ in 0..10000 {
            t.source.next();
        }
        t.source.try_seek(Duration::from_secs(2)).unwrap();
        assert_eq!(t.shared.pos_frames.load(Ordering::Relaxed), 88200);
        let rest: Vec<f32> = (&mut t.source).collect();
        let secs = rest.len() as f32 / 2.0 / 44100.0;
        assert!((secs - 2.0).abs() < 0.05, "remaining {secs}");
    }

    #[test]
    fn speed_can_change_mid_track() {
        let p = make_wav("midchange", 6.0, 440.0, 2, 44100);
        let cell = speed_cell(1.0);
        let mut t = open_track(&p, cell.clone()).unwrap();
        let mut out = Vec::new();
        for _ in 0..(2 * 44100 * 2) {
            out.push(t.source.next().unwrap());
        }
        cell.store(1.5f32.to_bits(), Ordering::Relaxed);
        for _ in 0..(1 * 44100 * 2) {
            out.push(t.source.next().unwrap());
        }
        cell.store(1.0f32.to_bits(), Ordering::Relaxed);
        out.extend(&mut t.source);
        assert!(t.shared.done.load(Ordering::Acquire));
        // 6 s of audio, 1 s of output was sped up by 1.5, so total is shorter.
        let secs = out.len() as f32 / 2.0 / 44100.0;
        assert!(secs < 5.8 && secs > 4.5, "total {secs}");
    }

    #[test]
    fn missing_and_unsupported_files_report_clear_errors() {
        let missing = Path::new("/definitely/not/here.mp3");
        assert!(matches!(
            open_track(missing, speed_cell(1.0)),
            Err(AudioError::FileMissing(_))
        ));
        let bad = std::env::temp_dir().join("akaplayer-test-notes.txt");
        std::fs::write(&bad, b"hello").unwrap();
        assert!(matches!(
            open_track(&bad, speed_cell(1.0)),
            Err(AudioError::UnsupportedFormat(_))
        ));
    }

    #[test]
    fn corrupt_file_is_an_error_not_a_panic() {
        let bad = std::env::temp_dir().join("akaplayer-test-corrupt.flac");
        std::fs::write(&bad, vec![0x42u8; 4096]).unwrap();
        let r = open_track(&bad, speed_cell(1.0));
        assert!(r.is_err());
    }
}
