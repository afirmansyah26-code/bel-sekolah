# Bel Sekolah

Aplikasi bel sekolah desktop yang ringan untuk Windows 10/11 (cocok untuk PC low-end), ditulis dalam **Rust murni** dengan **`egui` / `eframe` (glow)**.
Hasil build rilis berupa satu executable native (~6 MB), 100% offline, tanpa WebView, tanpa Electron, dan tanpa Node.js.

## Mulai Cepat (Mencoba Proyek Ini)

### 1. Prasyarat
- **OS:** Windows 10 / 11 (64-bit) *(fitur system tray native, Auto-start registry, dan popup peringatan desktop dirancang khusus untuk Windows)*
- **Git:** [git-scm.com](https://git-scm.com/)
- **Rust toolchain (MSVC):** pasang lewat [rustup.rs](https://rustup.rs/) beserta *Visual Studio C++ Build Tools* & *Windows 10/11 SDK* (diperlukan untuk linker Windows dan `rc.exe` yang menyematkan ikon `.ico` + metadata `.exe`)

Cek instalasi di PowerShell:
```powershell
git --version
rustc --version
cargo --version
```

### 2. Clone & Jalankan
```powershell
git clone https://github.com/afirmansyah26-code/bel-sekolah.git
cd bel-sekolah
cargo run
```
Kompilasi pertama kali akan mengunduh dependency crate dari crates.io (butuh koneksi internet sekali saja). Setelah aplikasi terbuka, aplikasi berjalan 100% offline.

### 3. Cara Cepat Mencoba Fitur
- **Catatan file audio:** File audio pribadi (`.mp3` / `.wav`) sengaja tidak disertakan di repositori ini. Jika ada jadwal contoh yang menunjuk ke file lokal, aplikasi akan menampilkan banner peringatan dan **otomatis memakai beep bawaan** agar bel tetap berbunyi. Untuk memakai suara sendiri, klik **Edit** pada baris alarm -> **Pilih...** (MP3/WAV) -> **Simpan Alarm** (file otomatis disalin ke `data/sounds/`).
- **Tes bunyi & tes peringatan tanpa menunggu jam bel:**
  - Klik **Tes** di baris alarm untuk menguji suara alarm tersebut.
  - Klik **Tes Peringatan** di panel kiri (*Kontrol Bel*) atau di dalam modal *Tambah / Edit Alarm* untuk melihat popup peringatan desktop (tanpa suara, agar tidak mengganggu pengeras suara sekolah).
  - Klik **+ Tambah Alarm**, ketik jam 1–2 menit dari jam sekarang (mengetik 4 angka mis. `0730` otomatis diformat menjadi `07:30`), lalu amati popup peringatan dan bunyi bel utama.
- **System Tray:** Menutup jendela lewat tombol `×` akan mengecilkan aplikasi ke system tray (scheduler tetap aktif tiap 500 ms). Klik kanan ikon tray untuk *Buka*, *Bunyikan sekarang*, *Jeda hari ini*, atau *Keluar*.
- **Jadwal Sholat & Alarm Adzan:** Buka tab **Jadwal Sholat** di panel kiri untuk melihat 8 waktu sholat hari ini, hitung mundur, mengganti kota, dan mengatur alarm adzan (lihat panduan lengkap di bawah).
- **Tampilan & Tema:** Buka menu **Pengaturan** untuk mengganti mode *Terang / Gelap*, 5 palet warna Material Design 3, dan 4 pilihan font (`Roboto`, `Bahnschrift`, `Lato`, `Segoe UI`), atau aktifkan **Kunci PIN**.

## Cara Pakai Jadwal Sholat & Alarm Adzan

Modul **Jadwal Sholat** bekerja independen dari jadwal bel sekolah (terpisah dari `data/schedule.json`) dan tetap berjalan saat aplikasi berada di system tray.

1. **Melihat Jadwal & Mode Offline:**
   - Buka tab **Jadwal Sholat** di sidebar untuk melihat 8 waktu hari ini (*Imsak, Subuh, Terbit, Dhuha, Dzuhur, Ashar, Maghrib, Isya*) serta hitung mundur ke sholat berikutnya. Ringkasan jadwal sholat juga tampil langsung di halaman **Dashboard**.
   - Aplikasi otomatis mengunduh jadwal sebulan penuh dari **MyQuran API v2** (dengan cadangan otomatis ke **Kemenag SIHAT** bila MyQuran gagal) dan menyimpannya ke `data/prayer_times.json`.
   - Jika komputer sedang **offline**, aplikasi otomatis memakai jadwal yang tersimpan di cache dan menampilkan status offline beserta waktu pembaruan terakhir — bel sekolah tetap berjalan normal tanpa terganggu.
   - Klik **Perbarui Jadwal** kapan saja untuk mengunduh ulang jadwal bulan berjalan.
2. **Mengganti Kota:**
   - Kota default awal adalah **KOTA JAKARTA** (ID `1301`).
   - Di tab **Jadwal Sholat** bagian **Kota Jadwal Sholat**, ketik nama kota pada kotak pencarian (misalnya `Depok`, `Bandung`, `Surabaya`, atau `Medan`) — daftar seluruh kota diambil dari MyQuran `/kota/semua`.
   - Klik nama kota yang diinginkan. Pilihan langsung tersimpan di `data/prayer_config.json`, cache kota lama dibersihkan, dan jadwal bulan berjalan untuk kota baru otomatis dimuat.
3. **Mengatur File Suara Adzan & Toggle Sholat:**
   - Di bagian **Alarm Adzan Otomatis**, aktifkan/nonaktifkan toggle global atau atur masing-masing dari 5 waktu wajib (*Subuh, Dzuhur, Ashar, Maghrib, Isya*) langsung pada tabel **Jadwal Hari Ini**.
   - Tersedia dua pilihan file audio terpisah (MP3/WAV) yang disalin otomatis ke `data/sounds/`: **Suara adzan umum** (untuk *Dzuhur, Ashar, Maghrib, Isya*) dan **Suara adzan Subuh** (khusus *Fajr*). Jika kosong atau file tidak ditemukan, alarm adzan memakai **beep bawaan** dan mencatat peringatan di log.
   - Atur **Volume** lalu uji menggunakan tombol **Tes Adzan**, **Tes Subuh**, dan **Stop Adzan**.
   - Alarm adzan berbunyi tepat di waktunya (tanpa peringatan 5 menit) dan tidak pernah membatalkan atau dibatalkan oleh jadwal bel sekolah.

## Menjalankan Unit Test

```powershell
cargo check --all-targets
cargo test
```

## Build Rilis & Pemasangan di PC Windows

### Build executable rilis (GUI tanpa jendela konsol)
```powershell
cargo build --release
```
File hasil build berada di `target\release\bel-sekolah.exe` (~6 MB, `windows_subsystem = "windows"`, lengkap dengan ikon dan metadata `Bel Sekolah`).

### Menyiapkan folder portable / pasang ke Windows
1. Buat folder baru (misalnya `dist\BelSekolah\`), lalu salin:
   - `target\release\bel-sekolah.exe`
   - folder `data\` (minimal `data\schedule.json`)
   - *(opsional)* file skrip dari folder `installer\` (`Pasang-BelSekolah.bat`, `Pasang-BelSekolah.ps1`, `Lepas-BelSekolah.bat`, `Lepas-BelSekolah.ps1`)
   - *(opsional)* `Roboto-Regular.ttf` & `Roboto-Medium.ttf` ke `assets\fonts\` bila ingin font Roboto tampil identik di PC baru
2. Jalankan langsung `bel-sekolah.exe` untuk mode portable, **atau** jalankan `Pasang-BelSekolah.bat` untuk memasang ke `%LOCALAPPDATA%\BelSekolah` lengkap dengan shortcut Desktop, Start Menu, dan opsi **Auto-start Windows** (tanpa perlu hak Admin; upgrade tidak menimpa `data\schedule.json` yang sudah ada).
3. *(Opsional)* Jika [Inno Setup 6](https://jrsoftware.org/isinfo.php) terpasang, kompilasi [installer/BelSekolah.iss](installer/BelSekolah.iss) untuk membuat installer `.exe` tunggal.

## Fitur Utama

- **Tabel Jadwal Bel:** aktif/nonaktif lewat checkbox (entri nonaktif tidak terhapus), format jam otomatis `HH:MM`, pola hari fleksibel (`Setiap hari`, `Weekdays`, atau hari tertentu), pencarian/filter, deteksi jadwal bentrok & file suara hilang, serta aksi `Edit`, `Clone`, `Tes`, dan `Hapus` (dengan konfirmasi).
- **Scheduler Latar Belakang 500 ms:** tetap berjalan saat di system tray, jendela toleransi 10 detik, anti bunyi ganda.
- **Peringatan Visual Tanpa Bunyi:** popup desktop mandiri bergaya Material Design 3 yang mengikuti tema & font aktif (default 5 menit sebelum bel, bisa diatur 0–30 menit); menutup popup tidak pernah membatalkan bel utama.
- **Suara Custom & Fallback Aman:** dukungan MP3/WAV per alarm dengan volume masing-masing, otomatis fallback ke beep bawaan bila file suara kosong/hilang/rusak.
- **Template, Tanggal Khusus & Backup:** 5 preset otomatis (`Normal`, `Upacara Senin`, `Ramadhan`, `Ujian`, `Libur`), penjadwalan tanggal khusus (`DD-MM-YYYY`), serta Backup/Restore JSON.
- **Jadwal Sholat & Alarm Adzan:** 8 waktu sholat harian dari MyQuran API v2 (cadangan Kemenag SIHAT) dengan cache bulanan offline (`data/prayer_times.json`), pemilih kota se-Indonesia (default `KOTA JAKARTA`), toggle adzan global & per waktu sholat, file audio adzan custom + Tes/Stop Adzan, serta ringkasan di Jam Besar.
- **Dashboard & Mode Fokus:** jam digital besar, 2 kolom *Bel Berikutnya* & *Jadwal Berikutnya*, kartu *Jadwal Sholat* hari ini, *Ayat Hari Ini* online dari MyQuran API v2 (`/v2/quran/ayat/acak`, cache harian `data/daily_verse.json` + fallback offline otomatis), serta ringkasan *Informasi Hari Ini*.
- **Keamanan & Auto-start:** Kunci PIN untuk mencegah perubahan tak sengaja, serta Auto-start Windows dengan normalisasi direktori kerja otomatis saat PC restart.

## Struktur Proyek

```text
bel-sekolah/
  Cargo.toml              # eframe 0.31 (glow), egui, rodio, chrono, serde, rfd, tray-icon, ureq
  build.rs                # menyematkan assets/app.rc (ikon .ico + VERSIONINFO) via rc.exe
  assets/
    app.rc                # resource ikon & metadata Windows
    icon.ico              # ikon multi-ukuran (16..128 DIB + 256 PNG)
    icon.png              # sumber ikon 512x512
    icon_32.rgba          # ikon tray 32x32
    icon_64.rgba          # ikon window & sidebar 64x64
    sounds/.gitkeep       # folder opsional aset suara lokal (diabaikan git)
  data/
    schedule.json         # contoh jadwal bel (format JSON ramah manusia)
    prayer_config.json    # konfigurasi kota & alarm adzan (dibuat otomatis, diabaikan git)
    prayer_times.json     # cache jadwal sholat bulanan offline (dibuat otomatis, diabaikan git)
    sounds/.gitkeep       # salinan file audio pilihan user (diabaikan git)
  installer/
    BelSekolah.iss        # script Inno Setup 6
    Pasang-BelSekolah.bat # installer 1-klik tanpa admin
    Pasang-BelSekolah.ps1
    Lepas-BelSekolah.bat  # uninstaller bersih
    Lepas-BelSekolah.ps1
  src/
    main.rs               # BelApp, scheduler background, autostart, normalisasi CWD
    prayer.rs             # fetch jadwal sholat MyQuran/SIHAT, cache bulanan, evaluasi alarm adzan
    schedule.rs           # model Alarm/Days/Schedule, Template, SpecialDates, PinConfig
    scheduler.rs          # perhitungan bel berikutnya, peringatan, jendela 10 detik
    audio.rs              # pemutar MP3/WAV + fallback beep + Bel Darurat
    theme.rs              # sistem tema Material Design 3, 5 palet, 4 font, uji WCAG AA
    ui.rs                 # antarmuka utama (Jadwal Bel, Jam Besar, Tanggal Khusus, Pengaturan)
    tray.rs               # system tray Windows & menu cepat
    win32.rs              # hide/show tray & popup peringatan desktop mandiri Material 3
    log.rs                # pencatatan riwayat ke data/bel.log
  docs/                   # PRD, desain UI/UX, arsitektur, dokumentasi API
```

## Tips Pemakaian di PC Sekolah

| Hal | Anjuran |
|---|---|
| PC masuk mode Sleep | Atur Power Options Windows ke **Sleep: Never** agar bel tidak terlewat. |
| Akurasi jam | Aktifkan *Set time automatically* di Windows Date & Time. |
| Speaker tidak berbunyi | Pastikan output speaker Windows aktif dan cek banner peringatan di atas tabel jadwal. |
| Lupa PIN | Hapus file `data\pin.json`, lalu buka ulang aplikasi. |

## Lisensi

[MIT](Cargo.toml)
