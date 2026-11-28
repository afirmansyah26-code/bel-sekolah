# 06 — Dokumentasi Kode & API
# Aplikasi Bel Sekolah Desktop (Starter v0.1)

**Versi:** v1.0 — 2026-11-28
**Catatan:** Project ini **tidak punya API HTTP / API publik**. "API" di sini maksudnya
antarmuka internal antar-modul (fungsi & struct Rust) + format file JSON yang
dipakai aplikasi. Kalau nanti ada integrasi lain, dokumen ini yang jadi acuannya.

---

## 1. Peta modul

```
src/
  main.rs       — BelApp, loop eframe, check_due(), ring(), autostart
  schedule.rs   — Alarm, Days, Schedule, load/save JSON, next_alarms()
  scheduler.rs  — next_occurrence(), warning_time(), is_due()
  audio.rs      — AudioPlayer
  ui.rs         — impl BelApp: draw_main(), editor, popup
  log.rs        — append() ke data/bel.log
```

Dependensi antar-modul (yang boleh import yang mana):

```
main.rs     → schedule, scheduler, audio, log, ui
ui.rs       → schedule (Alarm, Days), chrono
scheduler.rs→ schedule (Alarm) saja — fungsi murni, tanpa I/O
audio.rs    → rodio saja
schedule.rs → chrono, serde, std::fs
log.rs      → chrono, std::fs
```

## 2. Struct utama

### 2.1 `Alarm` — `src/schedule.rs`

```rust
pub struct Alarm {
    pub id: u32,               // unik, auto-increment. Default 0 kalau tidak ada di JSON.
    pub time: String,          // "HH:MM", contoh "07:30"
    pub days: Days,            // Everyday | Weekdays | Custom(Vec<u8>)
    pub name: String,          // contoh "MASUK"
    pub sound: String,         // path MP3/WAV, boleh "" (Andi isi nanti)
    pub volume: f32,           // 0.0–1.0, default 1.0
    pub warning_minutes: u32,  // 0–30, default 5. 0 = peringatan mati.
    pub enabled: bool,         // aktif / nonaktif
}
```

Metode:
- `Alarm::time_parsed(&self) -> Option<NaiveTime>` — parse `"HH:MM"`, `None` kalau format salah.

### 2.2 `Days` — `src/schedule.rs`

```rust
pub enum Days {
    Everyday,
    Weekdays,
    Custom(Vec<u8>),  // 0=Senin .. 6=Minggu
}
```

Metode:
- `Days::matches(&self, weekday: Weekday) -> bool`
- `Days::label(&self) -> String` — `"Setiap hari"`, `"Weekdays"`, `"Sen, Kam, Jum"`, …
- `Days::to_bools(&self) -> [bool; 7]` — untuk 7 checkbox di editor.
- `Days::from_bools([bool; 7]) -> Days` — otomatis jadi `Everyday` / `Weekdays` kalau polanya cocok.

**Serialisasi JSON (custom, penting):**
`"everyday"`, `"weekdays"`, atau `["Mon", "Tue"]` — bukan format serde bawaan.
Implementasi ada di `Serialize` / `Deserialize` manual di `schedule.rs`
(`weekday_from_str` menerima `Mon`/`Senin`, `Tue`/`Selasa`, dst.).

### 2.3 `Schedule` — `src/schedule.rs`

```rust
pub struct Schedule {
    pub app: String,                    // "Bel Sekolah"
    pub timezone: String,               // "Asia/Jakarta"
    pub warning_default_minutes: u32,   // 5
    pub alarms: Vec<Alarm>,
}
```

Metode:
- `Schedule::data_path() -> PathBuf` — cari `data/schedule.json` di sebelah exe dulu, kalau tidak ada pakai `data/schedule.json` relatif dari folder kerja.
- `Schedule::load() -> Schedule` — kalau file tidak ada / rusak, kembalikan jadwal kosong (aplikasi tidak crash).
- `Schedule::save(&self)` — tulis pretty JSON, buat folder dulu kalau belum ada.
- `Schedule::next_id(&self) -> u32` — max id + 1.
- `Schedule::next_alarms(&self, n: usize) -> Vec<(DateTime<Local>, String, String)>` — n bel berikutnya (hanya yang aktif), terurut.

### 2.4 `BelApp` — `src/main.rs`

```rust
pub struct BelApp {
    pub schedule: Schedule,
    pub audio: AudioPlayer,
    pub log_lines: Vec<String>,       // maks 200 baris, terbaru di akhir
    pub status: String,               // pesan status terakhir di UI
    pub autostart: bool,
    triggered_bell: HashSet<String>,    // "bell|<id>|<yyyy-mm-dd HH:MM>"
    triggered_warning: HashSet<String>, // "warn|<id>|<yyyy-mm-dd HH:MM>"
    pub warning_popup: Option<String>,
    pub warning_open: bool,
    // state editor Add/Edit:
    pub editing: bool,
    pub edit_id: Option<u32>,         // None = tambah baru
    pub edit_name: String,
    pub edit_time: String,            // "HH:MM"
    pub edit_days: [bool; 7],
    pub edit_sound: String,
    pub edit_volume: f32,
    pub edit_warning: u32,
    pub edit_enabled: bool,
}
```

