# 01 — Product Requirements Document (PRD)
# Aplikasi Bel Sekolah Desktop

**Produk:** Bel Sekolah
**Versi PRD:** v1.0 — 2026-11-28
**Pemilik:** Andi (Tenaga Administrasi, SLB BCD Nusantara)
**Platform:** Windows 10/11, PC low-end (target RAM 4 GB)
**Stack yang dikunci:** Rust murni, `egui` / `eframe` (glow), `rodio`, `chrono`, `serde_json`
**Status:** Semua keputusan di bawah ini sudah dikonfirmasi Andi pada 2026-11-28.

---

## 1. Latar belakang & masalah

Sekolah saat ini memakai **Free Alarm Clock** (lihat screenshot Andi, 28 Nov 2026).
Aplikasi itu bekerja, tapi punya kelemahan yang dirasakan langsung:

1. **Duplikat entri** — "PULANG SEKOLAH - Copy" dan "BEL MASUK KELAS - Copy" harus dibuat
   terpisah karena 1 entri tidak bisa punya pola hari yang fleksibel.
2. **Suara lewat path absolut** — `C:\Program Files (x86)\FreeAlarmClock\Sounds\...`
   Kalau file dipindah / dihapus, alarm diam atau error.
3. **Bukan dibuat untuk sekolah** — tidak ada konsep "bel masuk / istirahat / pulang",
   template Upacara / Ramadhan / Ujian, atau log bel yang bunyi.
4. **Tidak ada peringatan terstruktur** — tidak ada suara + popup 5 menit sebelum bel.

Bel Sekolah dibuat sebagai pengganti yang ringan, khusus sekolah, dan bisa
diatur sendiri oleh Andi tanpa bantuan developer setiap kali jadwal berubah.

## 2. Tujuan produk

1. Bel bunyi **otomatis, tepat waktu, dan tidak pernah kelewat** selama PC menyala.
2. **Ringan** — 1 file exe ~6–9 MB, RAM idle 20–40 MB, start < 1 detik, jalan di PC low-end.
3. Jadwal bisa **tambah / edit / hapus / aktif / nonaktif** sendiri, tanpa edit kode.
4. Suara **custom per alarm** (MP3/WAV), Andi yang isi sendiri nanti.
5. Ada **peringatan 5 menit sebelum bel**: suara pendek + popup yang bisa di-close.
   Peringatan tidak pernah menggantikan bel utama.

## 3. Pengguna

| Pengguna | Peran |
|---|---|
| **Andi (admin)** | Satu-satunya yang mengatur jadwal & suara. Mengatur, mengetes, dan memastikan bel bunyi. |
| **Guru / siswa** | Hanya mendengar bel & melihat popup peringatan. Tidak mengubah jadwal. |
| **PC sekolah** | 1 PC yang tersambung ke speaker / pengeras suara. Aplikasi jalan di PC ini. |

Tidak ada multi-user, tidak ada login, tidak ada sinkronisasi antar-PC di v1.
Kunci pengaturan (PIN) masuk Fase 3.

## 4. Jadwal acuan (seed — dari screenshot Free Alarm Clock)

| Jam | Hari | Nama | Aktif |
|---|---|---|---|
| 06:10 | Setiap hari | DZIKIR PAGI | ya |
| 06:50 | Sabtu | Alarm | **tidak — sengaja** |
| 07:30 | Weekdays | MASUK | ya |
| 08:00 | Senin | UPACARA | ya |
| 08:00 | Sel, Kam, Jum | BEL MASUK KELAS | ya |
| 08:00 | Rabu | UPACARA PRAMUKA | ya |
| 10:00 | Weekdays | ISTIRAHAT | **tidak — sengaja** |
| 10:25 | Weekdays | MASUK KELAS KEMBALI | **tidak — sengaja** |
| 10:45 | Jumat | PULANG SEKOLAH | ya |
| 11:15 | Sen–Kam | PULANG SEKOLAH | ya |
| 11:45 | Setiap hari | MAKAN SIANG | **tidak — sengaja** |
| 11:59 | Min–Rab... | DZUHUR | ya |
| 13:00 | Weekdays | BEL MASUK KELAS | ya |
| 13:05 | Weekdays | EKSKUL MULAI | ya |
| 14:59 | Weekdays | EKSKUL BERAKHIR | ya |
| 15:01 | Setiap hari | ASHAR | **tidak — sengaja** |
| 17:00 | Minggu | DZIKIR SORE | ya |

