//! Lightweight looped MP3 background music streamer for `cube-app` (powered by `rodio` + `symphonia`).

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use cube_engine::MusicTrack;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};

pub struct MusicPlayer {
    _stream: Option<OutputStream>,
    handle: Option<OutputStreamHandle>,
    sink: Option<Sink>,
    root: PathBuf,
    current: Option<MusicTrack>,
    playing: bool,
    volume: f32,
}

/// Master gain multiplier so the default 50% Music Vol slider sits comfortably under SFX.
const BGM_MASTER_GAIN: f32 = 0.58;

impl MusicPlayer {
    pub fn open(root: &Path) -> Self {
        match OutputStream::try_default() {
            Ok((stream, handle)) => Self {
                _stream: Some(stream),
                handle: Some(handle),
                sink: None,
                root: root.join("music"),
                current: None,
                playing: false,
                volume: 0.50 * BGM_MASTER_GAIN,
            },
            Err(e) => {
                eprintln!("Music warning: failed to open output stream ({e}), BGM disabled.");
                Self {
                    _stream: None,
                    handle: None,
                    sink: None,
                    root: root.join("music"),
                    current: None,
                    playing: false,
                    volume: 0.50 * BGM_MASTER_GAIN,
                }
            }
        }
    }

    pub fn update(&mut self, track: MusicTrack, enabled: bool, volume: f32) {
        let Some(ref handle) = self.handle else {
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
            return;
        }

        if self.current != Some(track) {
            if let Some(old) = self.sink.take() {
                old.stop();
            }
            self.current = Some(track);
            self.playing = false;
            let path = self.root.join(track.filename());
            let Ok(file) = File::open(&path) else {
                eprintln!("Music warning: missing {}", path.display());
                return;
            };
            let Ok(source) = Decoder::new_looped(BufReader::new(file)) else {
                eprintln!("Music warning: failed to decode {}", path.display());
                return;
            };
            if let Ok(sink) = Sink::try_new(handle) {
                sink.set_volume(self.volume);
                sink.append(source);
                self.sink = Some(sink);
                self.playing = true;
            }
        } else if let Some(ref sink) = self.sink {
            sink.set_volume(self.volume);
            if !self.playing {
                sink.play();
                self.playing = true;
            }
        }
    }
}
