#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Bel Sekolah — aplikasi bel sekolah desktop (Rust murni, egui).
//!
//! Jalankan: `cargo run`  (debug) atau `cargo build --release` (GUI tanpa konsol)
//! Jadwal awal: `data/schedule.json` — dari screenshot Free Alarm Clock Andi.
//!
//! Cara kerja scheduler (sederhana & bisa diandalkan):
//! - Thread background ringan cek jam sekarang tiap 500 ms (tetap jalan saat di tray).
//! - Kalau jam sekarang sudah sampai waktu bel (jendela 10 detik) dan bel itu
//!   belum dibunyikan hari ini, bunyikan.
//! - Peringatan dicek dengan cara yang sama, 5 menit sebelum bel.
//! - Bel utama TIDAK PERNAH dibatalkan oleh popup peringatan.

mod audio;
mod log;
mod prayer;
mod schedule;
mod scheduler;
mod theme;
mod tray;
mod ui;
#[cfg(windows)]
mod win32;

use audio::{AudioControl, AudioPlayer};
use chrono::{Datelike, Local, NaiveDate, TimeZone};
use egui::viewport::ViewportCommand;
use prayer::{
    CachedDailyVerse, FetchMonthOutcome, PrayerCache, PrayerCity, PrayerConfig, PrayerSyncStatus,
};
use raw_window_handle::HasWindowHandle;
use schedule::{Alarm, PinConfig, Schedule, SpecialDateMode, SpecialDates, Template};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use theme::ThemeConfig;
use tray::{Tray, TrayAction};

/// Halaman aktif pada shell Open Plane (`Bel Sekolah`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppTab {
    #[default]
    Dashboard,
    Schedule,
    Prayer,
    SpecialDates,
    Settings,
}

/// Konfirmasi penghapusan sebelum data benar-benar dihapus.
#[derive(Debug, Clone)]
pub enum PendingDelete {
    Alarm {
        id: u32,
        name: String,
        time: String,
    },
    SpecialDate {
        date_iso: String,
        display: String,
        summary: String,
    },
}

#[derive(Default)]
struct SharedState {
    in_tray: bool,
    paused_date: Option<NaiveDate>,
    paused_dirty: bool,
    tray_quit: bool,
    alarms: Vec<Alarm>,
    special_dates: SpecialDates,
    prayer_config: PrayerConfig,
    prayer_cache: Option<PrayerCache>,
    pending_status: Option<String>,
    pending_logs: Vec<String>,
    pending_prayer_fetch: Option<Result<FetchMonthOutcome, String>>,
    pending_prayer_cities: Option<Result<Vec<PrayerCity>, String>>,
    pending_daily_verse: Option<Result<CachedDailyVerse, String>>,
    #[cfg(not(windows))]
    pending_warning_popup: Option<String>,
    #[cfg(not(windows))]
    pending_warning_open: Option<bool>,
    #[cfg(windows)]
    saved_rect: Option<(i32, i32, i32, i32)>,
    #[cfg(not(windows))]
    pending_open: bool,
}

pub struct BelApp {
    pub schedule: Schedule,
    pub audio: AudioPlayer,
    pub log_lines: Vec<String>,
    pub status: String,
    pub autostart: bool,
    pub selected_template: usize,
    pub search_query: String,
    pub active_tab: AppTab,
    pub dashboard_focus_mode: bool,
    pub dashboard_verse_offset: isize,
    // Tema Material Design 3 & palet warna
    pub theme: ThemeConfig,
    pub app_icon_tex: Option<egui::TextureHandle>,
    // Tanggal khusus (FR-35)
    pub special_dates: SpecialDates,
    pub special_date_input: String,
    pub special_mode_input: SpecialDateMode,
    pub special_template_input: usize,
    pub special_note_input: String,
    // Peringatan sistem (FR-26: file suara hilang / jadwal bentrok)
    pub system_warnings: Vec<String>,
    pub missing_sound_ids: HashSet<u32>,
    pub conflict_alarm_ids: HashSet<u32>,
    // Kunci PIN sederhana (Fase 3)
    pub pin_config: PinConfig,
    pub pin_locked: bool,
    pub pin_dialog_open: bool,
    pub pin_dialog_setup: bool,
    pub pin_focus_requested: bool,
    pub pin_input_current: String,
    pub pin_input_new: String,
    pub pin_input_confirm: String,
    pub pin_error: String,
    // Popup peringatan dalam-window (fallback non-Windows; di Windows pakai popup desktop mandiri)
    #[cfg(not(windows))]
    pub warning_popup: Option<String>,
    #[cfg(not(windows))]
    pub warning_open: bool,
    // State editor Add/Edit
    pub editing: bool,
    pub edit_id: Option<u32>,
    pub edit_name: String,
    pub edit_time: String,
    pub edit_days: [bool; 7],
    pub edit_sound: String,
    pub edit_volume: f32,
    pub edit_warning: u32,
    pub edit_enabled: bool,
    pub edit_error: String,
    // Dialog konfirmasi hapus (alarm / tanggal khusus)
    pub pending_delete: Option<PendingDelete>,
    // Jadwal sholat & adzan (modul terpisah dari schedule.json)
    pub prayer_config: PrayerConfig,
    pub prayer_cache: Option<PrayerCache>,
    pub prayer_sync_status: PrayerSyncStatus,
    pub prayer_cities: Vec<PrayerCity>,
    pub prayer_city_search: String,
    pub prayer_cities_loading: bool,
    pub prayer_cities_error: String,
    pub daily_verse: Option<CachedDailyVerse>,
    pub daily_verse_fetching: bool,
    pub daily_verse_offline: bool,
    #[cfg(windows)]
    pub arabic_verse_tex: Option<(String, u32, i32, [u8; 3], [u8; 3], egui::TextureHandle)>,
    prayer_fetching: Arc<AtomicBool>,
    prayer_cities_fetching: Arc<AtomicBool>,
    daily_verse_fetching_flag: Arc<AtomicBool>,
    prayer_last_auto_key: Option<(String, i32, u32)>,
    daily_verse_last_auto_date: Option<NaiveDate>,
    // Tray, scheduler background & kontrol manual
    tray: Option<Tray>,
    tray_quit: bool,
    paused_date: Option<NaiveDate>,
    shared: Arc<Mutex<SharedState>>,
    scheduler_stop: Arc<AtomicBool>,
    #[cfg(windows)]
    hwnd: Option<isize>,
    #[cfg(windows)]
    single_instance: Option<Arc<win32::SingleInstanceGuard>>,
}

