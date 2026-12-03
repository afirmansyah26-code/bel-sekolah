//! Model jadwal bel sekolah.
//!
//! Format file: `data/schedule.json` (seed-nya dari screenshot Free Alarm Clock Andi).
//! Tiap alarm punya: jam, pola hari, nama, suara (path file, boleh kosong —
//! Andi yang isi sendiri nanti), volume, peringatan (menit sebelum bel), aktif/nonaktif.

use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, NaiveTime, TimeZone, Weekday};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

/// Pola hari. Di JSON disimpan ramah-manusia:
/// `"everyday"`, `"weekdays"`, atau `["Mon", "Tue"]` / `["Sat"]`.
/// (Bukan format serde bawaan `{"Custom": [...]}` supaya Andi bisa edit JSON langsung.)
#[derive(Debug, Clone, PartialEq)]
pub enum Days {
    Everyday,
    Weekdays,
    Custom(Vec<u8>),
}

fn weekday_from_str(s: &str) -> Option<u8> {
    match s.to_ascii_lowercase().as_str() {
        "mon" | "monday" | "sen" | "senin" => Some(0),
        "tue" | "tuesday" | "sel" | "selasa" => Some(1),
        "wed" | "wednesday" | "rab" | "rabu" => Some(2),
        "thu" | "thursday" | "kam" | "kamis" => Some(3),
        "fri" | "friday" | "jum" | "jumat" => Some(4),
        "sat" | "saturday" | "sab" | "sabtu" => Some(5),
        "sun" | "sunday" | "min" | "minggu" => Some(6),
        _ => None,
    }
}

impl Serialize for Days {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Days::Everyday => s.serialize_str("everyday"),
            Days::Weekdays => s.serialize_str("weekdays"),
            Days::Custom(days) => {
                let names = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
                let v: Vec<&str> = days
                    .iter()
                    .filter_map(|d| names.get(*d as usize).copied())
                    .collect();
                v.serialize(s)
            }
        }
    }
}