Entri nonaktif **sengaja dimatikan** dan harus tetap tersimpan — bukan dihapus.
Di aplikasi baru, duplikat "- Copy" digabung: 1 entri per nama dengan pola hari yang benar.

## 5. Requirements fungsional

### 5.1 Daftar alarm (inti — MVP)
- **FR-01** Tampilkan daftar alarm dalam tabel: checkbox aktif, Jam, Hari, Nama, Suara, Peringatan.
- **FR-02** Tambah alarm baru (Add).
- **FR-03** Edit alarm (Edit) — jam, hari, nama, suara, volume, peringatan, aktif.
- **FR-04** Hapus alarm (Delete) — dengan konfirmasi implisit (tombol Hapus per baris).
- **FR-05** Clone alarm (Clone) — salinan dengan nama "… - Copy" dan id baru.
- **FR-06** Aktif / nonaktif per baris lewat checkbox, tanpa menghapus entri.
- **FR-07** Pola hari: Setiap hari, Weekdays (Sen–Jum), atau hari tertentu (Sen–Min, bebas pilih).
- **FR-08** Panel **3 Bel Berikutnya**: tanggal + jam + nama, diurutkan berdasarkan waktu.
- **FR-09** Cari / filter berdasarkan nama (Fase 2, opsional di MVP).

### 5.2 Scheduler (inti — MVP)
- **FR-10** Bel bunyi otomatis di jam yang ditentukan, selama aplikasi jalan.
- **FR-11** Anti bunyi ganda: 1 alarm hanya bunyi 1x per kejadian (kunci `id + tanggal + jam`).
- **FR-12** Jendela toleransi 10 detik: kalau UI sempat lag 1–2 detik, bel tetap bunyi, tidak kelewat.
- **FR-13** Scheduler tidak bergantung pada internet atau server.

### 5.3 Suara custom (inti — MVP)
- **FR-14** Tiap alarm punya file suara sendiri (MP3/WAV).
- **FR-15** Pilih file lewat file picker native.
- **FR-16** File yang dipilih **disalin** ke `data/sounds/` di folder aplikasi.
- **FR-17** Volume per alarm (0–100%).
- **FR-18** Tombol **Tes Bunyi** per alarm dan di editor.
- **FR-19** Fallback: kalau file kosong / tidak ketemu / rusak → bunyi **beep bawaan** (sine 880 Hz, 2 detik) + catat di log + tampilkan warning. **Bel tidak boleh diam.**
- **FR-20** Suara diisi Andi sendiri nanti — seed jadwal dikirim dengan kolom suara kosong.

### 5.4 Peringatan (inti — MVP)
- **FR-21** Peringatan **5 menit sebelum bel** (default, bisa diubah per alarm 0–30 menit, 0 = mati).
- **FR-22** Peringatan suara: bunyi pendek beda nada (sine 660 Hz, 0,7 detik).
- **FR-23** Peringatan visual: popup "X menit lagi: [NAMA] — [JAM]".
- **FR-24** Popup **bisa di-close** — tombol X dan tombol Tutup, bukan modal yang mengunci layar.
- **FR-25** **Aturan keras:** menutup popup tidak membatalkan bel utama. Bel utama tetap bunyi di jamnya.
- **FR-26** Peringatan sistem: jadwal bentrok, file suara hilang, speaker tidak terdeteksi, bel gagal bunyi — tampilkan warning + simpan ke log.

### 5.5 Kontrol manual (MVP)
- **FR-27** Bunyikan Sekarang (pilih alarm / beep tes).
- **FR-28** Stop Bel (hentikan suara yang sedang bunyi).
- **FR-29** Jeda Hari Ini (matikan otomatis sementara, tanpa hapus jadwal) — Fase 2.
- **FR-30** Bel Darurat — Fase 2.