impl Drop for BelApp {
    fn drop(&mut self) {
        self.scheduler_stop.store(true, Ordering::Relaxed);
        #[cfg(windows)]
        {
            if let Some(guard) = &self.single_instance {
                guard.signal_wake();
            }
            win32::close_warning_popup();
        }
    }
}

impl BelApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        #[cfg(windows)] single_instance: Option<Arc<win32::SingleInstanceGuard>>,
    ) -> Self {
        #[cfg(windows)]
        let hwnd = match cc.window_handle().map(|h| h.as_raw()) {
            Ok(raw_window_handle::RawWindowHandle::Win32(h)) => Some(h.hwnd.get()),
            _ => None,
        };
        let schedule = Schedule::load();
        Template::ensure_defaults(&schedule);
        let special_dates = SpecialDates::load();
        let pin_config = PinConfig::load();
        let pin_locked = pin_config.is_set();
        let prayer_config = PrayerConfig::load();
        if !PrayerConfig::data_path().exists() {
            let _ = prayer_config.save();
        }
        let prayer_cache = PrayerCache::load().filter(|c| c.matches_city(&prayer_config.city_id));
        let today_init = Local::now().date_naive();
        let cache_current_month = prayer_cache.as_ref().is_some_and(|c| {
            c.matches_month(&prayer_config.city_id, today_init.year(), today_init.month())
        });
        let prayer_sync_status = if cache_current_month {
            PrayerSyncStatus::Online
        } else {
            PrayerSyncStatus::Idle
        };
        let prayer_fetching = Arc::new(AtomicBool::new(false));
        let prayer_cities = prayer::load_cached_cities();
        let prayer_cities_fetching = Arc::new(AtomicBool::new(false));
        let daily_verse = CachedDailyVerse::load();
        let daily_verse_fetching_flag = Arc::new(AtomicBool::new(false));
        let theme = ThemeConfig::load();
        theme::apply_fonts(&cc.egui_ctx, theme.font);
        theme.apply(&cc.egui_ctx);
        let icon_img = egui::ColorImage::from_rgba_unmultiplied(
            [64, 64],
            include_bytes!("../assets/icon_64.rgba"),
        );
        let app_icon_tex = Some(cc.egui_ctx.load_texture(
            "app_icon_64",
            icon_img,
            egui::TextureOptions::LINEAR,
        ));
        let shared = Arc::new(Mutex::new(SharedState {
            alarms: schedule.alarms.clone(),
            special_dates: special_dates.clone(),
            prayer_config: prayer_config.clone(),
            prayer_cache: prayer_cache.clone(),
            ..Default::default()
        }));
        let scheduler_stop = Arc::new(AtomicBool::new(false));
        let mut app = Self {
            schedule,
            audio: AudioPlayer::new(),
            log_lines: Vec::new(),
            status: String::new(),
            autostart: is_autostart_enabled(),
            selected_template: 0,
            search_query: String::new(),
            active_tab: AppTab::Dashboard,
            dashboard_focus_mode: false,
            dashboard_verse_offset: 0,
            theme,
            app_icon_tex,
            special_dates,
            special_date_input: Local::now().format("%d-%m-%Y").to_string(),
            special_mode_input: SpecialDateMode::Off,
            special_template_input: 3, // default "Ujian" bila memilih mode Template
            special_note_input: String::new(),
            system_warnings: Vec::new(),
            missing_sound_ids: HashSet::new(),
            conflict_alarm_ids: HashSet::new(),
            pin_config,
            pin_locked,
            pin_dialog_open: false,
            pin_dialog_setup: false,
            pin_focus_requested: false,
            pin_input_current: String::new(),
            pin_input_new: String::new(),
            pin_input_confirm: String::new(),
            pin_error: String::new(),
            #[cfg(not(windows))]
            warning_popup: None,
            #[cfg(not(windows))]
            warning_open: false,
            editing: false,
            edit_id: None,
            edit_name: String::new(),
            edit_time: "07:30".to_string(),
            edit_days: [true, true, true, true, true, false, false],
            edit_sound: String::new(),
            edit_volume: 1.0,
            edit_warning: 5,
            edit_enabled: true,
            edit_error: String::new(),
            pending_delete: None,
            prayer_config,
            prayer_cache,
            prayer_sync_status,
            prayer_cities,
            prayer_city_search: String::new(),
            prayer_cities_loading: false,
            prayer_cities_error: String::new(),
            daily_verse,
            daily_verse_fetching: false,
            daily_verse_offline: false,
            #[cfg(windows)]
            arabic_verse_tex: None,
            prayer_fetching,
            prayer_cities_fetching,
            daily_verse_fetching_flag,
            prayer_last_auto_key: None,
            daily_verse_last_auto_date: None,
            tray: None,
            tray_quit: false,
            paused_date: None,
            shared: Arc::clone(&shared),
            scheduler_stop: Arc::clone(&scheduler_stop),
            #[cfg(windows)]
            hwnd,
            #[cfg(windows)]
            single_instance: single_instance.clone(),
        };

        // Jalankan scheduler di thread background tiap 500 ms agar bel & peringatan
        // tetap bunyi tepat waktu meskipun window di-tray atau diminimize.
        spawn_scheduler_thread(
            Arc::clone(&shared),
            app.audio.control(),
            cc.egui_ctx.clone(),
            Arc::clone(&scheduler_stop),
        );

        #[cfg(windows)]
        if let Some(guard) = single_instance {
            spawn_wake_listener(
                guard,
                Arc::clone(&shared),
                hwnd,
                cc.egui_ctx.clone(),
                Arc::clone(&scheduler_stop),
            );
        }

        // Eksekusi aksi tray langsung di callback MenuEvent supaya Bunyikan, Jeda,
        // Buka, dan Keluar tetap jalan walaupun update() dijeda saat window di-tray.
        let audio_ctrl = app.audio.control();
        let state_cb = Arc::clone(&shared);
        let stop_cb = Arc::clone(&scheduler_stop);
        let ctx_cb = cc.egui_ctx.clone();
        let on_action = Box::new(move |action: TrayAction| {
            let stamp = |line: &str| {
                log::append(line);
                format!("{} {}", Local::now().format("%H:%M:%S"), line)
            };
            match action {
                TrayAction::Open => {
                    restore_window_from_tray(
                        &state_cb,
                        #[cfg(windows)]
                        hwnd,
                        &ctx_cb,
                        "Window dibuka dari tray.",
                    );
                }
                TrayAction::Ring => {
                    audio_ctrl.play_beep(1.0);
                    let line = stamp("Bunyi manual dari tray (beep tes).");
                    if let Ok(mut s) = state_cb.lock() {
                        s.pending_logs.push(line);
                    }
                }
                TrayAction::PauseToday => {
                    let today = Local::now().date_naive();
                    if let Ok(mut s) = state_cb.lock() {
                        if s.paused_date == Some(today) {
                            s.paused_date = None;
                            s.paused_dirty = true;
                            s.pending_status = Some("Jeda hari ini dihentikan.".to_string());
                            s.pending_logs.push(stamp("Jeda hari ini dihentikan."));
                        } else {
                            s.paused_date = Some(today);
                            s.paused_dirty = true;
                            s.pending_status = Some("Jeda hari ini aktif.".to_string());
                            s.pending_logs
                                .push(stamp("Jeda hari ini aktif sampai besok pagi."));
                        }
                    }
                }
                TrayAction::Quit => {
                    stop_cb.store(true, Ordering::Relaxed);
                    #[cfg(windows)]
                    win32::close_warning_popup();
                    if let Ok(mut s) = state_cb.lock() {
                        s.tray_quit = true;
                    }
                    #[cfg(windows)]
                    if let Some(hwnd) = hwnd {
                        win32::close_for_quit(hwnd);
                    }
                }
            }
        });

        match Tray::new(cc.egui_ctx.clone(), on_action) {
            Ok(tray) => app.tray = Some(tray),
            Err(e) => app.push_log(&format!("PERINGATAN: tray icon gagal dibuat: {e}")),
        }
        app.push_log("Bel Sekolah dimulai. Jadwal dimuat.");
        if !app.audio.has_output() {
            app.push_log("PERINGATAN: tidak ada output audio terdeteksi.");
        }
        app.refresh_system_warnings();

        // Muat jadwal sholat bulan berjalan di thread background bila cache belum cocok.
        if let Some(cache) = app.prayer_cache.clone() {
            if cache.matches_month(
                &app.prayer_config.city_id,
                today_init.year(),
                today_init.month(),
            ) {
                app.prayer_last_auto_key = Some((
                    app.prayer_config.city_id.clone(),
                    today_init.year(),
                    today_init.month(),
                ));
                app.push_log(&format!(
                    "Jadwal sholat dimuat dari cache ({}): {} ({}-{:02}, {} hari).",
                    cache.source,
                    cache.city_name,
                    cache.year,
                    cache.month,
                    cache.days.len()
                ));
            } else {
                app.trigger_prayer_fetch(cc.egui_ctx.clone());
            }
        } else {
            app.trigger_prayer_fetch(cc.egui_ctx.clone());
        }

        // Muat Ayat Hari Ini dari MyQuran (/v2/quran/ayat/acak) 1x per hari di thread background.
        // Bila cache lama belum memiliki teks Arab, segarkan sekali agar huruf Arab langsung tampil.
        if app
            .daily_verse
            .as_ref()
            .is_some_and(|v| v.is_for_date(today_init) && !v.arab.trim().is_empty())
        {
            app.daily_verse_last_auto_date = Some(today_init);
        } else {
            app.trigger_daily_verse_fetch(cc.egui_ctx.clone());
        }
        app
    }

    /// Ambil Ayat Hari Ini dari MyQuran API v2 di thread background (simpan ke `data/daily_verse.json`).
    pub fn trigger_daily_verse_fetch(&mut self, ctx: egui::Context) {
        if self
            .daily_verse_fetching_flag
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return;
        }
        let today = Local::now().date_naive();
        self.daily_verse_fetching = true;
        self.daily_verse_last_auto_date = Some(today);

        let shared = Arc::clone(&self.shared);
        let flag = Arc::clone(&self.daily_verse_fetching_flag);
        let spawn_res = std::thread::Builder::new()
            .name("prayer-ayat".to_string())
            .spawn(move || {
                let res = prayer::fetch_random_verse(today);
                if let Ok(ref verse) = res {
                    let _ = verse.save();
                }
                if let Ok(mut s) = shared.lock() {
                    s.pending_daily_verse = Some(res);
                }
                flag.store(false, Ordering::SeqCst);
                ctx.request_repaint();
            });
        if let Err(e) = spawn_res {
            self.daily_verse_fetching_flag.store(false, Ordering::SeqCst);
            self.daily_verse_fetching = false;
            self.daily_verse_offline = true;
            self.push_log(&format!(
                "PERINGATAN: gagal memulai thread Ayat Hari Ini: {e}"
            ));
        }
    }

    /// Jalankan fetch jadwal sholat sebulan penuh di thread background (tidak memblokir UI).
    pub fn trigger_prayer_fetch(&mut self, ctx: egui::Context) {
        if self
            .prayer_fetching
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return;
        }
        let today = Local::now().date_naive();
        let year = today.year();
        let month = today.month();
        let city_id = self.prayer_config.city_id.clone();
        let city_name = self.prayer_config.city_name.clone();
        let region_hint = self
            .prayer_cache
            .as_ref()
            .filter(|c| c.city_id == city_id && !c.region.is_empty())
            .map(|c| c.region.clone());

        self.prayer_last_auto_key = Some((city_id.clone(), year, month));
        self.prayer_sync_status = PrayerSyncStatus::Fetching;

        let shared = Arc::clone(&self.shared);
        let flag = Arc::clone(&self.prayer_fetching);
        let spawn_res = std::thread::Builder::new()
            .name("prayer-fetch".to_string())
            .spawn(move || {
                let res = prayer::fetch_month_with_fallback(
                    &city_id,
                    &city_name,
                    region_hint.as_deref(),
                    year,
                    month,
                );
                if let Ok(mut s) = shared.lock() {
                    if let Ok(ref outcome) = res {
                        if outcome.cache.city_id == s.prayer_config.city_id {
                            let _ = outcome.cache.save();
                            s.prayer_cache = Some(outcome.cache.clone());
                        }
                    }
                    s.pending_prayer_fetch = Some(res);
                }
                flag.store(false, Ordering::SeqCst);
                ctx.request_repaint();
            });
        if let Err(e) = spawn_res {
            self.prayer_fetching.store(false, Ordering::SeqCst);
            self.prayer_sync_status =
                PrayerSyncStatus::Error(format!("gagal memulai thread fetch: {e}"));
        }
    }

    pub fn is_prayer_fetching(&self) -> bool {
        self.prayer_fetching.load(Ordering::Relaxed)
    }

    /// Muat daftar seluruh kota dari MyQuran (`/kota/semua`) di thread background.
    pub fn trigger_prayer_cities_fetch(&mut self, ctx: egui::Context) {
        if self
            .prayer_cities_fetching
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return;
        }
        self.prayer_cities_loading = true;
        self.prayer_cities_error.clear();

        let shared = Arc::clone(&self.shared);
        let flag = Arc::clone(&self.prayer_cities_fetching);
        let spawn_res = std::thread::Builder::new()
            .name("prayer-cities".to_string())
            .spawn(move || {
                let res = prayer::fetch_all_cities();
                if let Ok(ref cities) = res {
                    let _ = prayer::save_cached_cities(cities);
                }
                if let Ok(mut s) = shared.lock() {
                    s.pending_prayer_cities = Some(res);
                }
                flag.store(false, Ordering::SeqCst);
                ctx.request_repaint();
            });
        if let Err(e) = spawn_res {
            self.prayer_cities_fetching.store(false, Ordering::SeqCst);
            self.prayer_cities_loading = false;
            self.prayer_cities_error = format!("gagal memuat daftar kota: {e}");
        }
    }

    /// Ganti kota jadwal sholat, simpan ke `data/prayer_config.json`, bersihkan cache kota lama,
    /// dan langsung fetch jadwal kota baru di thread background.
    pub fn select_prayer_city(&mut self, city_id: String, city_name: String, ctx: egui::Context) {
        if self.prayer_config.city_id == city_id && self.prayer_cache.is_some() {
            return;
        }
        self.prayer_config.city_id = city_id.clone();
        self.prayer_config.city_name = city_name.clone();
        let _ = self.prayer_config.save();
        self.prayer_cache = None;
        self.prayer_last_auto_key = None;
        if let Ok(mut s) = self.shared.lock() {
            s.prayer_config = self.prayer_config.clone();
            s.prayer_cache = None;
        }
        self.status = format!("Kota diubah ke {city_name}. Memuat jadwal...");
        self.push_log(&format!(
            "Kota jadwal sholat diubah ke {city_name} (ID {city_id})."
        ));
        self.trigger_prayer_fetch(ctx);
    }

    /// Putar tes suara adzan umum atau khusus Subuh (fallback beep + log jika file kosong/hilang).
    pub fn test_adzan(&mut self, is_subuh: bool) {
        let (label, sound) = if is_subuh {
            ("Tes Adzan Subuh", self.prayer_config.adzan_subuh_sound.clone())
        } else {
            ("Tes Adzan", self.prayer_config.adzan_sound.clone())
        };
        let vol = self.prayer_config.adzan_volume;
        match self.audio.play_file(&sound, vol) {
            Ok(()) => {
                self.status = format!("{label} diputar.");
                self.push_log(&format!("{label}: {sound}"));
            }
            Err(e) => {
                self.audio.play_beep(vol);
                self.status = format!("{label} memakai beep bawaan (file suara belum ada).");
                self.push_log(&format!("{label} (beep bawaan): {e}"));
            }
        }
    }

    /// Hentikan suara adzan yang sedang diputar.
    pub fn stop_adzan(&mut self) {
        self.audio.stop();
        self.status = "Adzan dihentikan.".to_string();
        self.push_log("Adzan dihentikan manual.");
    }

    /// Evaluasi ulang peringatan sistem (file suara hilang / jadwal bentrok) dan catat yang baru ke log.
    pub fn refresh_system_warnings(&mut self) {
        let (warnings, missing_ids) = self.schedule.system_warnings();
        for w in &warnings {
            if !self.system_warnings.contains(w) {
                self.push_log(&format!("PERINGATAN: {w}"));
            }
        }
        self.system_warnings = warnings;
        self.missing_sound_ids = missing_ids;
        self.conflict_alarm_ids = self.schedule.conflict_alarm_ids();
    }

    pub fn push_log(&mut self, line: &str) {
        let stamped = format!("{} {}", Local::now().format("%H:%M:%S"), line);
        log::append(line);
        self.log_lines.push(stamped);
        if self.log_lines.len() > 200 {
            self.log_lines.remove(0);
        }
    }

    pub fn is_paused_today(&self) -> bool {
        self.paused_date == Some(Local::now().date_naive())
    }

    /// Tes popup peringatan desktop mandiri tanpa suara (tidak menunggu jadwal asli).
    pub fn test_warning_popup(&mut self, name: &str, time: &str, minutes: u32) {
        let label_name = if name.trim().is_empty() {
            "Bel Sekolah"
        } else {
            name.trim()
        };
        let label_time = if time.trim().is_empty() {
            "00:00"
        } else {
            time.trim()
        };
        let popup = if minutes > 0 {
            format!("{minutes} menit lagi: {label_name} ({label_time}) [Tes]")
        } else {
            format!("{label_name} ({label_time}) [Tes]")
        };
        #[cfg(windows)]
        win32::show_warning_popup(popup.clone());
        #[cfg(not(windows))]
        {
            self.warning_popup = Some(popup.clone());
            self.warning_open = true;
        }
        self.status = "Tes peringatan ditampilkan.".to_string();
        self.push_log(&format!("Tes peringatan: {popup}"));
    }

    pub fn cancel_pause_today(&mut self) {
        self.paused_date = None;
        if let Ok(mut s) = self.shared.lock() {
            s.paused_date = None;
            s.paused_dirty = false;
        }
        self.status = "Jeda hari ini dihentikan.".to_string();
        self.push_log("Jeda hari ini dihentikan.");
    }

    /// Auto-start Windows via registry Run (HKCU). Dipanggil dari checkbox di UI.
    /// Starter: implementasi sederhana lewat perintah `reg`. Nanti di installer MSI
    /// diganti dengan entri autostart yang resmi.
    pub fn set_autostart(&self, enabled: bool) {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;

            let exe = std::env::current_exe()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            if enabled {
                let quoted = format!("\"{exe}\"");
                let _ = std::process::Command::new("reg")
                    .args([
                        "add",
                        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                        "/v",
                        "BelSekolah",
                        "/t",
                        "REG_SZ",
                        "/d",
                        &quoted,
                        "/f",
                    ])
                    .creation_flags(CREATE_NO_WINDOW)
                    .output();
            } else {
                let _ = std::process::Command::new("reg")
                    .args([
                        "delete",
                        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                        "/v",
                        "BelSekolah",
                        "/f",
                    ])
                    .creation_flags(CREATE_NO_WINDOW)
                    .output();
            }
        }
        #[cfg(not(windows))]
        {
            let _ = enabled;
        }
    }
}