struct DaysVisitor;
impl<'de> de::Visitor<'de> for DaysVisitor {
    type Value = Days;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("\"everyday\", \"weekdays\", atau array seperti [\"Mon\", \"Tue\"]")
    }
    fn visit_str<E: de::Error>(self, v: &str) -> Result<Days, E> {
        match v.to_ascii_lowercase().as_str() {
            "everyday" | "every day" => Ok(Days::Everyday),
            "weekdays" => Ok(Days::Weekdays),
            _ => Err(E::custom(format!("pola hari tidak dikenal: {v}"))),
        }
    }
    fn visit_seq<A: de::SeqAccess<'de>>(self, mut seq: A) -> Result<Days, A::Error> {
        let mut days: Vec<u8> = Vec::new();
        while let Some(item) = seq.next_element::<serde_json::Value>()? {
            match item {
                serde_json::Value::String(s) => {
                    if let Some(d) = weekday_from_str(&s) {
                        days.push(d);
                    }
                }
                serde_json::Value::Number(n) => {
                    if let Some(d) = n.as_u64() {
                        if d < 7 {
                            days.push(d as u8);
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(Days::Custom(days))
    }
}

impl<'de> Deserialize<'de> for Days {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Days, D::Error> {
        d.deserialize_any(DaysVisitor)
    }
}

impl Days {
    pub fn matches(&self, weekday: Weekday) -> bool {
        match self {
            Days::Everyday => true,
            Days::Weekdays => !matches!(weekday, Weekday::Sat | Weekday::Sun),
            Days::Custom(days) => days.contains(&(weekday.num_days_from_monday() as u8)),
        }
    }

    pub fn label(&self) -> String {
        match self {
            Days::Everyday => "Setiap hari".to_string(),
            Days::Weekdays => "Weekdays".to_string(),
            Days::Custom(days) => {
                let names = ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"];
                let mut parts: Vec<&str> = Vec::new();
                for d in days {
                    if (*d as usize) < 7 {
                        parts.push(names[*d as usize]);
                    }
                }
                if parts.is_empty() {
                    "-".to_string()
                } else {
                    parts.join(", ")
                }
            }
        }
    }

    pub fn to_bools(&self) -> [bool; 7] {
        let mut out = [false; 7];
        match self {
            Days::Everyday => out = [true; 7],
            Days::Weekdays => out = [true, true, true, true, true, false, false],
            Days::Custom(days) => {
                for d in days {
                    if (*d as usize) < 7 {
                        out[*d as usize] = true;
                    }
                }
            }
        }
        out
    }

    pub fn from_bools(days: [bool; 7]) -> Days {
        if days == [true; 7] {
            return Days::Everyday;
        }
        if days == [true, true, true, true, true, false, false] {
            return Days::Weekdays;
        }
        let mut v: Vec<u8> = Vec::new();
        for (i, on) in days.iter().enumerate() {
            if *on {
                v.push(i as u8);
            }
        }
        Days::Custom(v)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alarm {
    #[serde(default)]
    pub id: u32,
    /// "HH:MM", contoh "07:30"
    pub time: String,
    pub days: Days,
    pub name: String,
    /// Path file MP3/WAV. Boleh kosong — nanti Andi yang isi lewat file picker.
    #[serde(default)]
    pub sound: String,
    #[serde(default = "default_volume")]
    pub volume: f32,
    /// Menit sebelum bel utama untuk peringatan. 0 = peringatan mati.
    #[serde(default = "default_warning")]
    pub warning_minutes: u32,
    pub enabled: bool,
}

fn default_volume() -> f32 {
    1.0
}

fn default_warning() -> u32 {
    5
}

impl Alarm {
    pub fn time_parsed(&self) -> Option<NaiveTime> {
        NaiveTime::parse_from_str(&self.time, "%H:%M").ok()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schedule {
    pub app: String,
    pub timezone: String,
    #[serde(default = "default_warning")]
    pub warning_default_minutes: u32,
    pub alarms: Vec<Alarm>,
}

/// Baca file JSON (aman terhadap UTF-8 BOM yang kadang dibuat editor/PowerShell Windows).
pub fn read_json_file<T: de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("gagal membaca file: {e}"))?;
    let clean = raw.trim_start_matches('\u{feff}');
    serde_json::from_str::<T>(clean).map_err(|e| format!("format JSON tidak valid: {e}"))
}

impl Schedule {
    pub fn data_path() -> PathBuf {
        // Starter: pakai folder data/ di sebelah exe / di folder project saat `cargo run`.
        // Nanti di installer, pindah ke %APPDATA%\BelSekolah\schedule.json.
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()));
        if let Some(dir) = exe_dir {
            let candidate = dir.join("data").join("schedule.json");
            if candidate.exists() {
                return candidate;
            }
        }
        PathBuf::from("data/schedule.json")
    }

    pub fn load() -> Schedule {
        let path = Self::data_path();
        if let Ok(s) = read_json_file::<Schedule>(&path) {
            return s;
        }
        Schedule {
            app: "Bel Sekolah".to_string(),
            timezone: "Asia/Jakarta".to_string(),
            warning_default_minutes: 5,
            alarms: Vec::new(),
        }
    }

    pub fn save(&self) {
        let path = Self::data_path();
        let _ = self.export_to(&path);
    }

    /// Simpan jadwal ke file JSON tertentu (untuk backup / export).
    pub fn export_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| format!("gagal buat folder: {e}"))?;
            }
        }
        let text = serde_json::to_string_pretty(self)
            .map_err(|e| format!("gagal format JSON: {e}"))?;
        fs::write(path, text).map_err(|e| format!("gagal menulis file: {e}"))
    }

    /// Baca & validasi jadwal dari file JSON backup sebelum menimpa jadwal aktif.
    pub fn import_from(path: &Path) -> Result<Schedule, String> {
        let mut schedule: Schedule = read_json_file(path)?;

        for alarm in &schedule.alarms {
            if alarm.time_parsed().is_none() {
                return Err(format!(
                    "jam tidak valid '{}' pada alarm '{}'",
                    alarm.time, alarm.name
                ));
            }
        }

        // Pastikan tiap alarm punya id unik non-nol tanpa mengubah id valid yang sudah ada.
        let mut seen = std::collections::HashSet::new();
        let mut next_id = schedule.alarms.iter().map(|a| a.id).max().unwrap_or(0) + 1;
        for alarm in &mut schedule.alarms {
            if alarm.id == 0 || !seen.insert(alarm.id) {
                alarm.id = next_id;
                seen.insert(alarm.id);
                next_id += 1;
            }
        }

        Ok(schedule)
    }

    /// Path backup pengaman otomatis sebelum restore menimpa schedule.json aktif.
    pub fn pre_restore_backup_path() -> PathBuf {
        let active = Self::data_path();
        active.with_file_name("schedule.before-restore.json")
    }

    /// Path backup pengaman otomatis sebelum menerapkan template.
    pub fn pre_template_backup_path() -> PathBuf {
        let active = Self::data_path();
        active.with_file_name("schedule.before-template.json")
    }

    /// Folder penyimpanan template jadwal (terpisah dari schedule.json aktif).
    pub fn templates_dir() -> PathBuf {
        let active = Self::data_path();
        match active.parent() {
            Some(dir) if !dir.as_os_str().is_empty() => dir.join("templates"),
            _ => PathBuf::from("data/templates"),
        }
    }

    pub fn next_id(&self) -> u32 {
        self.alarms.iter().map(|a| a.id).max().unwrap_or(0) + 1
    }

    /// Deteksi peringatan sistem (FR-26): file suara hilang dan jadwal aktif yang bentrok.
    /// Mengembalikan `(daftar_pesan_peringatan, set_id_alarm_dengan_file_hilang)`.
    pub fn system_warnings(&self) -> (Vec<String>, std::collections::HashSet<u32>) {
        let mut warnings = Vec::new();
        let mut missing_ids = std::collections::HashSet::new();

        // 1) Cek file suara yang terisi tapi file-nya tidak ditemukan di disk.
        for alarm in &self.alarms {
            if !alarm.enabled {
                continue;
            }
            let path = alarm.sound.trim();
            if !path.is_empty() && !Path::new(path).exists() {
                missing_ids.insert(alarm.id);
                warnings.push(format!(
                    "File suara hilang pada '{}' ({}) — akan memakai beep bawaan.",
                    alarm.name, alarm.time
                ));
            }
        }

        // 2) Cek jadwal bentrok: dua alarm aktif dengan jam HH:MM sama dan minimal 1 hari sama.
        let day_names = ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"];
        let active: Vec<&Alarm> = self.alarms.iter().filter(|a| a.enabled).collect();
        for i in 0..active.len() {
            for j in (i + 1)..active.len() {
                let a = active[i];
                let b = active[j];
                if a.time != b.time {
                    continue;
                }
                let da = a.days.to_bools();
                let db = b.days.to_bools();
                let overlap: Vec<&str> = (0..7)
                    .filter(|&d| da[d] && db[d])
                    .map(|d| day_names[d])
                    .collect();
                if !overlap.is_empty() {
                    warnings.push(format!(
                        "Jadwal bentrok jam {} ({}): '{}' & '{}'.",
                        a.time,
                        overlap.join(", "),
                        a.name,
                        b.name
                    ));
                }
            }
        }

        (warnings, missing_ids)
    }

    /// Kumpulan ID alarm aktif yang bentrok jam & harinya dengan alarm aktif lain.
    pub fn conflict_alarm_ids(&self) -> std::collections::HashSet<u32> {
        let mut ids = std::collections::HashSet::new();
        let active: Vec<&Alarm> = self.alarms.iter().filter(|a| a.enabled).collect();
        for i in 0..active.len() {
            let a = active[i];
            let Some(ta) = a.time_parsed() else {
                continue;
            };
            let days_a = a.days.to_bools();
            for b in active.iter().skip(i + 1) {
                let Some(tb) = b.time_parsed() else {
                    continue;
                };
                if ta != tb {
                    continue;
                }
                let days_b = b.days.to_bools();
                if (0..7).any(|d| days_a[d] && days_b[d]) {
                    ids.insert(a.id);
                    ids.insert(b.id);
                }
            }
        }
        ids
    }

    /// Bel berikutnya (hari ini / besok), diurutkan berdasarkan waktu.
    #[allow(dead_code)]
    pub fn next_alarms(&self, n: usize) -> Vec<(DateTime<Local>, String, String)> {
        let now = Local::now();
        let mut out: Vec<(DateTime<Local>, String, String)> = Vec::new();
        for alarm in &self.alarms {
            if !alarm.enabled {
                continue;
            }
            if let Some(when) = crate::scheduler::next_occurrence(alarm, now) {
                out.push((when, alarm.name.clone(), alarm.time.clone()));
            }
        }
        out.sort_by_key(|(when, _, _)| *when);
        out.truncate(n);
        out
    }

    /// Bel berikutnya dengan memperhitungkan daftar Tanggal Khusus (FR-35).
    pub fn next_alarms_with_special(
        &self,
        n: usize,
        special: &SpecialDates,
    ) -> Vec<(DateTime<Local>, String, String)> {
        self.next_alarms_with_special_from(n, Local::now(), special, &Self::templates_dir())
    }

    pub fn next_alarms_with_special_from(
        &self,
        n: usize,
        from: DateTime<Local>,
        special: &SpecialDates,
        templates_dir: &Path,
    ) -> Vec<(DateTime<Local>, String, String)> {
        let today = from.date_naive();
        let mut out: Vec<(DateTime<Local>, String, String)> = Vec::new();
        for offset in 0..14 {
            let date = today + Duration::days(offset);
            let effective = alarms_for_date_in(date, &self.alarms, special, templates_dir);
            for alarm in effective {
                let Some(t) = alarm.time_parsed() else {
                    continue;
                };
                let Some(dt) = Local.from_local_datetime(&date.and_time(t)).single() else {
                    continue;
                };
                if dt > from {
                    out.push((dt, alarm.name, alarm.time));
                }
            }
            if out.len() >= n {
                // Pastikan urutan untuk tanggal yang sama lengkap, lalu berhenti.
                out.sort_by_key(|(when, _, _)| *when);
                out.truncate(n);
                return out;
            }
        }
        out.sort_by_key(|(when, _, _)| *when);
        out.truncate(n);
        out
    }
}

