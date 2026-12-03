# Bel Sekolah

Aplikasi bel sekolah desktop yang ringan untuk Windows 10/11 (cocok untuk PC low-end), ditulis dalam **Rust murni** dengan **`egui` / `eframe` (glow)**.
Hasil build rilis berupa satu executable native (~6,8 MB) tanpa WebView, tanpa Electron, dan tanpa Node.js — bel sekolah berjalan 100% offline, dilengkapi modul **Jadwal Sholat**, **Alarm Adzan (Umum & Subuh terpisah)**, dan **Dashboard Ayat Hari Ini** dengan dukungan cache offline otomatis.

## Unduh Siap Pakai (Windows 10/11 64-bit)

Untuk langsung memakai tanpa install Rust, unduh installer atau versi portable dari halaman [GitHub Releases](https://github.com/afirmansyah26-code/bel-sekolah/releases):
- **Installer Wizard (`.exe`):** jalankan `BelSekolah-Setup-0.1.3-win64.exe` (memasang per-user ke `%LOCALAPPDATA%\BelSekolah` tanpa hak Admin, otomatis mendeteksi instalasi lama baik dari installer maupun paket portable serta memelihara instalasi All-Users sebelumnya, mencegah duplikasi aplikasi saat klik ikon desktop dari tray, otomatis membuat cadangan jadwal sebelum upgrade, dan aman memperbarui instalasi lama tanpa menimpa jadwal, audio, tema, jadwal sholat, atau PIN).
- **Portable (`.zip`):** ekstrak lalu jalankan `bel-sekolah.exe` langsung (atau jalankan `Pasang-BelSekolah.bat`).

## Mulai Cepat (Mencoba & Build dari Source)

### 1. Prasyarat
- **OS:** Windows 10 / 11 (64-bit) *(fitur system tray native, Auto-start registry, popup peringatan desktop, dan renderer teks Arab RTL dirancang khusus untuk Windows)*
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
Kompilasi pertama kali akan mengunduh dependency crate dari crates.io (butuh koneksi internet sekali saja).

### 3. Cara Cepat Mencoba Fitur
- **Dashboard & Mode Fokus:** Saat pertama dibuka, aplikasi langsung menampilkan **Dashboard** berisi jam digital besar, 2 kolom **Bel Berikutnya** & **Jadwal Berikutnya**, kartu **Jadwal Sholat** hari ini, kartu **Ayat Hari Ini** (teks Arab RTL, bacaan Latin, dan terjemahan Indonesia), serta **Informasi Hari Ini**. Klik **Mode Fokus** di kanan atas untuk tampilan layar penuh bersih.
- **Suara contoh & suara sendiri:** Repositori dan paket rilis sudah menyertakan **5 contoh suara bel** di `assets/sounds/samples/` (*Bell Masuk, Bell Istirahat, Bell Pergantian Jam, Bell Pulang, Kring*). Untuk mengganti dengan suara sendiri (MP3/WAV), klik **Edit** pada baris alarm -> **Pilih...** -> **Simpan Alarm** (file otomatis disalin ke `data/sounds/`). Jika file suara kosong/hilang, aplikasi otomatis memakai **beep bawaan** agar bel tetap berbunyi.
- **Tes cepat tanpa menunggu jam bel:**
  - Klik **Tes** di baris alarm untuk menguji suara alarm tersebut.
  - Klik **Tes Peringatan** di panel kiri (*Kontrol Bel*) atau di dalam modal *Tambah / Edit Alarm* untuk melihat popup peringatan desktop (tanpa suara, agar tidak mengganggu pengeras suara sekolah).
  - Klik **+ Tambah Alarm**, ketik jam 1–2 menit dari jam sekarang (mengetik 4 angka mis. `0730` otomatis diformat menjadi `07:30`), lalu amati popup peringatan dan bunyi bel utama.
- **System Tray:** Menutup jendela lewat tombol `×` akan mengecilkan aplikasi ke system tray (scheduler bel & adzan tetap aktif tiap 500 ms). Klik kanan ikon tray untuk *Buka*, *Bunyikan sekarang*, *Jeda hari ini*, atau *Keluar*.
- **Tampilan, Tema & Resolusi Layar:** Buka menu **Pengaturan** untuk mengganti mode *Terang / Gelap*, 5 palet warna Material Design 3, 4 pilihan font (`Roboto`, `Bahnschrift`, `Lato`, `Segoe UI`), preset **Resolusi & Skala Layar** (`Otomatis`, `HD 1360×768 (88%)`, `Full HD 1080p (100%)`, `TV / Layar Besar (115%)`), ukuran jendela cepat, atau aktifkan **Kunci PIN**.

## Cara Pakai Jadwal Sholat, Alarm Adzan & Ayat Hari Ini

Modul **Jadwal Sholat** bekerja independen dari jadwal bel sekolah (disimpan terpisah dari `data/schedule.json`) dan tetap berjalan saat aplikasi berada di system tray.

1. **Melihat Jadwal Sholat & Mode Offline:**
   - Buka tab **Jadwal Sholat** di sidebar untuk melihat 8 waktu hari ini (*Imsak, Subuh, Terbit, Dhuha, Dzuhur, Ashar, Maghrib, Isya*) serta hitung mundur ke sholat berikutnya. Papan ringkas 5 waktu sholat juga tampil langsung di halaman **Dashboard**.
   - Aplikasi otomatis mengunduh jadwal sebulan penuh dari **MyQuran API v2** (dengan cadangan otomatis ke **Kemenag SIHAT** bila MyQuran gagal) dan menyimpannya ke `data/prayer_times.json`.
   - Jika komputer sedang **offline**, aplikasi otomatis memakai jadwal yang tersimpan di cache dan menampilkan status offline beserta waktu pembaruan terakhir — bel sekolah tetap berjalan normal tanpa terganggu.
   - Klik **Perbarui Jadwal** kapan saja untuk mengunduh ulang jadwal bulan berjalan.
2. **Mengganti Kota:**
   - Kota default awal adalah **KOTA JAKARTA** (ID `1301`).
   - Di tab **Jadwal Sholat** bagian **Kota Jadwal Sholat**, ketik nama kota pada kotak pencarian (misalnya `Depok`, `Bandung`, `Surabaya`, atau `Medan`) — daftar seluruh kota se-Indonesia diambil dari MyQuran `/v2/sholat/kota/semua`.
   - Klik nama kota yang diinginkan. Pilihan langsung tersimpan di `data/prayer_config.json`, cache kota lama dibersihkan, dan jadwal bulan berjalan untuk kota baru otomatis dimuat.
3. **Mengatur File Suara Adzan (Umum & Subuh Terpisah):**
   - Di bagian **Alarm Adzan Otomatis**, aktifkan/nonaktifkan toggle global atau atur masing-masing dari 5 waktu wajib (*Subuh, Dzuhur, Ashar, Maghrib, Isya*) langsung pada tabel **Jadwal Hari Ini**.
   - Tersedia dua pilihan file audio terpisah (MP3/WAV) yang disalin otomatis ke `data/sounds/`:
     - **Suara adzan umum** (untuk *Dzuhur, Ashar, Maghrib, Isya*)
     - **Suara adzan Subuh** (khusus *Fajr* dengan lafaz tatswib)
   - Jika kosong atau file tidak ditemukan, alarm adzan memakai **beep bawaan** dan mencatat peringatan di log.
   - Atur **Volume** lalu uji menggunakan tombol **Tes Adzan**, **Tes Subuh**, dan **Stop Adzan**.
   - Alarm adzan berbunyi tepat di waktunya (tanpa peringatan 5 menit) dan tidak pernah membatalkan atau dibatalkan oleh jadwal bel sekolah.
4. **Ayat Hari Ini (Dashboard):**
   - Diambil secara otomatis 1× setiap hari dari **MyQuran API v2** (`/v2/quran/ayat/acak`), lengkap dengan **teks Arab RTL berharakat**, bacaan **Latin**, dan **terjemahan Indonesia**, lalu disimpan di cache harian `data/daily_verse.json`.
   - Tersedia tombol **Acak** untuk mengganti ayat secara manual, dan fallback otomatis ke 24 ayat pilihan lokal saat komputer sedang offline.

## Menjalankan Unit Test

```powershell
cargo check --all-targets
cargo test
```

## Build Rilis & Pembuatan Installer Windows

### 1. Build executable rilis (GUI tanpa jendela konsol)
```powershell
cargo build --release
```
File hasil build berada di `target\release\bel-sekolah.exe` (~6,8 MB, `windows_subsystem = "windows"`, lengkap dengan ikon dan metadata `Bel Sekolah`).

### 2. Menyiapkan folder portable & installer
1. Salin `target\release\bel-sekolah.exe`, folder `data\` (minimal `data\schedule.json`), folder `assets\icon.ico` (+ opsional `assets\fonts\Roboto-Regular.ttf` & `Roboto-Medium.ttf`), serta skrip `installer\Pasang-BelSekolah.*` dan `installer\Lepas-BelSekolah.*` ke folder `dist\BelSekolah\`.
2. Jalankan langsung `bel-sekolah.exe` untuk mode portable, **atau** jalankan `Pasang-BelSekolah.bat` untuk memasang ke `%LOCALAPPDATA%\BelSekolah` lengkap dengan shortcut Desktop, Start Menu, dan opsi **Auto-start Windows**.
3. Untuk membuat installer tunggal `.exe` (`dist\BelSekolah-Setup-0.1.3-win64.exe`), kompilasi [installer/BelSekolah.iss](installer/BelSekolah.iss) menggunakan [Inno Setup 6/7](https://jrsoftware.org/isinfo.php):
   ```powershell
   & "C:\Program Files\Inno Setup 7\ISCC.exe" installer\BelSekolah.iss
   ```

## Fitur Utama

- **Dashboard & Mode Fokus:** jam digital besar responsif hingga layar penuh, 2 kolom *Bel Berikutnya* & *Jadwal Berikutnya*, papan *Jadwal Sholat* hari ini, *Ayat Hari Ini* (Arab RTL + Latin + terjemahan Indonesia dari MyQuran API v2, otomatis acak tiap hari + cache & fallback offline), serta *Informasi Hari Ini*.
- **Tabel Jadwal Bel:** aktif/nonaktif lewat checkbox (entri nonaktif tidak terhapus), format jam otomatis `HH:MM`, pola hari fleksibel (`Setiap hari`, `Weekdays`, atau hari tertentu), pencarian/filter, deteksi jadwal bentrok & file suara hilang, serta aksi `Edit`, `Clone`, `Tes`, dan `Hapus` (dengan konfirmasi).
- **Jadwal Sholat & Alarm Adzan:** 8 waktu sholat harian dari MyQuran API v2 (cadangan Kemenag SIHAT) dengan cache bulanan offline (`data/prayer_times.json`), pemilih kota se-Indonesia (default `KOTA JAKARTA`), toggle adzan global & per waktu sholat, suara terpisah **Adzan Umum** & **Adzan Subuh**, serta tombol *Tes Adzan*, *Tes Subuh*, dan *Stop Adzan*.
- **Scheduler Latar Belakang 500 ms:** menjalankan jadwal bel sekolah dan alarm adzan secara independen saat berada di system tray, jendela toleransi 10 detik, anti bunyi ganda.
- **Peringatan Visual Tanpa Bunyi:** popup desktop mandiri bergaya Material Design 3 yang mengikuti tema & font aktif (default 5 menit sebelum bel, bisa diatur 0–30 menit); menutup popup tidak pernah membatalkan bel utama.
- **Suara Custom & Fallback Aman:** dukungan MP3/WAV per alarm dengan volume masing-masing, otomatis fallback ke beep bawaan bila file suara kosong/hilang/rusak.
- **Template, Tanggal Khusus & Backup:** 5 preset otomatis (`Normal`, `Upacara Senin`, `Ramadhan`, `Ujian`, `Libur`), penjadwalan tanggal khusus (`DD-MM-YYYY`), serta Backup/Restore JSON.
- **Keamanan & Auto-start:** Kunci PIN untuk mencegah perubahan tak sengaja, serta Auto-start Windows dengan normalisasi direktori kerja otomatis saat PC restart.

## Struktur Proyek

```text
bel-sekolah/
  Cargo.toml              # eframe 0.31 (glow), egui, rodio, chrono, serde, rfd, tray-icon, ureq, native-tls
  build.rs                # menyematkan assets/app.rc (ikon .ico + VERSIONINFO) via rc.exe
  assets/
    app.rc                # resource ikon & metadata Windows
    icon.ico              # ikon multi-ukuran (16..128 DIB + 256 PNG)
    icon.png              # sumber ikon 512x512
    icon_32.rgba          # ikon tray 32x32
    icon_64.rgba          # ikon window & sidebar 64x64
    sounds/
      .gitkeep            # folder aset suara lokal lainnya (diabaikan git)
      samples/            # 5 file WAV contoh suara bel siap pakai
  data/
    schedule.json         # contoh jadwal bel (format JSON ramah manusia)
    prayer_config.json    # konfigurasi kota & alarm adzan (dibuat otomatis, diabaikan git)
    prayer_times.json     # cache jadwal sholat bulanan offline (dibuat otomatis, diabaikan git)
    daily_verse.json      # cache Ayat Hari Ini harian (dibuat otomatis, diabaikan git)
    sounds/.gitkeep       # salinan file audio pilihan user (diabaikan git)
  installer/
    BelSekolah.iss        # script Inno Setup 6/7 untuk installer tunggal .exe
    Pasang-BelSekolah.bat # installer 1-klik tanpa admin
    Pasang-BelSekolah.ps1
    Lepas-BelSekolah.bat  # uninstaller bersih
    Lepas-BelSekolah.ps1
  src/
    main.rs               # BelApp, scheduler background, autostart, normalisasi CWD
    prayer.rs             # fetch jadwal sholat MyQuran/SIHAT, Ayat Hari Ini, cache & evaluasi adzan
    schedule.rs           # model Alarm/Days/Schedule, Template, SpecialDates, PinConfig
    scheduler.rs          # perhitungan bel berikutnya, peringatan, jendela 10 detik
    audio.rs              # pemutar MP3/WAV + fallback beep + Bel Darurat
    theme.rs              # sistem tema Material Design 3, 5 palet, 4 font, uji WCAG AA
    ui.rs                 # antarmuka utama (Dashboard, Jadwal Bel, Jadwal Sholat, Tanggal Khusus, Pengaturan)
    tray.rs               # system tray Windows & menu cepat
    win32.rs              # hide/show tray, popup peringatan Material 3, renderer teks Arab RTL GDI
    log.rs                # pencatatan riwayat ke data/bel.log
  docs/                   # PRD, desain UI/UX, arsitektur, dokumentasi API
```

## Tips Pemakaian di PC Sekolah

| Hal | Anjuran |
|---|---|
| PC masuk mode Sleep | Atur Power Options Windows ke **Sleep: Never** agar bel & adzan tidak terlewat. |
| Akurasi jam | Aktifkan *Set time automatically* di Windows Date & Time. |
| Speaker tidak berbunyi | Pastikan output speaker Windows aktif dan cek banner peringatan di *Dashboard* / *Jadwal Bel*. |
| Lupa PIN | Hapus file `data\pin.json`, lalu buka ulang aplikasi. |

## Kredit & Ucapan Terima Kasih

- **[MyQuran API v2](https://api.myquran.com)** — Terima kasih banyak kepada tim **MyQuran** atas penyediaan API publik gratis tanpa API key untuk data **Jadwal Sholat se-Indonesia** (`/v2/sholat/kota/semua` & `/v2/sholat/jadwal/...`) dan **Ayat Al-Qur'an Harian** (`/v2/quran/ayat/acak`) yang menjadi tulang punggung fitur jadwal sholat & ayat hari ini pada aplikasi ini.
- **Direktorat Jenderal Bimas Islam Kementerian Agama RI (SIHAT)** (`bimasislam.kemenag.go.id`) — rujukan data jadwal sholat resmi Indonesia dan sumber cadangan otomatis.
- Komunitas open-source Rust (`egui`/`eframe`, `rodio`, `ureq`, `chrono`, `tray-icon`, `rfd`, `serde`) serta [Inno Setup](https://jrsoftware.org/isinfo.php) untuk pengemasan installer Windows.

## Lisensi

[MIT](Cargo.toml)
