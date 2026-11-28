# 04 — Arsitektur Sistem & Database
# Aplikasi Bel Sekolah Desktop

**Versi:** v1.0 — 2026-11-28
**Stack:** Rust murni — `eframe 0.31` (glow) + `egui 0.31` + `rodio 0.20` + `chrono 0.4` + `serde_json` + `rfd 0.15`

---

## 1. Gambaran arsitektur

Aplikasi **monolitik, single-process, offline penuh**. Tidak ada server, tidak ada
database server, tidak ada jaringan. Semua state ada di 1 PC.

```
┌──────────────────────────────────────────────────────────────┐
│  Bel Sekolah (1 proses, 1 exe)                               │
│                                                              │
│  ┌─────────────┐   tiap 500 ms   ┌────────────────────────┐  │
│  │  UI (egui)  │ ◄──────────────► │  Scheduler             │  │
│  │  ui.rs      │   check_due()   │  scheduler.rs          │  │
│  │  main.rs    │                 │  next_occurrence()     │  │
│  └──────┬──────┘                 └───────────┬────────────┘  │
│         │ load/save                          │ bunyi?         │
│         ▼                                    ▼                │
│  ┌─────────────┐                  ┌────────────────────────┐  │
│  │  Schedule   │                  │  AudioPlayer (rodio)   │  │
│  │  schedule.rs│                  │  audio.rs              │  │
│  │  JSON lokal │                  │  OutputStream + Sink   │  │
│  └─────────────┘                  └───────────┬────────────┘  │
│         │                                     │                │
│         ▼                                     ▼                │
│  data/schedule.json              Speaker Windows (MP3/WAV)    │
│  data/bel.log                    Beep bawaan (fallback)       │
└──────────────────────────────────────────────────────────────┘
```

**Kenapa tidak ada backend / server?**
Bel sekolah harus bunyi walau internet mati, walau PC tidak terhubung ke apa pun.
Satu proses + file lokal adalah desain yang paling bisa diandalkan untuk kasus ini.

## 2. Modul & tanggung jawab

| Modul | File | Tanggung jawab | Tidak boleh |
|---|---|---|---|
| App / entry | `src/main.rs` | `BelApp`, loop `update()`, `check_due()`, `ring()`, autostart | Mengatur layout tabel (itu `ui.rs`) |
| Model data | `src/schedule.rs` | `Alarm`, `Days`, `Schedule`, load/save JSON, `next_alarms(3)` | Memutar suara |
| Scheduler | `src/scheduler.rs` | `next_occurrence()`, `warning_time()`, `is_due()` — fungsi murni, tanpa I/O | Menyentuh UI / audio |
| Audio | `src/audio.rs` | `AudioPlayer`, `play_file()`, `play_beep()`, `play_warning_beep()`, `stop()` | Membaca jadwal |
| UI | `src/ui.rs` | Tabel, editor Add/Edit, Next 3, popup peringatan, Riwayat | Menghitung bel berikutnya (pakai `Schedule::next_alarms`) |
| Log | `src/log.rs` | `append()` ke `data/bel.log` | Memformat tampilan log di UI |

**Aturan dependensi:** `scheduler.rs` tidak boleh import `audio` / `ui` (fungsi murni,
gampang di-test). `ui.rs` boleh memanggil `schedule` + `audio`, tapi tidak boleh
menghitung waktu bel sendiri.

## 3. Alur data (data flow)

### 3.1 Start aplikasi
```
main() → BelApp::new()
  → Schedule::load()      → baca data/schedule.json (kalau gagal → jadwal kosong)
  → AudioPlayer::new()    → OutputStream::try_default() (kalau gagal → warning merah)
  → tampilkan UI
```

### 3.2 Tiap 500 ms (di `eframe::App::update`)
```
ctx.request_repaint_after(500 ms)
  → check_due()
    → untuk tiap alarm aktif & hari ini cocok:
        bell_time = hari ini + alarm.time
        warning_time = bell_time - warning_minutes
        kalau is_due(now, warning_time, 10 detik) & belum pernah → beep peringatan + popup
        kalau is_due(now, bell_time, 10 detik) & belum pernah → ring(alarm)
    → ring(alarm):
        play_file(sound) → OK: log "Bel bunyi"
                         → Err: play_beep() + log "beep bawaan, file: <alasan>"
```