### 5.6 Tray, autostart & log (MVP sebagian, lengkap Fase 2–3)
- **FR-31** Minim ke tray, tray menampilkan bel berikutnya (Fase 2–3; starter v0.1 jalan sebagai window biasa).
- **FR-32** Auto-start saat Windows nyala (checkbox di starter, via registry Run).
- **FR-33** Log riwayat: tiap bel yang bunyi / gagal, lengkap jam + nama + file suara. Disimpan di `data/bel.log` dan ditampilkan di panel Riwayat.

### 5.7 Template & hari khusus (Fase 2)
- **FR-34** Template jadwal: Normal, Upacara Senin, Ramadhan, Ujian, Libur.
- **FR-35** Tanggal khusus: 1 tanggal bisa diganti / dimatikan jadwalnya.
- **FR-36** Backup / restore `schedule.json`, import / export.
- **FR-37** Jadwal sholat (Dzuhur/Ashar) ikut waktu sholat yang berubah — Fase 2/3, di MVP pakai jam tetap seperti di Free Alarm Clock.

## 6. Requirements non-fungsional

| ID | Requirement | Target |
|---|---|---|
| NFR-01 | Ukuran exe rilis | ~6–9 MB |
| NFR-02 | RAM idle | 20–40 MB |
| NFR-03 | Waktu start | < 1 detik |
| NFR-04 | CPU saat idle | ~0% (repaint tiap 500 ms, bukan tiap frame) |
| NFR-05 | Offline | 100% — tidak butuh internet setelah install |
| NFR-06 | OS | Windows 10 / 11 (64-bit) |
| NFR-07 | Ketepatan bel | ±10 detik dari jam yang ditentukan |
| NFR-08 | Kehilangan data | Jadwal tersimpan di JSON lokal, tidak hilang saat restart / update |
| NFR-09 | Aksesibilitas | Semua aksi bisa dilakukan dengan mouse; teks cukup besar untuk dibaca dari jarak normal |

## 7. Out of scope (jangan dibuat di v1)

- Login / multi-user / sinkronisasi antar-PC atau cloud.
- Aplikasi Android / iOS / web.
- Jadwal sholat otomatis dari internet (Fase 2/3).
- QR transfer, remote control dari HP.
- Electron / Tauri / WebView — **sengaja ditolak** karena berat untuk PC low-end.

## 8. Acceptance criteria (kriteria selesai)

**MVP (Fase 1) dinyatakan selesai kalau:**
1. Install di PC sekolah, jalan seminggu Senin–Jumat tanpa ada bel yang kelewat.
2. Semua 17 entri seed tampil dengan status aktif/nonaktif yang benar.
3. Tambah / edit / hapus / clone / aktif / nonaktif berfungsi dan tersimpan setelah restart.
4. Tes Bunyi berfungsi untuk file MP3/WAV yang dipilih Andi.
5. Peringatan 5 menit muncul (suara + popup), popup bisa di-close, bel utama tetap bunyi.
6. Kalau file suara dihapus, bel tetap bunyi pakai beep + ada warning di log.
7. Setelah restart Windows (dengan autostart aktif), aplikasi jalan lagi tanpa dibuka manual.

## 9. Risiko & mitigasi

| Risiko | Dampak | Mitigasi |
|---|---|---|
| PC sleep / hibernate | Bel kelewat | Atur power: jangan sleep; beri warning di README |
| Volume / speaker mati | Bel tidak terdengar | Cek output audio saat start, tampilkan warning merah |
| Jam Windows tidak akurat | Bel bunyi di jam yang salah | Aktifkan sinkronisasi waktu Windows |
| File suara dipindah | Bel diam / error | Salin file ke `data/sounds/`, fallback beep |
| Aplikasi tidak auto-start | Bel tidak jalan pagi hari | Cek setelah restart, bukan cuma setelah install |

## 10. Roadmap

- **Fase 0** — Bersihkan jadwal (selesai 2026-11-28, seed sudah ada).
- **Fase 1 — MVP (1–2 minggu):** tabel + CRUD + scheduler + suara custom + peringatan 5 menit + tray dasar + autostart + log.
- **Fase 2:** template jadwal, tanggal khusus, peringatan per alarm, backup/restore, cek speaker.
- **Fase 3:** installer MSI, dashboard jam besar, kunci PIN, uji di PC low-end.

---