/// Cek apakah entri auto-start BelSekolah sudah terdaftar di registry Run (HKCU).
fn is_autostart_enabled() -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                "/v",
                "BelSekolah",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Thread scheduler 500 ms di background: tetap mengecek & membunyikan bel serta
/// peringatan walaupun jendela diminimkan ke tray atau diminimize.
fn spawn_scheduler_thread(
    shared: Arc<Mutex<SharedState>>,
    audio: AudioControl,
    ctx: egui::Context,
    stop: Arc<AtomicBool>,
) {
    let _ = std::thread::Builder::new()
        .name("bel-scheduler".to_string())
        .spawn(move || {
            // Anti bunyi ganda: kunci "bell|id|yyyy-mm-dd HH:MM" / "warn|..." / "adzan|yyyy-mm-dd|nama"
            let mut triggered_bell: HashSet<String> = HashSet::new();
            let mut triggered_warning: HashSet<String> = HashSet::new();
            let mut triggered_adzan: HashSet<String> = HashSet::new();
            let mut last_date = Local::now().date_naive();

            while !stop.load(Ordering::Relaxed) {
                let now = Local::now();
                let today = now.date_naive();
                if today != last_date {
                    triggered_bell.clear();
                    triggered_warning.clear();
                    triggered_adzan.clear();
                    last_date = today;
                }

                let (paused_date, alarms, special_dates, prayer_config, prayer_cache) =
                    match shared.lock() {
                        Ok(s) => (
                            s.paused_date,
                            s.alarms.clone(),
                            s.special_dates.clone(),
                            s.prayer_config.clone(),
                            s.prayer_cache.clone(),
                        ),
                        Err(_) => break,
                    };

                if paused_date != Some(today) {
                    let is_special = special_dates.find_for_date(today).is_some();
                    let tag = if is_special { "sp" } else { "rt" };
                    let effective = schedule::alarms_for_date(today, &alarms, &special_dates);
                    for alarm in &effective {
                        let Some(t) = alarm.time_parsed() else {
                            continue;
                        };
                        let Some(bell_time) =
                            Local.from_local_datetime(&today.and_time(t)).single()
                        else {
                            continue;
                        };
                        let bell_key = format!(
                            "bell|{tag}|{}|{}",
                            alarm.id,
                            bell_time.format("%Y-%m-%d %H:%M")
                        );
                        let warn_key = format!(
                            "warn|{tag}|{}|{}",
                            alarm.id,
                            bell_time.format("%Y-%m-%d %H:%M")
                        );

                        // 1) Peringatan — default 5 menit sebelum bel (0 = mati). Popup visual saja (tanpa bunyi).
                        if let Some(warn_time) = scheduler::warning_time(alarm, bell_time) {
                            if scheduler::is_due(now, warn_time, 10)
                                && !triggered_warning.contains(&warn_key)
                            {
                                triggered_warning.insert(warn_key);
                                let popup = format!(
                                    "{} menit lagi: {} ({})",
                                    alarm.warning_minutes, alarm.name, alarm.time
                                );
                                let msg = format!(
                                    "Peringatan: {} menit lagi '{}'.",
                                    alarm.warning_minutes, alarm.name
                                );
                                log::append(&msg);
                                let stamped =
                                    format!("{} {}", Local::now().format("%H:%M:%S"), msg);
                                #[cfg(windows)]
                                win32::show_warning_popup(popup);
                                if let Ok(mut s) = shared.lock() {
                                    #[cfg(not(windows))]
                                    {
                                        s.pending_warning_popup = Some(popup);
                                        s.pending_warning_open = Some(true);
                                    }
                                    s.pending_logs.push(stamped);
                                }
                                ctx.request_repaint();
                            }
                        }

                        // 2) Bel utama — bunyi persis di jamnya, apapun yang terjadi dengan popup.
                        if scheduler::is_due(now, bell_time, 10)
                            && !triggered_bell.contains(&bell_key)
                        {
                            triggered_bell.insert(bell_key);
                            let msg = match audio.play_file(&alarm.sound, alarm.volume) {
                                Ok(()) => format!("🔔 Bel bunyi: {} ({})", alarm.name, alarm.time),
                                Err(e) => {
                                    // Fallback: beep bawaan, jangan diam. Catat alasannya.
                                    audio.play_beep(alarm.volume);
                                    format!(
                                        "🔔 Bel bunyi (beep bawaan): {} ({}). File suara: {e}",
                                        alarm.name, alarm.time
                                    )
                                }
                            };
                            log::append(&msg);
                            let stamped = format!("{} {}", Local::now().format("%H:%M:%S"), msg);
                            // Setelah bel bunyi, popup peringatan untuk bel itu otomatis ditutup.
                            #[cfg(windows)]
                            win32::close_warning_popup();
                            if let Ok(mut s) = shared.lock() {
                                #[cfg(not(windows))]
                                {
                                    s.pending_warning_open = Some(false);
                                }
                                s.pending_logs.push(stamped);
                            }
                            ctx.request_repaint();
                        }
                    }
                }

                // 3) Alarm adzan (independen dari bel sekolah & jeda bel sekolah, tanpa peringatan 5 menit).
                if let Some(ref cache) = prayer_cache {
                    let due_prayers = prayer::due_adzan_prayers(
                        now,
                        cache,
                        &prayer_config,
                        &triggered_adzan,
                        10,
                    );
                    for (pname, time_str, adzan_key) in due_prayers {
                        triggered_adzan.insert(adzan_key);
                        let sound_path = prayer_config.sound_for(pname);
                        let msg = match audio.play_file(sound_path, prayer_config.adzan_volume) {
                            Ok(()) => format!(
                                "Adzan {} ({}) — {}.",
                                pname.label(),
                                time_str,
                                cache.city_name
                            ),
                            Err(e) => {
                                audio.play_beep(prayer_config.adzan_volume);
                                format!(
                                    "Adzan {} ({}) (beep bawaan) — {}. File adzan: {e}",
                                    pname.label(),
                                    time_str,
                                    cache.city_name
                                )
                            }
                        };
                        log::append(&msg);
                        let stamped = format!("{} {}", Local::now().format("%H:%M:%S"), msg);
                        if let Ok(mut s) = shared.lock() {
                            s.pending_logs.push(stamped);
                        }
                        ctx.request_repaint();
                    }
                }

                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        });
}

impl eframe::App for BelApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Repaint UI tiap ~500 ms saat jendela tampil (hemat CPU di PC low-end).
        ctx.request_repaint_after(std::time::Duration::from_millis(500));

        // Sinkronkan state, popup peringatan, hasil fetch sholat & log dari thread background.
        let mut prayer_fetch_done: Option<Result<FetchMonthOutcome, String>> = None;
        let mut prayer_cities_done: Option<Result<Vec<PrayerCity>, String>> = None;
        let mut daily_verse_done: Option<Result<CachedDailyVerse, String>> = None;
        if let Ok(mut s) = self.shared.lock() {
            for line in s.pending_logs.drain(..) {
                self.log_lines.push(line);
                if self.log_lines.len() > 200 {
                    self.log_lines.remove(0);
                }
            }
            if let Some(st) = s.pending_status.take() {
                self.status = st;
            }
            prayer_fetch_done = s.pending_prayer_fetch.take();
            prayer_cities_done = s.pending_prayer_cities.take();
            daily_verse_done = s.pending_daily_verse.take();
            #[cfg(not(windows))]
            {
                if let Some(text) = s.pending_warning_popup.take() {
                    self.warning_popup = Some(text);
                }
                if let Some(open) = s.pending_warning_open.take() {
                    self.warning_open = open;
                }
            }
            if s.paused_dirty {
                self.paused_date = s.paused_date;
                s.paused_dirty = false;
            }
            if s.tray_quit {
                self.tray_quit = true;
            }
            #[cfg(not(windows))]
            if s.pending_open {
                s.pending_open = false;
                ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(ViewportCommand::Focus);
            }
        }

        if let Some(verse_res) = daily_verse_done {
            self.daily_verse_fetching = false;
            match verse_res {
                Ok(verse) => {
                    self.push_log(&format!(
                        "Ayat Hari Ini dimuat ({}): {}.",
                        verse.source, verse.reference
                    ));
                    self.daily_verse = Some(verse);
                    self.daily_verse_offline = false;
                }
                Err(err) => {
                    self.daily_verse_offline = true;
                    self.push_log(&format!(
                        "PERINGATAN: gagal memuat Ayat Hari Ini ({err}); memakai cache/offline."
                    ));
                }
            }
        }

        if let Some(cities_res) = prayer_cities_done {
            self.prayer_cities_loading = false;
            match cities_res {
                Ok(cities) => {
                    let count = cities.len();
                    self.prayer_cities = cities;
                    self.prayer_cities_error.clear();
                    self.push_log(&format!("Daftar kota sholat dimuat ({count} kota)."));
                }
                Err(err) => {
                    self.prayer_cities_error = err.clone();
                    self.push_log(&format!("PERINGATAN: gagal memuat daftar kota sholat: {err}"));
                }
            }
        }

        if let Some(result) = prayer_fetch_done {
            match result {
                Ok(outcome) => {
                    if outcome.cache.city_id == self.prayer_config.city_id {
                        if let Some(reason) = outcome.fallback_reason {
                            self.push_log(&format!(
                                "PERINGATAN: MyQuran gagal ({reason}), beralih ke cadangan {}.",
                                outcome.cache.source
                            ));
                        }
                        if let Err(e) = outcome.cache.save() {
                            self.push_log(&format!(
                                "PERINGATAN: gagal menyimpan data/prayer_times.json: {e}"
                            ));
                        }
                        if !outcome.cache.city_name.is_empty()
                            && outcome.cache.city_name != self.prayer_config.city_name
                        {
                            self.prayer_config.city_name = outcome.cache.city_name.clone();
                            let _ = self.prayer_config.save();
                        }
                        self.push_log(&format!(
                            "Jadwal sholat diperbarui ({}): {} ({}-{:02}, {} hari).",
                            outcome.cache.source,
                            outcome.cache.city_name,
                            outcome.cache.year,
                            outcome.cache.month,
                            outcome.cache.days.len()
                        ));
                        self.prayer_cache = Some(outcome.cache);
                        self.prayer_sync_status = PrayerSyncStatus::Online;
                    }
                }
                Err(err) => {
                    let city = self.prayer_config.city_name.clone();
                    self.push_log(&format!(
                        "PERINGATAN: gagal memuat jadwal sholat untuk {city}: {err}"
                    ));
                    if let Some(cache) = self
                        .prayer_cache
                        .as_ref()
                        .filter(|c| c.matches_city(&self.prayer_config.city_id))
                    {
                        let fetched_at = cache.fetched_at.clone();
                        self.prayer_sync_status = PrayerSyncStatus::OfflineCache {
                            fetched_at: fetched_at.clone(),
                            error: err,
                        };
                        self.push_log(&format!(
                            "Jadwal sholat offline — memakai jadwal tersimpan ({fetched_at})."
                        ));
                    } else {
                        self.prayer_sync_status = PrayerSyncStatus::Error(err);
                    }
                }
            }
        }

        // Otomatis fetch ulang jika tanggal berganti bulan (satu kali per kombinasi kota/bulan).
        let today_now = Local::now().date_naive();
        let target_key = (
            self.prayer_config.city_id.clone(),
            today_now.year(),
            today_now.month(),
        );
        if self.prayer_last_auto_key.as_ref() != Some(&target_key)
            && !self
                .prayer_cache
                .as_ref()
                .is_some_and(|c| c.matches_month(&target_key.0, target_key.1, target_key.2))
            && !self.prayer_fetching.load(Ordering::Relaxed)
        {
            self.trigger_prayer_fetch(ctx.clone());
        }

        // Otomatis fetch Ayat Hari Ini baru bila tanggal berganti hari (1x per hari).
        if self.daily_verse_last_auto_date != Some(today_now)
            && !self
                .daily_verse
                .as_ref()
                .is_some_and(|v| v.is_for_date(today_now))
            && !self.daily_verse_fetching_flag.load(Ordering::Relaxed)
        {
            self.trigger_daily_verse_fetch(ctx.clone());
        }

        if self.tray_quit {
            self.scheduler_stop.store(true, Ordering::Relaxed);
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }

        // Tombol X native jadi "minim ke tray", bukan keluar aplikasi.
        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            let already_in_tray = self.shared.lock().map(|s| s.in_tray).unwrap_or(false);
            if !already_in_tray {
                #[cfg(windows)]
                let rect = self.hwnd.and_then(win32::hide_to_tray);
                #[cfg(not(windows))]
                ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                if let Ok(mut s) = self.shared.lock() {
                    s.in_tray = true;
                    #[cfg(windows)]
                    if let Some(r) = rect {
                        s.saved_rect = Some(r);
                    }
                }
                self.push_log("Window diminimkan ke tray.");
            }
        }

        // Checkbox autostart: terapkan saat berubah.
        let autostart_before = self.autostart;
        self.draw_main(ctx);
        // Sinkronkan perubahan jadwal, tanggal khusus, dan konfigurasi sholat ke thread scheduler.
        if let Ok(mut s) = self.shared.lock() {
            s.alarms = self.schedule.alarms.clone();
            s.special_dates = self.special_dates.clone();
            s.prayer_config = self.prayer_config.clone();
            s.prayer_cache = self.prayer_cache.clone();
        }
        if self.autostart != autostart_before {
            self.set_autostart(self.autostart);
            self.push_log(&format!("Auto-start: {}", self.autostart));
        }

        // Tooltip tray: bel berikutnya + jamnya (memperhitungkan tanggal khusus).
        let tooltip = match self
            .schedule
            .next_alarms_with_special(1, &self.special_dates)
            .first()
        {
            Some((when, name, _)) => format!(
                "Bel berikutnya: {} {} {}",
                name,
                when.format("%H:%M"),
                when.format("%d/%m/%Y")
            ),
            None => "Bel Sekolah - tidak ada jadwal aktif".to_string(),
        };
        let paused_now = self.is_paused_today();
        if let Some(tray) = self.tray.as_mut() {
            tray.set_tooltip(&tooltip);
            tray.set_paused(paused_now);
        }
    }
}