### 3.3 Edit / simpan jadwal
```
UI Edit → save_editor()
  → validasi jam HH:MM (gagal → status error, jangan simpan)
  → copy_sound_to_app() → salin MP3/WAV ke data/sounds/
  → update / tambah Alarm → sort by time → Schedule::save()
  → tulis data/schedule.json (pretty JSON)
```

## 4. Database — file JSON lokal (bukan SQLite, untuk v1)

### 4.1 Kenapa JSON dulu?
- Jadwal hanya 17–50 entri. SQLite adalah overkill di v1.
- JSON bisa dibaca / diedit manual oleh Andi kalau darurat.
- Backup = copy 1 file. Restore = timpa 1 file.
- Migrasi ke SQLite direncanakan kalau entri sudah ratusan atau butuh query riwayat —
  lihat §5.3, format JSON dibuat supaya migrasi itu mudah.

### 4.2 Lokasi file

| File | Lokasi starter | Lokasi installer (Fase 3) |
|---|---|---|
| Jadwal aktif | `data/schedule.json` (di sebelah exe / folder project saat `cargo run`) | `%APPDATA%\BelSekolah\schedule.json` |
| Salinan suara | `data/sounds/<nama-file>` | `%APPDATA%\BelSekolah\sounds\` |
| Riwayat | `data/bel.log` | `%APPDATA%\BelSekolah\bel.log` |
| Suara bawaan | `assets/sounds/` | di dalam folder install |

### 4.3 Skema `schedule.json` (v0.3)

```json
{
  "app": "Bel Sekolah",
  "timezone": "Asia/Jakarta",
  "warning_default_minutes": 5,
  "version": "seed-v0.3",
  "alarms": [
    {
      "id": 3,
      "time": "07:30",
      "days": "weekdays",
      "name": "MASUK",
      "sound": "",
      "volume": 1.0,
      "warning_minutes": 5,
      "enabled": true
    },
    {
      "id": 5,
      "time": "08:00",
      "days": ["Tue", "Thu", "Fri"],
      "name": "BEL MASUK KELAS",
      "sound": "",
      "volume": 1.0,
      "warning_minutes": 0,
      "enabled": true
    }
  ]
}
```

| Field | Tipe | Keterangan |
|---|---|---|
| `id` | u32 | Unik, auto-increment (`next_id()`). Dipakai sebagai kunci anti-bunyi-ganda. |
| `time` | string `HH:MM` | 24 jam. Divalidasi saat simpan. |
| `days` | string / array | `"everyday"`, `"weekdays"`, atau `["Mon","Tue",…]`. Custom Serialize/Deserialize di `schedule.rs` — **jangan** ubah jadi format serde bawaan. |
| `name` | string | Nama alarm, bebas. |
| `sound` | string | Path file MP3/WAV. Boleh kosong (Andi isi nanti). Setelah dipilih, disalin ke `data/sounds/`. |
| `volume` | f32 0.0–1.0 | Volume per alarm. |
| `warning_minutes` | u32 0–30 | Menit sebelum bel untuk peringatan. 0 = mati. Default 5. |
| `enabled` | bool | Aktif / nonaktif. Nonaktif tetap tersimpan. |

### 4.4 Skema `bel.log` (append-only, teks biasa)

```
2026-11-30 07:25:00 Peringatan: 5 menit lagi 'MASUK'.
2026-11-30 07:30:01 🔔 Bel bunyi: MASUK (07:30)
2026-11-30 07:30:01 🔔 Bel bunyi (beep bawaan): ISTIRAHAT (10:00). File suara: file suara belum diisi
```

Satu baris per kejadian, format `YYYY-MM-DD HH:MM:SS <pesan>`. Tidak pernah dihapus
otomatis di v1 (Fase 2: rotasi kalau > 1 MB).

## 5. Scheduler — algoritma

```
next_occurrence(alarm, from):
  t = parse(alarm.time)                 # HH:MM
  untuk offset 0..8 hari dari tanggal `from`:
    date = tanggal(from) + offset
    kalau alarm.days tidak cocok dengan weekday(date): lanjut
    candidate = date + t (zona Asia/Jakarta)
    kalau candidate > from: return candidate
  return None

