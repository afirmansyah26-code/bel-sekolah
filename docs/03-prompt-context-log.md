# 03 — Prompt & Context Log / Instruksi Agen
# Aplikasi Bel Sekolah Desktop

**Versi:** v1.0 — 2026-11-28
**Tujuan file ini:** supaya agen coding apa pun (Muse, OpenCode, Claude Code, dsb.)
yang mengerjakan project ini mulai dari konteks yang sama, tidak mengulang
keputusan yang sudah dikunci, dan tidak mengubah hal yang sudah disepakati Andi.

---

## 1. Context Log — keputusan yang sudah dikunci (JANGAN diubah tanpa Andi)

| # | Keputusan | Tanggal | Sumber |
|---|---|---|---|
| 1 | Produk: aplikasi bel sekolah desktop, pengganti Free Alarm Clock | 2026-11-28 | Permintaan Andi |
| 2 | Bahasa: Rust, supaya ringan | 2026-11-28 | Permintaan Andi |
| 3 | Model UI seperti Free Alarm Clock di screenshot: tabel checkbox + jam + pola hari + nama + Next 3 Alarms | 2026-11-28 | Screenshot + konfirmasi Andi |
| 4 | Peringatan keduanya (suara + popup), tapi audio utama tetap bunyi persis sesuai jadwal | 2026-11-28 | Jawaban Andi #2 |
| 5 | Pilih stack **paling ringan** untuk PC low-end → **Rust murni egui, BUKAN Tauri** | 2026-11-28 | Jawaban Andi #3 |
| 6 | Entri nonaktif di screenshot itu **sengaja**. Jadwal harus bisa tambah / edit / hapus / aktif / nonaktif | 2026-11-28 | Jawaban Andi #1 (lanjutan) |
| 7 | File suara **Andi yang set sendiri nanti**. Seed jadwal dikirim dengan suara kosong | 2026-11-28 | Jawaban Andi #2 (lanjutan) |
| 8 | Peringatan **5 menit** sebelum bel, popup **bisa di-close** (X / Tutup) | 2026-11-28 | Jawaban Andi #3 (lanjutan) |
| 9 | Jadwal seed 17 entri dari screenshot (Dzikir Pagi 06:10 s.d. Dzikir Sore 17:00) | 2026-11-28 | Screenshot Free Alarm Clock |
| 10 | Duplikat "- Copy" di Free Alarm Clock digabung jadi 1 entri dengan pola hari yang benar | 2026-11-28 | Perbaikan yang disepakati di plan |
| 11 | File suara yang dipilih disalin ke `data/sounds/`; kalau hilang/rusak → beep bawaan, jangan diam | 2026-11-28 | PRD FR-16 / FR-19 |
| 12 | QR transfer ke HP **tidak ada** di project ini (bukan fitur bel sekolah) | — | Bukan bagian dari permintaan |
| 13 | Tauri / Electron / WebView **ditolak** — berat untuk PC low-end | 2026-11-28 | Keputusan #5 |

**Aturan untuk agen:** kalau instruksi baru bertentangan dengan tabel di atas,
tanyakan dulu ke Andi. Jangan diam-diam mengubahnya.

## 2. Prompt utama — tempel ke agen coding (OpenCode / Muse / dsb.)

> Kamu adalah coding agent untuk project **Bel Sekolah**, aplikasi bel sekolah
> desktop Windows, Rust murni.
>
> **Stack yang dikunci (jangan diganti):** Rust edition 2021, `eframe 0.31`
> (default-features=false, features `default_fonts` + `glow`), `egui 0.31`,
> `rodio 0.20`, `chrono 0.4`, `serde` + `serde_json`, `rfd 0.15`.
> Jangan tambah Tauri, Electron, WebView, Node, atau Python sidecar.
>
> **Referensi yang harus dibaca dulu sebelum coding:**
> 1. `README.md` — cara jalanin & struktur project.
> 2. `docs/01-PRD.md` — requirements & acceptance criteria.
> 3. `docs/02-desain-ui-ux.md` — layout & flow UI.
> 4. `docs/04-arsitektur-sistem-database.md` — modul & format data.
> 5. `docs/06-dokumentasi-kode-api.md` — fungsi & struktur kode yang sudah ada.
>
> **Kerjakan SATU tugas dalam SATU diff, lalu berhenti dan laporkan.**
> Jangan kerjakan 2 fase sekaligus. Jangan ubah file di luar tugas tanpa diminta.
> Setelah selesai: jalankan `cargo check` (dan `cargo test` kalau ada test),
> laporkan hasilnya, dan sebutkan file yang diubah + cara Andi mengetesnya
> di PC Windows.
>
> **Aturan keras:**
> - Bel utama bunyi persis di jamnya. Peringatan tidak pernah menggantikannya.
> - Popup peringatan bisa di-close (X / Tutup), bukan modal.
> - Kalau file suara kosong / hilang, pakai beep bawaan + log, jangan diam.
> - Entri nonaktif tetap tersimpan, jangan dihapus otomatis.
> - Jangan ubah format `data/schedule.json` tanpa migrasi (lihat Dok. 04 §5).
> - Kode harus tetap ringan: repaint tiap 500 ms, jangan polling tiap frame.