/// Pulihkan jendela dari System Tray (atau bawa ke depan) dan catat ke log.
/// Dipakai bersama oleh menu tray "Buka" dan sinyal single-instance dari shortcut desktop.
fn restore_window_from_tray(
    state: &Arc<Mutex<SharedState>>,
    #[cfg(windows)] hwnd: Option<isize>,
    ctx: &egui::Context,
    log_msg: &str,
) {
    log::append(log_msg);
    let stamped = format!("{} {}", Local::now().format("%H:%M:%S"), log_msg);
    #[cfg(windows)]
    let rect = if let Ok(mut s) = state.lock() {
        s.in_tray = false;
        s.pending_logs.push(stamped);
        s.saved_rect
    } else {
        None
    };
    #[cfg(not(windows))]
    if let Ok(mut s) = state.lock() {
        s.in_tray = false;
        s.pending_open = true;
        s.pending_logs.push(stamped);
    }
    #[cfg(windows)]
    if let Some(hwnd) = hwnd {
        win32::show_from_tray(hwnd, rect);
    }
    ctx.request_repaint();
}

#[cfg(windows)]
fn spawn_wake_listener(
    guard: Arc<win32::SingleInstanceGuard>,
    shared: Arc<Mutex<SharedState>>,
    hwnd: Option<isize>,
    ctx: egui::Context,
    stop: Arc<AtomicBool>,
) {
    let _ = std::thread::Builder::new()
        .name("bel-wake-listener".to_string())
        .spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                if !guard.wait_for_wake() {
                    break;
                }
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                restore_window_from_tray(
                    &shared,
                    hwnd,
                    &ctx,
                    "Aplikasi sudah berjalan; jendela ditampilkan kembali.",
                );
            }
        });
}