/// Mode override untuk satu tanggal khusus (FR-35).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SpecialDateMode {
    /// Matikan semua bel pada tanggal ini (libur).
    Off,
    /// Pakai jadwal dari template tertentu pada tanggal ini.
    Template,
}

/// Satu entri tanggal khusus. Disimpan terpisah di `data/special_dates.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpecialDate {
    /// Format `YYYY-MM-DD`, contoh `"2026-12-25"`.
    pub date: String,
    pub mode: SpecialDateMode,
    /// Slug template bila `mode == SpecialDateMode::Template` (mis. `"ujian"`).
    #[serde(default)]
    pub template: String,
    #[serde(default)]
    pub note: String,
}

impl SpecialDate {
    pub fn mode_label(&self) -> String {
        match self.mode {
            SpecialDateMode::Off => "Libur (bel mati)".to_string(),
            SpecialDateMode::Template => {
                let name = TEMPLATE_PRESETS
                    .iter()
                    .find(|&&(slug, _)| slug == self.template)
                    .map(|&(_, name)| name)
                    .unwrap_or(self.template.as_str());
                format!("Template: {name}")
            }
        }
    }

    pub fn summary(&self) -> String {
        if self.note.trim().is_empty() {
            self.mode_label()
        } else {
            format!("{} — {}", self.mode_label(), self.note.trim())
        }
    }
}