## 3. Prompt per fase (siap tempel, satu per satu)

### Fase 1 — MVP (sekarang: starter sudah ada, lanjutkan dari sini)
```
Lanjutkan starter Bel Sekolah di folder ini sampai MVP selesai (PRD §5.1–5.6, §8).
Yang belum lengkap dari starter v0.1: tray icon dasar, autostart yang teruji,
dan uji end-to-end jadwal Senin–Jumat.
Kerjakan satu per satu, mulai dari tray icon (tray-icon crate, menu: Buka,
Bunyikan Sekarang, Jeda Hari Ini, Keluar). Jangan ubah model data atau format JSON.
Setelah selesai, laporkan cara mengetesnya di Windows.
```

### Fase 2 — Jadwal & peringatan lengkap
```
Kerjakan Fase 2 Bel Sekolah (PRD §5.7, FR-29–FR-37):
template jadwal (Normal / Upacara Senin / Ramadhan / Ujian / Libur),
tanggal khusus, peringatan per alarm (3/5/10 menit),
backup/restore schedule.json, dan cek speaker saat start.
Jangan ubah format schedule.json tanpa migrasi versi (Dok. 04 §5).
```

### Fase 3 — Poles & rilis
```
Kerjakan Fase 3 Bel Sekolah (PRD §10):
installer MSI (cargo-wix atau Inno Setup), dashboard jam besar
(jam sekarang + bel berikutnya + hitung mundur), kunci PIN sederhana,
dan uji di PC low-end (RAM 4 GB, Windows 10).
Laporkan hasil uji: sleep/wake, restart, ganti speaker, hapus file suara.
```

## 4. Prompt perbaikan / bug (template)

```
Bug Bel Sekolah: [jelaskan gejala, jam, nama alarm, apa yang diharapkan,
apa yang terjadi, isi data/bel.log yang relevan].

Perbaiki dengan perubahan sekecil mungkin. Jangan refactor besar.
Jangan ubah format schedule.json. Setelah perbaikan, sebutkan:
1. Penyebab (root cause) — 1–2 kalimat.
2. File yang diubah.
3. Cara Andi mengetes perbaikannya di PC.
```

## 5. Context Log — riwayat percakapan (ringkas)

- **2026-11-28, 20:18** — Andi minta plan aplikasi bel sekolah desktop, Rust supaya ringan, bel bisa custom suara & peringatan. Muse buat plan v0.1 (Tauri sebagai rekomendasi awal).
- **2026-11-28, 20:23** — Andi kirim screenshot Free Alarm Clock + 3 jawaban: (1) model seperti gambar, (2) peringatan keduanya tapi audio tetap sesuai jadwal, (3) pilih yang paling ringan untuk PC low-end. Keputusan diubah: **bukan Tauri, tapi egui murni**. Plan v0.2 + seed JSON 17 entri dibuat.
- **2026-11-28, 20:26** — Andi konfirmasi: nonaktif itu sengaja (CRUD + aktif/nonaktif wajib), file suara dia yang set sendiri nanti, peringatan 5 menit & popup bisa di-close. Plan v0.3 final.
- **2026-11-28, 20:27** — Andi: "Ya, buatkan starter project egui". Starter dibuat: Cargo.toml, src/ (main, schedule, scheduler, audio, ui, log), data/schedule.json, README.
- **2026-11-28, 20:30** — Andi minta 6 dokumen tambahan: PRD, Desain UI/UX, Prompt & Context Log, Arsitektur & Database, README & Setup, Dokumentasi Kode & API. Dokumen ini dibuat (file ini adalah #3).

## 6. Hal yang sering salah (catatan untuk agen berikutnya)

1. **Jangan pakai Tauri** walau Andi pernah pakai Tauri di AutoClipper. Untuk project ini Andi sudah pilih egui karena paling ringan.
2. **Jangan hapus entri nonaktif.** Itu sengaja dimatikan, bukan sampah.
3. **Jangan ubah `Days` di JSON** jadi format serde bawaan (`{"Custom": [...]}`). Format yang dipakai: `"everyday"`, `"weekdays"`, atau `["Mon", "Tue"]` — lihat `schedule.rs` (custom Serialize/Deserialize).
4. **Jangan buat bel diam.** Kalau file suara tidak ada, selalu fallback beep + log.
5. **Jangan polling tiap frame.** Scheduler dicek tiap 500 ms lewat `request_repaint_after`.
6. **Jangan minta token / password Andi.** Tidak ada akun / server di project ini.