## 11. Modul Tambahan — Jadwal Sholat & Alarm Adzan

Modul terpisah yang menumpang pada thread scheduler (500 ms) dan pemutar audio (`rodio`) yang sudah ada, **tanpa mengubah persyaratan maupun perilaku bel sekolah pada §1–§10**.

### 11.1 Tujuan & Prinsip Desain
- Menyediakan jadwal sholat harian otomatis berdasarkan kota yang dipilih sekolah, dilengkapi alarm adzan tepat waktu.
- **Independen dari bel sekolah:** data disimpan terpisah (`data/prayer_config.json` dan `data/prayer_times.json`), bukan di dalam `data/schedule.json`. Jika waktu adzan dan bel sekolah berdekatan/bertabrakan, keduanya tetap berbunyi di jadwalnya masing-masing dan tidak saling membatalkan.
- **Ringan & offline-resilient:** memakai HTTP client sinkron ringan (`ureq` + `native-tls` Windows, tanpa `tokio`/`reqwest`/WebView) di thread background sehingga tidak pernah memblokir UI maupun mematikan bel sekolah saat internet putus.

### 11.2 Sumber Data & Cache
- **Sumber utama:** MyQuran API v2 (`https://api.myquran.com/v2/sholat/kota/semua` dan `/jadwal/{id_kota}/{tahun}/{bulan}`, gratis tanpa API key).
- **Sumber cadangan:** API internal Kemenag SIHAT (`https://bimasislam.kemenag.go.id/api/sihat/provinsi` → `kabko` → `jadwal`), hanya dipanggil jika MyQuran gagal, dengan resolusi dinamis berdasarkan nama kota (tanpa hardcode token ID).
- **Kota default:** `KOTA JAKARTA` (ID `1301`) sebagai nilai awal config; pengguna dapat menggantinya kapan saja ke kota mana pun di Indonesia lewat pemilih kota.
- **Cache bulanan:** jadwal sebulan penuh disimpan di `data/prayer_times.json` beserta identitas kota, sumber data, dan waktu fetch. Fetch ulang dijalankan saat cache bulan berjalan belum ada, bulan berganti, kota diganti, atau tombol **Perbarui Jadwal** ditekan. Saat offline, aplikasi memakai cache kota aktif dan menampilkan status offline dengan waktu fetch terakhir.

### 11.3 Requirements Fungsional Modul Sholat & Adzan
- **FR-38** Tab baru **Jadwal Sholat** (`AppTab::Prayer`) menampilkan 8 waktu hari ini (Imsak, Subuh, Terbit, Dhuha, Dzuhur, Ashar, Maghrib, Isya), sholat berikutnya + hitung mundur, status sumber/offline/waktu fetch, dan tombol **Perbarui Jadwal**.
- **FR-39** Ringkasan sholat berikutnya dan 5 waktu sholat wajib hari ini ditampilkan secara ringkas di layar **Jam Besar** (Dashboard).
- **FR-40** Pemilih kota di tab **Jadwal Sholat** (dari daftar `/kota/semua`, dengan kotak pencarian nama/ID kota), tersimpan di `data/prayer_config.json`; mengganti kota langsung memperbarui jadwal dan tidak menampilkan cache kota lama.
- **FR-41** Alarm adzan pada 5 waktu wajib (Subuh, Dzuhur, Ashar, Maghrib, Isya) dengan toggle global dan toggle per waktu sholat, memakai `scheduler::is_due(..., 10)` dan kunci anti-bunyi-ganda per tanggal + nama sholat. Tidak ada peringatan 5 menit untuk adzan.
- **FR-42** Pemilihan file suara adzan terpisah antara **Adzan Umum** (Dzuhur, Ashar, Maghrib, Isya) dan **Adzan Subuh** (khusus Fajr), keduanya disalin ke `data/sounds/`, volume adzan terpisah, tombol **Tes Adzan**, **Tes Subuh**, dan **Stop Adzan**, serta fallback ke beep bawaan + catatan log bila file suara kosong/hilang.
- **FR-43** Setiap aktivitas fetch (sumber, kota, jumlah hari, fallback/gagal) dan setiap adzan yang berbunyi dicatat ke log aplikasi (`data/bel.log` dan panel Riwayat).