Metode penting (di `main.rs`, kecuali yang ditandai `ui.rs`):
- `BelApp::new(cc: &CreationContext) -> Self` — load jadwal, buat AudioPlayer, log awal.
- `BelApp::push_log(&mut self, line: &str)` — tambah ke `log_lines` + `log::append()`.
- `BelApp::check_due(&mut self)` — **inti scheduler**: cek peringatan & bel yang jatuh tempo (lihat Dok. 04 §5).
- `BelApp::ring(&mut self, alarm: &Alarm)` — `play_file()` → kalau gagal, `play_beep()` + log. Setelah bunyi, `warning_open = false`.
- `BelApp::set_autostart(&self, enabled: bool)` — Windows: `reg add/delete HKCU\…\Run\BelSekolah`. Di non-Windows: no-op.
- `BelApp::draw_main(&mut self, ctx: &egui::Context)` — di `ui.rs`. Gambar seluruh UI.
- `BelApp::start_new() / start_edit(id) / clone_alarm(id) / save_editor()` — di `ui.rs`. Lihat §3.

### 2.5 `AudioPlayer` — `src/audio.rs`

```rust
pub struct AudioPlayer { /* _stream: Option<OutputStream>, handle, current_sink */ }

impl AudioPlayer {
    pub fn new() -> Self;                                    // try_default(), gagal → has_output() == false
    pub fn has_output(&self) -> bool;
    pub fn play_file(&mut self, path: &str, volume: f32) -> Result<(), String>;
    pub fn play_beep(&mut self, volume: f32);                // SineWave 880 Hz, 2 dtk
    pub fn play_warning_beep(&mut self);                     // SineWave 660 Hz, 0,7 dtk, vol 0.6
    pub fn stop(&mut self);
}
```

Catatan: `_stream` harus disimpan — kalau `OutputStream` di-drop, suara mati.

## 3. Fungsi scheduler — `src/scheduler.rs`

```rust
pub fn next_occurrence(alarm: &Alarm, from: DateTime<Local>) -> Option<DateTime<Local>>
// Cari bel berikutnya sampai 8 hari ke depan (supaya pola "Senin saja" ketemu).

pub fn warning_time(alarm: &Alarm, bell_time: DateTime<Local>) -> Option<DateTime<Local>>
// bell_time - warning_minutes. None kalau warning_minutes == 0.

pub fn is_due(now: DateTime<Local>, target: DateTime<Local>, window_secs: i64) -> bool
// now >= target && now < target + window. window dipakai 10 detik di main.rs.
```

Ketiga fungsi ini **murni** (tidak ada I/O) — gampang di-test tanpa UI/audio.

## 4. Fungsi UI — `src/ui.rs` (`impl BelApp`)

| Fungsi | Tugas |
|---|---|
| `draw_main(ctx)` | Bar atas, bar aksi, tabel alarm, Next 3, Riwayat, popup peringatan |
| `start_new()` | Isi form editor dengan default (07:30, Weekdays, warning = default) |
| `start_edit(id)` | Isi form editor dari alarm yang ada |
| `clone_alarm(id)` | Duplikat alarm, nama + `" - Copy"`, id baru, langsung save |
| `save_editor()` | Validasi `HH:MM` → salin suara → update/tambah → sort by time → save |
| `copy_sound_to_app(path) -> String` | Salin file ke `data/sounds/` (kalau belum di sana). Gagal salin → pakai path asli. Kosong → tetap kosong. |

## 5. Format file (kontrak data — ini "API" eksternalnya)

### 5.1 `data/schedule.json`
Lihat Dok. 04 §4.3 untuk skema lengkap + contoh. Field baru **harus** punya
`#[serde(default)]` supaya file lama tetap bisa dibaca.

### 5.2 `data/bel.log`
Append-only, satu baris per kejadian: `YYYY-MM-DD HH:MM:SS <pesan>`. Lihat Dok. 04 §4.4.

### 5.3 `data/sounds/<nama-file>`
Salinan file suara. Nama file dipertahankan apa adanya. Kalau ada 2 file beda
folder dengan nama sama, yang terakhir disalin akan menimpa (Fase 2: beri prefix id).

## 6. Cara menambah fitur (panduan untuk agen berikutnya)

| Mau tambah… | Ubah file | Catatan |
|---|---|---|
| Kolom baru di tabel | `ui.rs` (Grid) + `schedule.rs` (field Alarm) | Field baru harus `#[serde(default)]` |
| Jenis peringatan baru | `scheduler.rs` + `main.rs::check_due` | Jangan ubah `is_due()` tanpa test |
| Suara bawaan baru | `assets/sounds/` + daftar di README | Jangan commit MP3 besar ke repo |
| Template jadwal | `schedule.rs` (struct Template) + `ui.rs` | Simpan template terpisah dari `schedule.json` aktif |
| Tray icon | `main.rs` + crate `tray-icon` | Butuh event loop tray — baca dulu Dok. 03 prompt Fase 1 |
| Migrasi ke SQLite | Baru: `src/db.rs` | Buat migrator JSON → SQLite, simpan JSON lama sebagai backup |

## 7. Testing (manual — belum ada test otomatis di starter)

Uji cepat (dari README):
1. `cargo run`, tambah alarm TES 1 menit dari sekarang, warning 1 menit.
2. Popup muncul 1 menit sebelum, bel bunyi di jamnya.
3. Tutup popup (X) → bel tetap bunyi.
4. Matikan checkbox → alarm tidak bunyi.
5. Hapus file suara → bel pakai beep + ada log.
6. Restart aplikasi → jadwal tetap ada.

Test otomatis yang disarankan untuk Fase 2 (di `tests/` atau `#[cfg(test)]` di `scheduler.rs`):
- `next_occurrence` untuk pola Everyday / Weekdays / Custom, termasuk Senin saja.
- `is_due` di batas jendela (tepat di target, target+9 detik, target+11 detik).
- `Days` serialize/deserialize bolak-balik (`"everyday"`, `["Mon","Tue"]`).
- `Schedule::load` dengan file rusak → jadwal kosong, tidak panic.