/// Koleksi tanggal khusus (FR-35). File terpisah agar `schedule.json` tetap utuh.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SpecialDates {
    pub entries: Vec<SpecialDate>,
}

impl SpecialDates {
    pub fn data_path() -> PathBuf {
        Schedule::data_path().with_file_name("special_dates.json")
    }

    pub fn load() -> SpecialDates {
        Self::load_from(&Self::data_path())
    }

    pub fn load_from(path: &Path) -> SpecialDates {
        if let Ok(mut s) = read_json_file::<SpecialDates>(path) {
            s.entries.sort_by(|a, b| a.date.cmp(&b.date));
            return s;
        }
        SpecialDates::default()
    }

    pub fn save(&self) {
        let _ = self.save_to(&Self::data_path());
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| format!("gagal buat folder: {e}"))?;
            }
        }
        let text = serde_json::to_string_pretty(self)
            .map_err(|e| format!("gagal format JSON tanggal khusus: {e}"))?;
        fs::write(path, text).map_err(|e| format!("gagal menulis tanggal khusus: {e}"))
    }

    pub fn find_for_date(&self, date: NaiveDate) -> Option<&SpecialDate> {
        let key = date.format("%Y-%m-%d").to_string();
        self.entries.iter().find(|e| e.date == key)
    }

    pub fn upsert(&mut self, entry: SpecialDate) {
        if let Some(existing) = self.entries.iter_mut().find(|e| e.date == entry.date) {
            *existing = entry;
        } else {
            self.entries.push(entry);
        }
        self.entries.sort_by(|a, b| a.date.cmp(&b.date));
    }

    pub fn remove_date(&mut self, date: &str) {
        self.entries.retain(|e| e.date != date);
    }
}

/// Kembalikan daftar alarm aktif yang berlaku untuk satu tanggal `date`,
/// dengan memperhitungkan override Tanggal Khusus (FR-35).
pub fn alarms_for_date(date: NaiveDate, base: &[Alarm], special: &SpecialDates) -> Vec<Alarm> {
    alarms_for_date_in(date, base, special, &Schedule::templates_dir())
}

pub fn alarms_for_date_in(
    date: NaiveDate,
    base: &[Alarm],
    special: &SpecialDates,
    templates_dir: &Path,
) -> Vec<Alarm> {
    let weekday = date.weekday();
    if let Some(override_entry) = special.find_for_date(date) {
        match override_entry.mode {
            SpecialDateMode::Off => return Vec::new(),
            SpecialDateMode::Template => {
                let path = Template::preset_path(templates_dir, &override_entry.template);
                if let Ok(tpl) = Template::load_from(&path) {
                    let matched: Vec<Alarm> = tpl
                        .schedule
                        .alarms
                        .iter()
                        .filter(|a| a.enabled && a.days.matches(weekday))
                        .cloned()
                        .collect();
                    if !matched.is_empty() {
                        return matched;
                    }
                    // Jika template (mis. Ujian/Ramadhan berpola Weekdays) diterapkan khusus
                    // pada Sabtu/Minggu, jalankan semua alarm aktif dalam template tersebut.
                    return tpl
                        .schedule
                        .alarms
                        .into_iter()
                        .filter(|a| a.enabled)
                        .collect();
                }
            }
        }
    }

    base.iter()
        .filter(|a| a.enabled && a.days.matches(weekday))
        .cloned()
        .collect()
}

/// Kunci PIN lokal sederhana (Fase 3). Disimpan terpisah di `data/pin.json`
/// agar `data/schedule.json` tidak berubah. Hapus `data/pin.json` untuk reset bila lupa PIN.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PinConfig {
    #[serde(default)]
    pub pin_hash: String,
}

