# 02 — Dokumen Desain & UI/UX
# Aplikasi Bel Sekolah Desktop

**Versi:** v1.0 — 2026-11-28
**Referensi utama:** Screenshot Free Alarm Clock Andi (28 Nov 2026) — model tabelnya dipakai, kekurangannya diperbaiki.
**Stack UI:** `egui` / `eframe` (glow), tema terang standar egui, tanpa WebView.

---

## 1. Prinsip desain

1. **Mirip Free Alarm Clock, tapi lebih rapi.** Pengguna sudah hafal model itu — jangan ubah total. Perbaiki yang menyakitkan saja (duplikat "- Copy", path suara absolut).
2. **Satu layar, semua terlihat.** Daftar jadwal, bel berikutnya, dan riwayat ada di satu window. Tidak ada navigasi tab yang menyembunyikan jadwal.
3. **Checkbox adalah fitur, bukan hiasan.** Aktif/nonaktif harus 1 klik, langsung tersimpan.
4. **Popup tidak boleh mengunci.** Peringatan bisa di-close, dan tidak pernah membatalkan bel.
5. **Ringan di mata & di CPU.** Tidak ada animasi berat, tidak ada gambar besar. Repaint tiap 500 ms saja.

## 2. Layout utama (900 × 620, bisa di-resize)

```
┌──────────────────────────────────────────────────────────────────┐
│ 🔔 Bel Sekolah    Sekarang: Sabtu, 28 Nov 2026  20:30:11          │
│                                   [🔔 Bunyikan Sekarang] [⏹ Stop]│
├──────────────────────────────────────────────────────────────────┤
│ [➕ Add] [💾 Simpan Jadwal]  [✓] Auto-start Windows   Status: …  │
├──────────────────────────────────────────────────────────────────┤
│ ✓ │ Jam   │ Hari            │ Nama                 │ Suara        │
│ ☑ │ 06:10 │ Setiap hari     │ DZIKIR PAGI          │ (belum diisi)│
│ ☐ │ 06:50 │ Sab             │ Alarm                │ (belum diisi)│
│ ☑ │ 07:30 │ Weekdays        │ MASUK                │ bel-masuk.mp3│
│ ☑ │ 08:00 │ Sen             │ UPACARA              │ …            │
│   │       │                 │                      │  [Edit][Clone]│
│   │       │                 │                      │  [Tes][Hapus] │
│ … (scroll)                                                       │
├──────────────────────────────────────────────────────────────────┤
│ 3 Bel Berikutnya                                                 │
│ 30/11/2026 06:10 — DZIKIR PAGI                                   │
│ 30/11/2026 07:30 — MASUK                                         │
│ 30/11/2026 08:00 — UPACARA                                       │
├──────────────────────────────────────────────────────────────────┤
│ Riwayat                                                          │
│ 07:30:01 🔔 Bel bunyi: MASUK (07:30)                             │
│ 07:25:00 Peringatan: 5 menit lagi 'MASUK'.                       │
└──────────────────────────────────────────────────────────────────┘
```

### 2.1 Bar atas
- Judul + jam sekarang (hari, tanggal, jam:menit:detik, zona Asia/Jakarta).
- Kanan: **Bunyikan Sekarang** dan **Stop Bel** — selalu terlihat, untuk darurat.

### 2.2 Bar aksi
- **Add** — buka panel editor kanan dengan form kosong.
- **Simpan Jadwal** — simpan manual (aplikasi juga auto-save setiap ada perubahan).
- **Auto-start Windows** — checkbox.
- **Status** — pesan singkat terakhir ("Jadwal disimpan.", "Jam harus format HH:MM.", …).

### 2.3 Tabel alarm
- Kolom: `✓ | Jam | Hari | Nama | Suara | Peringatan | Aksi`
- Baris belang (striped) supaya mudah dibaca.
- **Checkbox aktif** di kolom pertama — 1 klik, langsung save.
- **Jam** format `HH:MM`, 24 jam.
- **Hari** label ringkas: `Setiap hari`, `Weekdays`, `Sen`, `Sel, Kam, Jum`, dst.
- **Suara**: nama file, atau `(belum diisi)` kalau kosong — warna abu-abu, bukan error.
- **Peringatan**: `5 mnt` atau `-` kalau mati.
- **Aksi per baris**: Edit, Clone, Tes, Hapus (tombol kecil, sebaris).
- Baris yang nonaktif tetap tampil, tapi teksnya lebih redup (di Fase 2: warna abu-abu).

### 2.4 Panel "3 Bel Berikutnya"
- Selalu tampil di bawah tabel, seperti "Next 3 Alarms" di Free Alarm Clock.
- Format: `30/11/2026 06:10 — DZIKIR PAGI`
- Hanya alarm yang aktif yang masuk hitungan.
- Kalau tidak ada output audio: tampilkan warning merah di bawah panel ini:
  `⚠ Tidak ada output audio terdeteksi. Cek speaker / volume Windows.`

