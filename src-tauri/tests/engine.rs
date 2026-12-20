use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aka_player_lib::audio::{AudioEvent, Engine, Status};

fn make_wav(name: &str, secs: f32) -> PathBuf {
    let path = std::env::temp_dir().join(format!("akaplayer-eng-{name}.wav"));
    let rate = 44100u32;
    let frames = (secs * rate as f32) as usize;
    let mut data = Vec::new();
    for n in 0..frames {
        let v = (2.0 * std::f32::consts::PI * 330.0 * n as f32 / rate as f32).sin() * 0.3;
        let s = (v * i16::MAX as f32) as i16;
        data.extend_from_slice(&s.to_le_bytes());
        data.extend_from_slice(&s.to_le_bytes());
    }
    let mut f = std::fs::File::create(&path).unwrap();
    let len = data.len() as u32;
    f.write_all(b"RIFF").unwrap();
    f.write_all(&(36 + len).to_le_bytes()).unwrap();
    f.write_all(b"WAVEfmt ").unwrap();
    f.write_all(&16u32.to_le_bytes()).unwrap();
    f.write_all(&1u16.to_le_bytes()).unwrap();
    f.write_all(&2u16.to_le_bytes()).unwrap();
    f.write_all(&rate.to_le_bytes()).unwrap();
    f.write_all(&(rate * 4).to_le_bytes()).unwrap();
    f.write_all(&4u16.to_le_bytes()).unwrap();
    f.write_all(&16u16.to_le_bytes()).unwrap();
    f.write_all(b"data").unwrap();
    f.write_all(&len.to_le_bytes()).unwrap();
    f.write_all(&data).unwrap();
    path
}

fn wait_for<F: Fn() -> bool>(what: &str, f: F) {
    let start = Instant::now();
    while !f() {
        if start.elapsed() > Duration::from_secs(20) {
            panic!("timed out waiting for: {what}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Opens the real audio output and plays a few short tones.
/// Run with: cargo test --test engine -- --ignored
#[test]
#[ignore]
fn queue_plays_through_skips_broken_and_reports() {
    let events: Arc<Mutex<Vec<AudioEvent>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    let engine = Engine::new(Arc::new(move |e| sink.lock().unwrap().push(e))).unwrap();

    let a = make_wav("a", 1.5);
    let b = make_wav("b", 1.5);
    let corrupt = std::env::temp_dir().join("akaplayer-eng-corrupt.flac");
    std::fs::write(&corrupt, vec![7u8; 2048]).unwrap();
    let missing = PathBuf::from("/no/such/file.mp3");
    let text = std::env::temp_dir().join("akaplayer-eng-notes.txt");
    std::fs::write(&text, b"x").unwrap();

    // a, corrupt, b  (missing + text are rejected at add time)
    let report = engine
        .add_files(vec![a.clone(), missing, text, corrupt.clone(), b.clone()], false)
        .unwrap();
    assert_eq!(report.added, 3);
    assert_eq!(report.rejected.len(), 2);

    let snap = engine.snapshot().unwrap();
    assert_eq!(snap.state.status, Status::Stopped);
    assert_eq!(snap.state.queue.len(), 3);

    // Play the first track and make sure it reports a duration.
    engine.play(Some(0)).unwrap();
    wait_for("playing", || engine.snapshot().unwrap().state.status == Status::Playing);
    let snap = engine.snapshot().unwrap();
    let dur = snap.state.queue[0].duration_ms.expect("duration known");
    assert!((dur as i64 - 1500).abs() < 50, "duration {dur}");

    // Pause / resume / seek / volume / speed all answer without error.
    engine.pause().unwrap();
    assert_eq!(engine.snapshot().unwrap().state.status, Status::Paused);
    engine.seek(500).unwrap();
    engine.set_volume(0.5).unwrap();
    engine.set_speed(1.5).unwrap();
    let st = engine.snapshot().unwrap().state;
    assert_eq!(st.volume, 0.5);
    assert_eq!(st.speed, 1.5);
    engine.set_speed(1.0).unwrap();
    engine.toggle().unwrap();

    // It must reach track index 2 (the corrupt one is skipped) and then stop.
    wait_for("reached last track", || {
        engine.snapshot().unwrap().state.current_index == Some(2)
    });
    wait_for("stopped at end", || {
        engine.snapshot().unwrap().state.status == Status::Stopped
    });
    let st = engine.snapshot().unwrap().state;
    assert!(st.queue[1].error.is_some(), "corrupt file should be marked");
    assert!(st.queue[0].error.is_none() && st.queue[2].error.is_none());

    // Events were emitted.
    let ev = events.lock().unwrap();
    assert!(ev.iter().any(|e| matches!(e, AudioEvent::State(_))));
    assert!(ev.iter().any(|e| matches!(e, AudioEvent::Position(_))));
    drop(ev);

    // Explicitly playing the broken file reports an error and does not hang.
    let err = engine.play(Some(1));
    assert!(err.is_err());
    let st = engine.snapshot().unwrap().state;
    assert_eq!(st.status, Status::Stopped);
    assert!(st.error.is_some());

    // Next at the end stops cleanly; clear works.
    engine.clear_queue().unwrap();
    let st = engine.snapshot().unwrap().state;
    assert!(st.queue.is_empty());
    assert!(engine.play(None).is_err());
}