fn app_window_icon() -> egui::IconData {
    egui::IconData {
        rgba: include_bytes!("../assets/icon_64.rgba").to_vec(),
        width: 64,
        height: 64,
    }
}

/// Tentukan folder kerja yang aman untuk aplikasi: bila folder `data/` ada di sebelah
/// binary (mode portable / hasil instalasi), gunakan folder binary tersebut agar file
/// `data/schedule.json`, `data/sounds/`, `data/bel.log`, dan `assets/fonts/` selalu
/// ditemukan meskipun aplikasi dijalankan lewat Auto-start Windows (CWD awal `System32`).
/// Pada mode pengembangan (`target/debug` atau `target/release`), `data/` tidak ada di
/// sebelah binary sehingga working directory root project tetap dipertahankan.
fn resolve_working_dir_for_exe(exe_path: &std::path::Path) -> Option<std::path::PathBuf> {
    let dir = exe_path.parent()?;
    if dir.join("data").is_dir() {
        Some(dir.to_path_buf())
    } else {
        None
    }
}

fn normalize_working_dir() {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = resolve_working_dir_for_exe(&exe) {
            let _ = std::env::set_current_dir(dir);
        }
    }
}

fn main() -> eframe::Result<()> {
    #[cfg(windows)]
    let single_instance = match win32::SingleInstanceGuard::acquire() {
        Some(g) => Some(Arc::new(g)),
        None => return Ok(()),
    };
    normalize_working_dir();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1020.0, 660.0])
            .with_min_inner_size([900.0, 580.0])
            .with_icon(app_window_icon())
            .with_title("Bel Sekolah"),
        ..Default::default()
    };
    eframe::run_native(
        "Bel Sekolah",
        options,
        Box::new(move |cc| {
            Ok(Box::new(BelApp::new(
                cc,
                #[cfg(windows)]
                single_instance,
            )))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::resolve_working_dir_for_exe;

    #[test]
    fn working_dir_switches_only_when_sibling_data_dir_exists() {
        let base = std::env::temp_dir().join(format!(
            "bel_sekolah_cwd_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        let portable_dir = base.join("portable");
        let dev_dir = base.join("target").join("debug");
        std::fs::create_dir_all(portable_dir.join("data")).unwrap();
        std::fs::create_dir_all(&dev_dir).unwrap();

        let portable_exe = portable_dir.join("bel-sekolah.exe");
        let dev_exe = dev_dir.join("bel-sekolah.exe");

        assert_eq!(
            resolve_working_dir_for_exe(&portable_exe),
            Some(portable_dir.clone())
        );
        assert_eq!(resolve_working_dir_for_exe(&dev_exe), None);

        let _ = std::fs::remove_dir_all(&base);
    }
}