is_due(now, target, window=10 detik):
  return now >= target DAN now < target + 10 detik

check_due() — tiap 500 ms, untuk tiap alarm aktif hari ini:
  bell_time    = hari ini + alarm.time
  warning_time = bell_time - warning_minutes   (kalau warning_minutes > 0)
  kalau is_due(now, warning_time) & belum di-trigger → beep + popup
  kalau is_due(now, bell_time)    & belum di-trigger → ring()
  kunci trigger: "bell|<id>|<yyyy-mm-dd HH:MM>" di HashSet (di memori, reset saat restart)
```

**Edge case yang sengaja diterima di v1:**
- Bel jam 00:02 dengan peringatan 5 menit (23:57 hari sebelumnya) tidak ditangani —
  peringatan hanya dicek di hari yang sama dengan belnya. Tidak relevan untuk jadwal
  sekolah (06:10–17:00).
- Kalau aplikasi tidak jalan di jam bel (PC mati / aplikasi ditutup), bel itu
  **tidak** dibunyikan susulan saat aplikasi dibuka lagi — supaya tidak ada bel
  pulang yang bunyi tiba-tiba jam 18:00. Yang dicatat hanya di log (Fase 2).

## 6. Audio pipeline

```
play_file(path, volume):
  handle = OutputStreamHandle (dari OutputStream::try_default, disimpan di AudioPlayer)
  file = File::open(path) → Decoder (rodio, MP3/WAV/FLAC)
  sink = Sink::try_new(handle); sink.set_volume(volume); sink.append(decoder); sink.play()

play_beep():        SineWave 880 Hz, 2 detik   (fallback bel utama)
play_warning_beep(): SineWave 660 Hz, 0,7 detik (peringatan — nada beda)
stop():             sink.stop()
```

`OutputStream` **harus** disimpan selama aplikasi hidup — kalau di-drop, suara mati.
Itu kenapa `AudioPlayer` menyimpan `_stream: Option<OutputStream>`.

## 7. Kinerja (PC low-end)

- Repaint tiap **500 ms**, bukan tiap frame — CPU idle ~0%.
- Tidak ada thread scheduler terpisah di v1 — pengecekan dilakukan di `update()`,
  cukup untuk ketepatan ±10 detik. (Fase 2: pertimbangkan thread khusus kalau
  tabel sudah besar.)
- Binary rilis: `opt-level=3, lto=true, codegen-units=1, strip=true` di `Cargo.toml`.
- Renderer: `glow` (OpenGL), bukan `wgpu` — lebih ringan di GPU lama.
- Tidak ada dependensi Node / WebView / Python.

## 8. Keamanan & privasi

- Tidak ada jaringan, tidak ada akun, tidak ada pengiriman data ke mana pun.
- Satu-satunya I/O: baca/tulis file lokal (`data/`) + registry Run untuk autostart.
- Autostart menulis `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\BelSekolah`
  (hanya user saat ini, bukan seluruh PC).
- File suara hanya dibaca dari path yang dipilih Andi lewat file picker / teks.

## 9. Migrasi yang direncanakan

| Dari | Ke | Kapan | Catatan |
|---|---|---|---|
| `data/schedule.json` di folder exe | `%APPDATA%\BelSekolah\schedule.json` | Fase 3 (installer) | `Schedule::data_path()` sudah disiapkan untuk ini |
| JSON | SQLite (`rusqlite`) | Kalau entri > 200 atau butuh query riwayat | Buat migrator: baca JSON lama → tulis SQLite, simpan JSON sebagai backup |
| Format JSON v0.3 | v0.4+ | Kalau ada field baru | Tambah field dengan `#[serde(default)]`, jangan hapus field lama; naikkan `version` |