### 2.5 Panel Riwayat
- 20 baris terakhir, terbaru di atas.
- Format: `07:30:01 🔔 Bel bunyi: MASUK (07:30)`
- Tinggi maksimal 120 px, bisa di-scroll.

## 3. Panel editor (Add / Edit) — SidePanel kanan, lebar ±280 px

```
┌──────────────────────────────┐
│ Edit Alarm                   │
├──────────────────────────────┤
│ Nama:                        │
│ [MASUK___________________]   │
│ Jam (HH:MM):                 │
│ [07:30___________________]   │
│ Hari:                        │
│ [✓] Sen [✓] Sel [✓] Rab     │
│ [✓] Kam [✓] Jum [ ] Sab     │
│ [ ] Min                      │
│ File suara (MP3/WAV):        │
│ [bel-masuk.mp3_____] [Pilih…]│
│ Kosongkan kalau belum ada    │
│ file — Andi isi sendiri      │
│ nanti. Kalau kosong, bel     │
│ pakai beep bawaan.           │
│ Volume: [━━━━━━●────] 100%   │
│ Peringatan (menit): [5 ▲▼]   │
│ [✓] Aktif                    │
├──────────────────────────────┤
│ [💾 Simpan]  [Batal]         │
│ [▶ Tes Bunyi]                │
└──────────────────────────────┘
```

**Aturan editor:**
- Jam divalidasi `HH:MM`. Kalau salah, tampilkan status merah, jangan simpan, jangan tutup editor.
- Hari dipilih lewat 7 checkbox Sen–Min. Otomatis dikenali sebagai `Setiap hari` / `Weekdays` kalau polanya cocok.
- **Pilih file…** membuka file picker native (filter MP3/WAV). File yang dipilih disalin ke `data/sounds/`.
- **Tes Bunyi** memutar file yang sedang diisi; kalau kosong, putar beep bawaan + tulis di log.
- **Simpan** menutup editor dan mengurutkan tabel berdasarkan jam.
- **Batal** menutup editor tanpa menyimpan.

## 4. Popup peringatan

```
┌──────────────────────────────────┐
│ ⏰ Peringatan                  [X]│
├──────────────────────────────────┤
│ 5 menit lagi: ISTIRAHAT — 10:00  │
│ Bel utama tetap bunyi di jamnya, │
│ walau popup ini ditutup.         │
│              [Tutup]             │
└──────────────────────────────────┘
```

- Muncul 5 menit sebelum bel (atau sesuai `warning_minutes` alarm itu).
- **Bisa di-close:** tombol X di pojok + tombol Tutup. Bukan modal — tidak mengunci window utama.
- Setelah bel utama bunyi, popup untuk bel itu otomatis hilang.
- Kalau ada 2 peringatan berdekatan, popup menampilkan yang paling dekat (Fase 2: antrian popup).

## 5. Warna, font & teks

- **Tema:** terang standar egui (tidak custom berat, supaya ringan & terbaca).
- **Font:** default egui (tanpa download font).
- **Teks:** Bahasa Indonesia untuk label UI. Nama alarm boleh huruf besar seperti di screenshot (DZIKIR PAGI, MASUK, UPACARA) — itu data, bukan label UI.
- **Warna status:**
  - Merah: tidak ada output audio, file suara hilang, jam tidak valid.
  - Abu-abu: suara belum diisi, alarm nonaktif.
  - Normal: sisanya.
- **Emoji di UI:** dipakai seperlunya saja (🔔 ⏰ ➕ 💾 ▶ ⏹) sebagai ikon cepat, bukan hiasan.

## 6. Flow pengguna (user journey)

### 6.1 Pertama kali pakai
1. Buka aplikasi → tabel seed 17 entri langsung tampil.
2. Klik Edit pada MASUK → Pilih file… → pilih MP3 bel → Tes Bunyi → Simpan.
3. Ulangi untuk alarm lain yang mau diisi suaranya.
4. Centang Auto-start Windows.

### 6.2 Ubah jadwal harian
1. Klik checkbox untuk aktif/nonaktif — langsung tersimpan, tanpa Simpan manual.
2. Atau klik Edit → ubah jam → Simpan.

### 6.3 Saat bel mau bunyi
1. 5 menit sebelum: popup + bunyi pendek muncul.
2. Pengguna boleh tutup popup (X) atau biarkan.
3. Di jam bel: bel utama bunyi dengan suara yang sudah dipilih (atau beep kalau belum diisi).
4. Riwayat mencatat keduanya.

### 6.4 Darurat
1. Klik **Bunyikan Sekarang** untuk bunyi tes / bel darurat.
2. Klik **Stop Bel** untuk menghentikan suara yang sedang bunyi.

## 7. Yang sengaja TIDAK didesain di v1

- Dashboard jam besar (Fase 3).
- Tray menu lengkap (Fase 2–3).
- Tema gelap / custom warna (tidak prioritas, tambah beban).
- Multi-window / tab terpisah — satu window saja.
