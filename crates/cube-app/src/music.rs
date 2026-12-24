//! Lightweight looped MP3 background music streamer for `cube-app` (powered by `rodio` + `symphonia`).

use std::fs::File;
use std::io::{BufReader, Cursor};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use cube_engine::{MusicTrack, BGM_MASTER_GAIN};
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};

fn loop_start_secs(track: MusicTrack) -> f32 {
    match track {
        MusicTrack::TitleIntro => 22.6,
        _ => 0.0,
    }
}

/// Streams an MP3 from memory, seeking to `loop_start` on every loop (and optionally on initial start).
struct OffsetLoopedMp3 {
    bytes: Arc<[u8]>,
    loop_start: Duration,
    inner: Decoder<Cursor<Arc<[u8]>>>,
}

impl OffsetLoopedMp3 {
    fn open(bytes: Arc<[u8]>, start_at: Duration, loop_start: Duration) -> Option<Self> {
        let mut inner = Decoder::new(Cursor::new(bytes.clone())).ok()?;
        if !start_at.is_zero() {
            let _ = inner.try_seek(start_at);
        }
        Some(Self {
            bytes,
            loop_start,
            inner,
        })
    }
}

impl Iterator for OffsetLoopedMp3 {
    type Item = i16;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(s) = self.inner.next() {
            return Some(s);
        }
        let mut next_dec = Decoder::new(Cursor::new(self.bytes.clone())).ok()?;
        if !self.loop_start.is_zero() {
            let _ = next_dec.try_seek(self.loop_start);
        }
        self.inner = next_dec;
        self.inner.next()
    }
}

impl Source for OffsetLoopedMp3 {
    fn current_frame_len(&self) -> Option<usize> {
        self.inner.current_frame_len()
    }

    fn channels(&self) -> u16 {
        self.inner.channels()
    }

    fn sample_rate(&self) -> u32 {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

pub struct MusicPlayer {
    _stream: Option<OutputStream>,
    handle: Option<OutputStreamHandle>,
    sink: Option<Sink>,
    root: PathBuf,
    current: Option<MusicTrack>,
    current_bytes: Option<Arc<[u8]>>,
    was_in_intro: bool,
    intro_started_at: Option<std::time::Instant>,
    playing: bool,
    volume: f32,
}

impl MusicPlayer {
    pub fn open(root: &Path) -> Self {
        match OutputStream::try_default() {
            Ok((stream, handle)) => Self {
                _stream: Some(stream),
                handle: Some(handle),
                sink: None,
                root: root.join("music"),
                current: None,
                current_bytes: None,
                was_in_intro: false,
                intro_started_at: None,
                playing: false,
                volume: 1.0 * BGM_MASTER_GAIN,
            },
            Err(e) => {
                eprintln!("Music warning: failed to open output stream ({e}), BGM disabled.");
                Self {
                    _stream: None,
                    handle: None,
                    sink: None,
                    root: root.join("music"),
                    current: None,
                    current_bytes: None,
                    was_in_intro: false,
                    intro_started_at: None,
                    playing: false,
                    volume: 1.0 * BGM_MASTER_GAIN,
                }
            }
        }
    }

    pub fn stream_handle(&self) -> Option<&OutputStreamHandle> {
        self.handle.as_ref()
    }

    fn start_offset_track(&mut self, handle: &OutputStreamHandle, bytes: Arc<[u8]>, start_at: Duration, loop_start: Duration) {
        if let Some(old) = self.sink.take() {
            old.stop();
        }
        if let Some(source) = OffsetLoopedMp3::open(bytes, start_at, loop_start) {
            if let Ok(sink) = Sink::try_new(handle) {
                sink.set_volume(self.volume);
                sink.append(source);
                self.sink = Some(sink);
                self.playing = true;
            }
        }
    }

    pub fn update(&mut self, track: MusicTrack, in_intro: bool, enabled: bool, volume: f32) {
        let Some(handle) = self.handle.clone() else {
            return;
        };

        let target_vol = volume.clamp(0.0, 1.0) * BGM_MASTER_GAIN;
        self.volume = target_vol;

        if !enabled || target_vol <= 0.001 {
            if let Some(ref sink) = self.sink {
                if self.playing {
                    sink.pause();
                    self.playing = false;
                }
            }
            // Do NOT clear `was_in_intro` while muted so unmuting after the intro still seeks past 22.6s!
            return;
        }

        let loop_start = Duration::from_secs_f32(loop_start_secs(track));
        let skipped_intro = track == MusicTrack::TitleIntro
            && self.current == Some(MusicTrack::TitleIntro)
            && self.was_in_intro
            && !in_intro
            && self
                .intro_started_at
                .map(|t| t.elapsed() < Duration::from_millis(22_600))
                .unwrap_or(true);

        if skipped_intro {
            if let Some(bytes) = self.current_bytes.clone() {
                self.start_offset_track(&handle, bytes, loop_start, loop_start);
            }
            self.was_in_intro = in_intro;
            return;
        }

        if self.current != Some(track) {
            if let Some(old) = self.sink.take() {
                old.stop();
            }
            self.current = Some(track);
            self.current_bytes = None;
            self.playing = false;
            let path = self.root.join(track.filename());
            if !loop_start.is_zero() {
                let Ok(raw) = std::fs::read(&path) else {
                    eprintln!("Music warning: missing {}", path.display());
                    self.was_in_intro = in_intro;
                    return;
                };
                let bytes: Arc<[u8]> = raw.into();
                // Starting directly on Title (--skip-intro) jumps straight to the 22s Title theme.
                let start_at = if track == MusicTrack::TitleIntro && !in_intro {
                    loop_start
                } else {
                    Duration::ZERO
                };
                self.intro_started_at = if in_intro {
                    Some(std::time::Instant::now())
                } else {
                    None
                };
                self.current_bytes = Some(bytes.clone());
                self.start_offset_track(&handle, bytes, start_at, loop_start);
            } else {
                let Ok(file) = File::open(&path) else {
                    eprintln!("Music warning: missing {}", path.display());
                    self.was_in_intro = in_intro;
                    return;
                };
                let Ok(source) = Decoder::new_looped(BufReader::new(file)) else {
                    eprintln!("Music warning: failed to decode {}", path.display());
                    self.was_in_intro = in_intro;
                    return;
                };
                if let Ok(sink) = Sink::try_new(&handle) {
                    sink.set_volume(self.volume);
                    sink.append(source);
                    self.sink = Some(sink);
                    self.playing = true;
                }
            }
        } else if let Some(ref sink) = self.sink {
            sink.set_volume(self.volume);
            if !self.playing {
                sink.play();
                self.playing = true;
            }
        }
        self.was_in_intro = in_intro;
    }
}