impl PinConfig {
    pub fn data_path() -> PathBuf {
        Schedule::data_path().with_file_name("pin.json")
    }

    pub fn load() -> PinConfig {
        Self::load_from(&Self::data_path())
    }

    pub fn load_from(path: &Path) -> PinConfig {
        read_json_file::<PinConfig>(path).unwrap_or_default()
    }

    pub fn is_set(&self) -> bool {
        !self.pin_hash.is_empty()
    }

    pub fn verify(&self, pin: &str) -> bool {
        self.is_set() && self.pin_hash == hash_pin(pin)
    }

    pub fn set_pin(&mut self, pin: &str) -> Result<(), String> {
        let trimmed = pin.trim();
        if trimmed.len() < 4 {
            return Err("PIN minimal 4 karakter.".to_string());
        }
        self.pin_hash = hash_pin(trimmed);
        Ok(())
    }

    pub fn clear(&mut self) {
        self.pin_hash.clear();
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to(&Self::data_path())
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if !self.is_set() {
            if path.exists() {
                fs::remove_file(path).map_err(|e| format!("gagal menghapus pin.json: {e}"))?;
            }
            return Ok(());
        }
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| format!("gagal buat folder: {e}"))?;
            }
        }
        let text = serde_json::to_string_pretty(self)
            .map_err(|e| format!("gagal format JSON PIN: {e}"))?;
        fs::write(path, text).map_err(|e| format!("gagal menyimpan PIN: {e}"))
    }
}

/// Hash deterministik ringan (FNV-1a 64-bit ganda + salt) tanpa dependency tambahan.
fn hash_pin(pin: &str) -> String {
    fn fnv1a(seed: u64, bytes: &[u8]) -> u64 {
        let mut h = seed;
        for &b in bytes {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }
    let salted1 = format!("bel-sekolah-pin-v1:{pin}");
    let salted2 = format!("{pin}:slb-bcd-nusantara-v1");
    let h1 = fnv1a(0xcbf2_9ce4_8422_2325, salted1.as_bytes());
    let h2 = fnv1a(0x8422_2325_cbf2_9ce4, salted2.as_bytes());
    format!("{h1:016x}{h2:016x}")
}

/// Daftar preset template bawaan (FR-34): `(slug_file, nama_tampilan)`.
pub const TEMPLATE_PRESETS: &[(&str, &str)] = &[
    ("normal", "Normal"),
    ("upacara-senin", "Upacara Senin"),
    ("ramadhan", "Ramadhan"),
    ("ujian", "Ujian"),
    ("libur", "Libur"),
];

/// Template jadwal yang disimpan terpisah di `data/templates/<slug>.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Template {
    pub name: String,
    pub schedule: Schedule,
}

