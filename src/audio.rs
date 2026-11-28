//! Audio: putar MP3/WAV lewat rodio.
//!
//! - Kalau file suara ada: putar file itu.
//! - Kalau file kosong / tidak ketemu: bunyi beep bawaan (sine 880 Hz, 2 detik)
//!   supaya bel tidak diam saja — plus caller mencatatnya ke log.
//! - `OutputStream` harus disimpan selama aplikasi hidup, kalau tidak suara mati.

use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Handle ringan & thread-safe untuk memutar audio dari callback tray dan thread scheduler.
#[derive(Clone)]
pub struct AudioControl {
    handle: Option<OutputStreamHandle>,
    current_sink: Arc<Mutex<Option<Sink>>>,
}

impl AudioControl {
    /// Putar file suara. Return Err kalau file tidak ada / tidak bisa dibaca.
    pub fn play_file(&self, path: &str, volume: f32) -> Result<(), String> {
        let handle = self.handle.as_ref().ok_or("tidak ada output audio")?;
        if path.trim().is_empty() {
            return Err("file suara belum diisi".to_string());
        }
        if !Path::new(path).exists() {
            return Err(format!("file suara tidak ketemu: {path}"));
        }
        let file = File::open(path).map_err(|e| e.to_string())?;
        let source = Decoder::new(BufReader::new(file)).map_err(|e| e.to_string())?;
        let sink = Sink::try_new(handle).map_err(|e| e.to_string())?;
        sink.set_volume(volume.clamp(0.0, 1.0));
        sink.append(source);
        sink.play();
        if let Ok(mut cur) = self.current_sink.lock() {
            *cur = Some(sink);
        }
        Ok(())
    }

    pub fn play_beep(&self, volume: f32) {
        if let Some(handle) = self.handle.as_ref() {
            if let Ok(sink) = Sink::try_new(handle) {
                sink.set_volume(volume.clamp(0.0, 1.0));
                let beep = rodio::source::SineWave::new(880.0)
                    .take_duration(Duration::from_secs(2));
                sink.append(beep);
                sink.play();
                if let Ok(mut cur) = self.current_sink.lock() {
                    *cur = Some(sink);
                }
            }
        }
    }

    /// Bunyi peringatan: lebih pendek & nada beda dari bel utama.
    #[allow(dead_code)]
    pub fn play_warning_beep(&self) {
        if let Some(handle) = self.handle.as_ref() {
            if let Ok(sink) = Sink::try_new(handle) {
                sink.set_volume(0.6);
                let beep = rodio::source::SineWave::new(660.0)
                    .take_duration(Duration::from_millis(700));
                sink.append(beep);
                sink.play();
                if let Ok(mut cur) = self.current_sink.lock() {
                    *cur = Some(sink);
                }
            }
        }
    }

    /// Bel darurat (FR-30): dua nada tegas bergantian (1100 Hz / 800 Hz, 6 siklus, ±5,4 detik).
    /// Tetap bisa langsung dihentikan lewat tombol "Stop Bel".
    pub fn play_emergency_bell(&self) {
        if let Some(handle) = self.handle.as_ref() {
            if let Ok(sink) = Sink::try_new(handle) {
                sink.set_volume(1.0);
                for _ in 0..6 {
                    sink.append(
                        rodio::source::SineWave::new(1100.0)
                            .take_duration(Duration::from_millis(350)),
                    );
                    sink.append(
                        rodio::source::SineWave::new(1100.0)
                            .amplify(0.0)
                            .take_duration(Duration::from_millis(100)),
                    );
                    sink.append(
                        rodio::source::SineWave::new(800.0)
                            .take_duration(Duration::from_millis(350)),
                    );
                    sink.append(
                        rodio::source::SineWave::new(800.0)
                            .amplify(0.0)
                            .take_duration(Duration::from_millis(100)),
                    );
                }
                sink.play();
                if let Ok(mut cur) = self.current_sink.lock() {
                    *cur = Some(sink);
                }
            }
        }
    }
}

pub struct AudioPlayer {
    _stream: Option<OutputStream>,
    control: AudioControl,
}

impl AudioPlayer {
    pub fn new() -> Self {
        match OutputStream::try_default() {
            Ok((stream, handle)) => Self {
                _stream: Some(stream),
                control: AudioControl {
                    handle: Some(handle),
                    current_sink: Arc::new(Mutex::new(None)),
                },
            },
            Err(e) => {
                eprintln!("[audio] tidak ada output audio: {e}");
                Self {
                    _stream: None,
                    control: AudioControl {
                        handle: None,
                        current_sink: Arc::new(Mutex::new(None)),
                    },
                }
            }
        }
    }

    pub fn control(&self) -> AudioControl {
        self.control.clone()
    }

    pub fn has_output(&self) -> bool {
        self.control.handle.is_some()
    }

    /// Putar file suara. Return Err kalau file tidak ada / tidak bisa dibaca.
    pub fn play_file(&mut self, path: &str, volume: f32) -> Result<(), String> {
        self.control.play_file(path, volume)
    }

    /// Beep bawaan kalau file suara belum diisi / hilang.
    pub fn play_beep(&mut self, volume: f32) {
        self.control.play_beep(volume);
    }

    /// Bunyi peringatan: lebih pendek & nada beda dari bel utama.
    #[allow(dead_code)]
    pub fn play_warning_beep(&mut self) {
        self.control.play_warning_beep();
    }

    /// Bel darurat: nada tinggi-rendah berulang tegas, bisa dihentikan lewat `stop()`.
    pub fn play_emergency_bell(&mut self) {
        self.control.play_emergency_bell();
    }

    pub fn stop(&mut self) {
        if let Ok(mut cur) = self.control.current_sink.lock() {
            if let Some(sink) = cur.take() {
                sink.stop();
            }
        }
    }
}