impl Template {
    pub fn preset_path(dir: &Path, slug: &str) -> PathBuf {
        dir.join(format!("{slug}.json"))
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| format!("gagal buat folder: {e}"))?;
            }
        }
        let text = serde_json::to_string_pretty(self)
            .map_err(|e| format!("gagal format JSON template: {e}"))?;
        fs::write(path, text).map_err(|e| format!("gagal menulis template: {e}"))
    }

    pub fn load_from(path: &Path) -> Result<Template, String> {
        let mut tpl: Template = read_json_file(path)
            .map_err(|e| format!("template invalid ({e})"))?;
        for alarm in &tpl.schedule.alarms {
            if alarm.time_parsed().is_none() {
                return Err(format!(
                    "jam tidak valid '{}' pada alarm '{}'",
                    alarm.time, alarm.name
                ));
            }
        }
        let mut seen = std::collections::HashSet::new();
        let mut next_id = tpl
            .schedule
            .alarms
            .iter()
            .map(|a| a.id)
            .max()
            .unwrap_or(0)
            + 1;
        for alarm in &mut tpl.schedule.alarms {
            if alarm.id == 0 || !seen.insert(alarm.id) {
                alarm.id = next_id;
                seen.insert(alarm.id);
                next_id += 1;
            }
        }
        Ok(tpl)
    }

    /// Buat file template bawaan yang belum ada di `data/templates/`.
    /// Tidak pernah menimpa file template yang sudah ada / sudah diedit Andi.
    pub fn ensure_defaults(current: &Schedule) {
        Self::ensure_defaults_in(&Schedule::templates_dir(), current);
    }

    pub fn ensure_defaults_in(dir: &Path, current: &Schedule) {
        let _ = fs::create_dir_all(dir);
        for &(slug, name) in TEMPLATE_PRESETS {
            let path = Self::preset_path(dir, slug);
            if path.exists() {
                continue;
            }
            let tpl = Self::default_preset(slug, name, current);
            let _ = tpl.save_to(&path);
        }
    }

    pub fn load_preset(index: usize) -> Result<Template, String> {
        let &(slug, _) = TEMPLATE_PRESETS
            .get(index)
            .ok_or_else(|| "template tidak ditemukan".to_string())?;
        let path = Self::preset_path(&Schedule::templates_dir(), slug);
        Self::load_from(&path)
    }

    pub fn save_preset(index: usize, schedule: &Schedule) -> Result<String, String> {
        let &(slug, name) = TEMPLATE_PRESETS
            .get(index)
            .ok_or_else(|| "template tidak ditemukan".to_string())?;
        let path = Self::preset_path(&Schedule::templates_dir(), slug);
        let tpl = Template {
            name: name.to_string(),
            schedule: schedule.clone(),
        };
        tpl.save_to(&path)?;
        Ok(name.to_string())
    }

    fn default_preset(slug: &str, name: &str, current: &Schedule) -> Template {
        let base_app = current.app.clone();
        let base_tz = current.timezone.clone();
        let base_warn = current.warning_default_minutes;
        let mk = |id, time: &str, days: Days, label: &str, warn: u32, enabled: bool| Alarm {
            id,
            time: time.to_string(),
            days,
            name: label.to_string(),
            sound: String::new(),
            volume: 1.0,
            warning_minutes: warn,
            enabled,
        };

        let schedule = match slug {
            "normal" => current.clone(),
            "upacara-senin" => {
                let mut s = current.clone();
                for a in &mut s.alarms {
                    if a.name.to_ascii_uppercase().contains("UPACARA") {
                        a.enabled = true;
                    }
                }
                s
            }
            "ramadhan" => Schedule {
                app: base_app,
                timezone: base_tz,
                warning_default_minutes: base_warn,
                alarms: vec![
                    mk(1, "06:10", Days::Everyday, "DZIKIR PAGI", 0, true),
                    mk(2, "07:30", Days::Weekdays, "MASUK RAMADHAN", 5, true),
                    mk(3, "08:00", Days::Weekdays, "TADARUS / MULAI BELAJAR", 0, true),
                    mk(4, "09:30", Days::Weekdays, "ISTIRAHAT", 5, true),
                    mk(5, "09:50", Days::Weekdays, "MASUK KELAS KEMBALI", 5, true),
                    mk(6, "10:30", Days::Weekdays, "PULANG SEKOLAH", 5, true),
                    mk(7, "11:59", Days::Weekdays, "DZUHUR", 0, true),
                ],
            },
            "ujian" => Schedule {
                app: base_app,
                timezone: base_tz,
                warning_default_minutes: base_warn,
                alarms: vec![
                    mk(1, "07:30", Days::Weekdays, "PERSIAPAN UJIAN", 5, true),
                    mk(2, "08:00", Days::Weekdays, "UJIAN SESI 1 MULAI", 5, true),
                    mk(3, "09:30", Days::Weekdays, "UJIAN SESI 1 SELESAI", 5, true),
                    mk(4, "10:00", Days::Weekdays, "UJIAN SESI 2 MULAI", 5, true),
                    mk(5, "11:30", Days::Weekdays, "UJIAN SESI 2 SELESAI / PULANG", 5, true),
                ],
            },
            "libur" => {
                // Semua entri tetap tersimpan, hanya dinonaktifkan agar bel hening saat libur.
                let mut s = current.clone();
                for a in &mut s.alarms {
                    a.enabled = false;
                }
                s
            }
            _ => current.clone(),
        };

        Template {
            name: name.to_string(),
            schedule,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_schedule() -> Schedule {
        Schedule {
            app: "Bel Sekolah".to_string(),
            timezone: "Asia/Jakarta".to_string(),
            warning_default_minutes: 5,
            alarms: vec![
                Alarm {
                    id: 1,
                    time: "06:10".to_string(),
                    days: Days::Everyday,
                    name: "DZIKIR PAGI".to_string(),
                    sound: String::new(),
                    volume: 1.0,
                    warning_minutes: 0,
                    enabled: true,
                },
                Alarm {
                    id: 2,
                    time: "06:50".to_string(),
                    days: Days::Custom(vec![5]),
                    name: "Alarm".to_string(),
                    sound: String::new(),
                    volume: 1.0,
                    warning_minutes: 5,
                    enabled: false,
                },
                Alarm {
                    id: 3,
                    time: "07:30".to_string(),
                    days: Days::Weekdays,
                    name: "MASUK".to_string(),
                    sound: "data/sounds/bel.mp3".to_string(),
                    volume: 0.8,
                    warning_minutes: 5,
                    enabled: true,
                },
            ],
        }
    }

    #[test]
    fn backup_restore_roundtrip_preserves_days_format_and_disabled_entries() {
        let tmp = std::env::temp_dir().join("bel-sekolah-test-roundtrip.json");
        let orig = sample_schedule();
        orig.export_to(&tmp).expect("export must succeed");

        let raw = fs::read_to_string(&tmp).unwrap();
        assert!(raw.contains("\"everyday\""));
        assert!(raw.contains("\"weekdays\""));
        assert!(raw.contains("\"Sat\""));
        assert!(!raw.contains("\"Custom\""));

        let restored = Schedule::import_from(&tmp).expect("import must succeed");
        let _ = fs::remove_file(&tmp);

        assert_eq!(restored.alarms.len(), 3);
        assert_eq!(restored.alarms[0].days, Days::Everyday);
        assert_eq!(restored.alarms[1].days, Days::Custom(vec![5]));
        assert!(!restored.alarms[1].enabled, "entri nonaktif harus dipertahankan");
        assert_eq!(restored.alarms[2].days, Days::Weekdays);
    }

    #[test]
    fn import_rejects_corrupt_json_and_invalid_time() {
        let tmp_bad = std::env::temp_dir().join("bel-sekolah-test-corrupt.json");
        fs::write(&tmp_bad, "{ bukan json valid").unwrap();
        assert!(Schedule::import_from(&tmp_bad).is_err());
        let _ = fs::remove_file(&tmp_bad);

        let tmp_time = std::env::temp_dir().join("bel-sekolah-test-badtime.json");
        let mut s = sample_schedule();
        s.alarms[0].time = "25:99".to_string();
        s.export_to(&tmp_time).unwrap();
        assert!(Schedule::import_from(&tmp_time).is_err());
        let _ = fs::remove_file(&tmp_time);
    }

    #[test]
    fn template_defaults_and_roundtrip_preserve_custom_edits_and_libur_entries() {
        let dir = std::env::temp_dir().join("bel-sekolah-test-templates");
        let _ = fs::remove_dir_all(&dir);
        let orig = sample_schedule();

        Template::ensure_defaults_in(&dir, &orig);
        for &(slug, _) in TEMPLATE_PRESETS {
            assert!(Template::preset_path(&dir, slug).exists(), "missing {slug}");
        }

        // Template Libur harus mempertahankan seluruh entri, semua enabled == false.
        let libur = Template::load_from(&Template::preset_path(&dir, "libur")).unwrap();
        assert_eq!(libur.schedule.alarms.len(), orig.alarms.len());
        assert!(libur.schedule.alarms.iter().all(|a| !a.enabled));

        // Edit template Ramadhan lalu panggil ensure_defaults_in lagi — tidak boleh tertimpa.
        let ram_path = Template::preset_path(&dir, "ramadhan");
        let mut ram = Template::load_from(&ram_path).unwrap();
        ram.schedule.alarms[0].name = "CUSTOM RAMADHAN".to_string();
        ram.save_to(&ram_path).unwrap();

        Template::ensure_defaults_in(&dir, &orig);
        let ram_after = Template::load_from(&ram_path).unwrap();
        assert_eq!(ram_after.schedule.alarms[0].name, "CUSTOM RAMADHAN");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn special_dates_off_and_template_override_work_without_touching_base_schedule() {
        let dir = std::env::temp_dir().join("bel-sekolah-test-special-dates");
        let _ = fs::remove_dir_all(&dir);
        let tpl_dir = dir.join("templates");
        let special_path = dir.join("special_dates.json");

        let base = sample_schedule();
        Template::ensure_defaults_in(&tpl_dir, &base);

        let mut sd = SpecialDates::default();
        // Senin 2026-11-30 → Libur (bel mati)
        sd.upsert(SpecialDate {
            date: "2026-11-30".to_string(),
            mode: SpecialDateMode::Off,
            template: String::new(),
            note: "Libur Sekolah".to_string(),
        });
        // Sabtu 2026-11-28 → Template Ujian (meski Ujian berpola Weekdays, tetap berlaku!)
        sd.upsert(SpecialDate {
            date: "2026-11-28".to_string(),
            mode: SpecialDateMode::Template,
            template: "ujian".to_string(),
            note: "Ujian Susulan".to_string(),
        });
        sd.save_to(&special_path).unwrap();

        let loaded = SpecialDates::load_from(&special_path);
        assert_eq!(loaded.entries.len(), 2);

        // Tanggal libur → 0 alarm.
        let mon_off = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        assert!(alarms_for_date_in(mon_off, &base.alarms, &loaded, &tpl_dir).is_empty());

        // Sabtu dengan template Ujian → 5 alarm Ujian aktif.
        let sat_ujian = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();
        let sat_alarms = alarms_for_date_in(sat_ujian, &base.alarms, &loaded, &tpl_dir);
        assert_eq!(sat_alarms.len(), 5);
        assert!(sat_alarms[0].name.contains("UJIAN"));

        // Selasa 2026-12-01 tanpa override → kembali ke jadwal rutin (DZIKIR PAGI + MASUK).
        let tue_normal = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let tue_alarms = alarms_for_date_in(tue_normal, &base.alarms, &loaded, &tpl_dir);
        assert_eq!(tue_alarms.len(), 2);

        // next_alarms_with_special_from di Senin pagi (libur) harus lompat ke Selasa 06:10.
        let mon_morning = Local
            .from_local_datetime(&mon_off.and_hms_opt(5, 0, 0).unwrap())
            .single()
            .unwrap();
        let next = base.next_alarms_with_special_from(2, mon_morning, &loaded, &tpl_dir);
        assert_eq!(next.len(), 2);
        assert_eq!(next[0].0.date_naive(), tue_normal);
        assert_eq!(next[0].1, "DZIKIR PAGI");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn system_warnings_detects_missing_sound_and_real_conflicts_only() {
        let sched = Schedule {
            app: "Bel Sekolah".to_string(),
            timezone: "Asia/Jakarta".to_string(),
            warning_default_minutes: 5,
            alarms: vec![
                // 08:00 Senin & 08:00 Rabu → beda hari, TIDAK bentrok.
                Alarm {
                    id: 1,
                    time: "08:00".to_string(),
                    days: Days::Custom(vec![0]),
                    name: "UPACARA".to_string(),
                    sound: String::new(),
                    volume: 1.0,
                    warning_minutes: 5,
                    enabled: true,
                },
                Alarm {
                    id: 2,
                    time: "08:00".to_string(),
                    days: Days::Custom(vec![2]),
                    name: "PRAMUKA".to_string(),
                    sound: String::new(),
                    volume: 1.0,
                    warning_minutes: 5,
                    enabled: true,
                },
                // 08:00 Weekdays → bentrok dengan UPACARA (Sen) dan PRAMUKA (Rab),
                // plus file suara hilang.
                Alarm {
                    id: 3,
                    time: "08:00".to_string(),
                    days: Days::Weekdays,
                    name: "BENTROK".to_string(),
                    sound: "data/sounds/file-yang-tidak-ada-xyz.mp3".to_string(),
                    volume: 1.0,
                    warning_minutes: 5,
                    enabled: true,
                },
                // Nonaktif di jam sama → tidak dianggap bentrok / hilang.
                Alarm {
                    id: 4,
                    time: "08:00".to_string(),
                    days: Days::Everyday,
                    name: "NONAKTIF".to_string(),
                    sound: "data/sounds/tidak-ada-juga.mp3".to_string(),
                    volume: 1.0,
                    warning_minutes: 0,
                    enabled: false,
                },
            ],
        };

        let (warnings, missing) = sched.system_warnings();
        let conflicts = sched.conflict_alarm_ids();
        assert!(missing.contains(&3));
        assert!(!missing.contains(&4));
        assert!(conflicts.contains(&1));
        assert!(conflicts.contains(&2));
        assert!(conflicts.contains(&3));
        assert!(!conflicts.contains(&4));
        assert!(warnings.iter().any(|w| w.contains("File suara hilang") && w.contains("BENTROK")));
        assert!(warnings.iter().any(|w| w.contains("Jadwal bentrok") && w.contains("UPACARA")));
        assert!(warnings.iter().any(|w| w.contains("Jadwal bentrok") && w.contains("PRAMUKA")));
        assert!(!warnings.iter().any(|w| w.contains("UPACARA") && w.contains("PRAMUKA")));
    }

    #[test]
    fn pin_config_hashes_verifies_persists_and_clears() {
        let path = std::env::temp_dir().join("bel-sekolah-test-pin.json");
        let _ = fs::remove_file(&path);

        let mut cfg = PinConfig::default();
        assert!(!cfg.is_set());
        assert!(cfg.set_pin("123").is_err(), "PIN < 4 karakter harus ditolak");

        cfg.set_pin("1234").expect("PIN 4 digit harus valid");
        assert!(cfg.is_set());
        assert_ne!(cfg.pin_hash, "1234");
        assert!(cfg.verify("1234"));
        assert!(!cfg.verify("0000"));

        cfg.save_to(&path).unwrap();
        let loaded = PinConfig::load_from(&path);
        assert!(loaded.verify("1234"));
        assert!(!loaded.verify("9999"));

        cfg.clear();
        cfg.save_to(&path).unwrap();
        assert!(!path.exists());
    }

    #[test]
    fn read_json_file_strips_utf8_bom() {
        let path = std::env::temp_dir().join("bel-sekolah-test-bom.json");
        let _ = fs::remove_file(&path);
        let bom_json = "\u{feff}{\"app\":\"Bel Sekolah\",\"timezone\":\"Asia/Jakarta\",\"warning_default_minutes\":5,\"alarms\":[]}";
        fs::write(&path, bom_json.as_bytes()).unwrap();

        let loaded = Schedule::import_from(&path).expect("JSON dengan UTF-8 BOM harus tetap terbaca");
        assert_eq!(loaded.app, "Bel Sekolah");
        let _ = fs::remove_file(&path);
    }
}
