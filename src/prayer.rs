//! Modul jadwal sholat & konfigurasi adzan (terpisah dari `schedule.json`).
//!
//! Sumber data:
//! 1. Utama: MyQuran API v2 (`https://api.myquran.com/v2/sholat/...`, gratis tanpa API key).
//! 2. Cadangan: API internal Kemenag SIHAT (`https://bimasislam.kemenag.go.id/api/sihat/...`),
//!    hanya dipakai jika MyQuran gagal, dengan resolusi dinamis `provinsi -> kabko -> jadwal`
//!    berdasarkan nama kota (tanpa hardcode token ID).
//!
//! Seluruh permintaan HTTP dijalankan secara sinkron lewat `ureq` pada thread background
//! (tidak pernah memblokir thread UI maupun scheduler bel sekolah).

use crate::schedule::Schedule;
use crate::scheduler;
use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, NaiveTime, TimeZone};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration as StdDuration;

pub const DEFAULT_CITY_ID: &str = "1301";
pub const DEFAULT_CITY_NAME: &str = "KOTA JAKARTA";

pub const SOURCE_MYQURAN: &str = "MyQuran API v2";
pub const SOURCE_SIHAT: &str = "Kemenag SIHAT";

const MYQURAN_CITIES_URL: &str = "https://api.myquran.com/v2/sholat/kota/semua";
const MYQURAN_SCHEDULE_BASE: &str = "https://api.myquran.com/v2/sholat/jadwal";
const MYQURAN_RANDOM_AYAT_URL: &str = "https://api.myquran.com/v2/quran/ayat/acak";
const SIHAT_BASE: &str = "https://bimasislam.kemenag.go.id/api/sihat";

/// Lima waktu sholat wajib yang bisa memicu alarm adzan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrayerName {
    Subuh,
    Dzuhur,
    Ashar,
    Maghrib,
    Isya,
}

impl PrayerName {
    pub const ALL: [PrayerName; 5] = [
        PrayerName::Subuh,
        PrayerName::Dzuhur,
        PrayerName::Ashar,
        PrayerName::Maghrib,
        PrayerName::Isya,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PrayerName::Subuh => "Subuh",
            PrayerName::Dzuhur => "Dzuhur",
            PrayerName::Ashar => "Ashar",
            PrayerName::Maghrib => "Maghrib",
            PrayerName::Isya => "Isya",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            PrayerName::Subuh => "subuh",
            PrayerName::Dzuhur => "dzuhur",
            PrayerName::Ashar => "ashar",
            PrayerName::Maghrib => "maghrib",
            PrayerName::Isya => "isya",
        }
    }
}

/// Jadwal 8 waktu sholat untuk satu hari.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrayerTimes {
    pub date: String, // "2026-11-29"
    #[serde(default)]
    pub tanggal: String, // "Minggu, 29/11/2026"
    pub imsak: String,
    pub subuh: String,
    pub terbit: String,
    pub dhuha: String,
    pub dzuhur: String,
    pub ashar: String,
    pub maghrib: String,
    pub isya: String,
}

impl PrayerTimes {
    /// Ambil jam `"HH:MM"` untuk salah satu dari 5 waktu sholat wajib.
    pub fn time_for(&self, prayer: PrayerName) -> &str {
        match prayer {
            PrayerName::Subuh => &self.subuh,
            PrayerName::Dzuhur => &self.dzuhur,
            PrayerName::Ashar => &self.ashar,
            PrayerName::Maghrib => &self.maghrib,
            PrayerName::Isya => &self.isya,
        }
    }

    /// Parse jam `"HH:MM"` untuk salah satu waktu sholat wajib.
    pub fn parsed_time_for(&self, prayer: PrayerName) -> Option<NaiveTime> {
        parse_hhmm(self.time_for(prayer))
    }

    /// Daftar 8 waktu sholat harian untuk tampilan tabel/kartu.
    pub fn all_eight(&self) -> [(&'static str, &str, Option<PrayerName>); 8] {
        [
            ("Imsak", &self.imsak, None),
            ("Subuh", &self.subuh, Some(PrayerName::Subuh)),
            ("Terbit", &self.terbit, None),
            ("Dhuha", &self.dhuha, None),
            ("Dzuhur", &self.dzuhur, Some(PrayerName::Dzuhur)),
            ("Ashar", &self.ashar, Some(PrayerName::Ashar)),
            ("Maghrib", &self.maghrib, Some(PrayerName::Maghrib)),
            ("Isya", &self.isya, Some(PrayerName::Isya)),
        ]
    }
}

/// Toggle aktif/nonaktif adzan per waktu sholat wajib.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PerPrayerAdzan {
    pub subuh: bool,
    pub dzuhur: bool,
    pub ashar: bool,
    pub maghrib: bool,
    pub isya: bool,
}

impl Default for PerPrayerAdzan {
    fn default() -> Self {
        Self {
            subuh: true,
            dzuhur: true,
            ashar: true,
            maghrib: true,
            isya: true,
        }
    }
}

impl PerPrayerAdzan {
    pub fn is_enabled(&self, prayer: PrayerName) -> bool {
        match prayer {
            PrayerName::Subuh => self.subuh,
            PrayerName::Dzuhur => self.dzuhur,
            PrayerName::Ashar => self.ashar,
            PrayerName::Maghrib => self.maghrib,
            PrayerName::Isya => self.isya,
        }
    }

    pub fn enabled_mut(&mut self, prayer: PrayerName) -> &mut bool {
        match prayer {
            PrayerName::Subuh => &mut self.subuh,
            PrayerName::Dzuhur => &mut self.dzuhur,
            PrayerName::Ashar => &mut self.ashar,
            PrayerName::Maghrib => &mut self.maghrib,
            PrayerName::Isya => &mut self.isya,
        }
    }
}

/// Konfigurasi kota dan alarm adzan, disimpan terpisah di `data/prayer_config.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PrayerConfig {
    pub city_id: String,
    pub city_name: String,
    pub adzan_enabled: bool,
    pub per_prayer: PerPrayerAdzan,
    /// File suara adzan umum (Dzuhur, Ashar, Maghrib, Isya).
    pub adzan_sound: String,
    /// File suara khusus Adzan Subuh (berbeda karena ada lafaz tatswib).
    pub adzan_subuh_sound: String,
    pub adzan_volume: f32,
}

impl Default for PrayerConfig {
    fn default() -> Self {
        Self {
            city_id: DEFAULT_CITY_ID.to_string(),
            city_name: DEFAULT_CITY_NAME.to_string(),
            adzan_enabled: true,
            per_prayer: PerPrayerAdzan::default(),
            adzan_sound: String::new(),
            adzan_subuh_sound: String::new(),
            adzan_volume: 1.0,
        }
    }
}

impl PrayerConfig {
    /// Ambil path file suara adzan sesuai waktu sholat: Subuh memakai `adzan_subuh_sound`,
    /// sedangkan Dzuhur, Ashar, Maghrib, dan Isya memakai `adzan_sound`.
    pub fn sound_for(&self, prayer: PrayerName) -> &str {
        match prayer {
            PrayerName::Subuh => &self.adzan_subuh_sound,
            PrayerName::Dzuhur
            | PrayerName::Ashar
            | PrayerName::Maghrib
            | PrayerName::Isya => &self.adzan_sound,
        }
    }

    pub fn data_path() -> PathBuf {
        Schedule::data_path().with_file_name("prayer_config.json")
    }

    pub fn load() -> Self {
        Self::load_from(&Self::data_path())
    }

    pub fn load_from(path: &Path) -> Self {
        if let Ok(text) = fs::read_to_string(path) {
            if let Ok(mut cfg) = serde_json::from_str::<Self>(&text) {
                if cfg.city_id.trim().is_empty() {
                    cfg.city_id = DEFAULT_CITY_ID.to_string();
                }
                if cfg.city_name.trim().is_empty() {
                    cfg.city_name = DEFAULT_CITY_NAME.to_string();
                }
                cfg.adzan_volume = cfg.adzan_volume.clamp(0.0, 1.0);
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to(&Self::data_path())
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        write_json_pretty(path, self)
    }
}

/// Satu entri kota dari endpoint `/v2/sholat/kota/semua`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrayerCity {
    pub id: String,
    pub lokasi: String,
}

/// Cache jadwal sholat sebulan penuh di `data/prayer_times.json`.
/// Menyimpan identitas kota & daerah agar ganti kota tidak pernah menampilkan jadwal kota lama.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrayerCache {
    pub city_id: String,
    pub city_name: String,
    #[serde(default)]
    pub region: String,
    pub year: i32,
    pub month: u32,
    pub source: String,
    pub fetched_at: String,
    pub days: Vec<PrayerTimes>,
}

/// Informasi waktu sholat wajib berikutnya beserta timestamp lokalnya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextPrayer {
    pub name: PrayerName,
    pub time_str: String,
    pub when: DateTime<Local>,
}

impl PrayerCache {
    pub fn data_path() -> PathBuf {
        Schedule::data_path().with_file_name("prayer_times.json")
    }

    pub fn load() -> Option<Self> {
        Self::load_from(&Self::data_path())
    }

    pub fn load_from(path: &Path) -> Option<Self> {
        let text = fs::read_to_string(path).ok()?;
        let cache: Self = serde_json::from_str(&text).ok()?;
        if cache.city_id.trim().is_empty() || cache.days.is_empty() {
            return None;
        }
        Some(cache)
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to(&Self::data_path())
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        write_json_pretty(path, self)
    }

    /// Apakah cache ini sesuai dengan kota & bulan yang diminta?
    pub fn matches_month(&self, city_id: &str, year: i32, month: u32) -> bool {
        self.city_id == city_id && self.year == year && self.month == month && !self.days.is_empty()
    }

    /// Apakah cache ini untuk kota yang sedang aktif (meski dari bulan sebelumnya saat offline)?
    pub fn matches_city(&self, city_id: &str) -> bool {
        self.city_id == city_id && !self.days.is_empty()
    }

    /// Ambil jadwal untuk tanggal tertentu (`YYYY-MM-DD`).
    pub fn for_date(&self, date: NaiveDate) -> Option<&PrayerTimes> {
        let key = date.format("%Y-%m-%d").to_string();
        self.days.iter().find(|d| d.date == key)
    }

    /// Cari waktu sholat wajib berikutnya dari `now` (hari ini atau Subuh besok bila tersedia di cache).
    pub fn next_prayer(&self, now: DateTime<Local>) -> Option<NextPrayer> {
        let today = now.date_naive();
        if let Some(today_times) = self.for_date(today) {
            for prayer in PrayerName::ALL {
                if let Some(t) = today_times.parsed_time_for(prayer) {
                    if let Some(dt) = Local.from_local_datetime(&today.and_time(t)).single() {
                        if dt > now {
                            return Some(NextPrayer {
                                name: prayer,
                                time_str: today_times.time_for(prayer).to_string(),
                                when: dt,
                            });
                        }
                    }
                }
            }
        }
        let tomorrow = today + Duration::days(1);
        if let Some(tomorrow_times) = self.for_date(tomorrow) {
            if let Some(t) = tomorrow_times.parsed_time_for(PrayerName::Subuh) {
                if let Some(dt) = Local.from_local_datetime(&tomorrow.and_time(t)).single() {
                    return Some(NextPrayer {
                        name: PrayerName::Subuh,
                        time_str: tomorrow_times.subuh.clone(),
                        when: dt,
                    });
                }
            }
        }
        None
    }
}

/// Evaluasi 5 waktu adzan hari ini memakai `scheduler::is_due(now, target, window_secs)`.
/// Menghormati toggle global `adzan_enabled`, toggle per waktu sholat, kecocokan kota cache,
/// dan kunci anti-bunyi-ganda per tanggal + nama sholat (`adzan|YYYY-MM-DD|subuh`).
/// Tidak ada peringatan 5 menit untuk adzan (bunyi tepat waktu saja).
pub fn due_adzan_prayers(
    now: DateTime<Local>,
    cache: &PrayerCache,
    config: &PrayerConfig,
    triggered_adzan: &HashSet<String>,
    window_secs: i64,
) -> Vec<(PrayerName, String, String)> {
    if !config.adzan_enabled || !cache.matches_city(&config.city_id) {
        return Vec::new();
    }
    let today = now.date_naive();
    let Some(today_times) = cache.for_date(today) else {
        return Vec::new();
    };
    let date_key = today.format("%Y-%m-%d").to_string();
    let mut due = Vec::new();

    for prayer in PrayerName::ALL {
        if !config.per_prayer.is_enabled(prayer) {
            continue;
        }
        let Some(t) = today_times.parsed_time_for(prayer) else {
            continue;
        };
        let Some(target) = Local.from_local_datetime(&today.and_time(t)).single() else {
            continue;
        };
        let key = format!("adzan|{date_key}|{}", prayer.key());
        if !triggered_adzan.contains(&key) && scheduler::is_due(now, target, window_secs) {
            due.push((prayer, today_times.time_for(prayer).to_string(), key));
        }
    }
    due
}

/// Hasil fetch bulanan yang mengembalikan cache baru sekaligus catatan fallback bila terjadi.
#[derive(Debug, Clone)]
pub struct FetchMonthOutcome {
    pub cache: PrayerCache,
    pub fallback_reason: Option<String>,
}

/// Status tampilan fetch jadwal sholat (online, offline memakai cache, sedang memuat, atau gagal).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum PrayerSyncStatus {
    #[default]
    Idle,
    Fetching,
    Online,
    OfflineCache {
        fetched_at: String,
        error: String,
    },
    Error(String),
}

/// Path cache daftar kota MyQuran (`data/prayer_cities.json`).
pub fn cities_cache_path() -> PathBuf {
    Schedule::data_path().with_file_name("prayer_cities.json")
}

pub fn load_cached_cities() -> Vec<PrayerCity> {
    load_cached_cities_from(&cities_cache_path())
}

pub fn load_cached_cities_from(path: &Path) -> Vec<PrayerCity> {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<PrayerCity>>(&s).ok())
        .unwrap_or_default()
}

pub fn save_cached_cities(cities: &[PrayerCity]) -> Result<(), String> {
    write_json_pretty(&cities_cache_path(), cities)
}

/// Satu entri konten Ayat Hari Ini untuk kartu Dashboard (100% offline).
#[derive(Debug, Clone, Copy)]
pub struct DailyVerse {
    pub reference: &'static str,
    pub text: &'static str,
    pub topic: &'static str,
}

/// Koleksi terjemahan ayat Al-Qur'an pilihan (ringkas, bertema ilmu, waktu, sholat, akhlak).
pub const DAILY_VERSES: &[DailyVerse] = &[
    DailyVerse {
        reference: "QS. Al-Insyirah [94]: 5-6",
        text: "Maka sesungguhnya beserta kesulitan ada kemudahan. Sesungguhnya beserta kesulitan itu ada kemudahan.",
        topic: "Kemudahan setelah kesulitan",
    },
    DailyVerse {
        reference: "QS. Al-Mujadalah [58]: 11",
        text: "Allah akan mengangkat derajat orang-orang yang beriman di antaramu dan orang-orang yang diberi ilmu beberapa derajat.",
        topic: "Keutamaan menuntut ilmu",
    },
    DailyVerse {
        reference: "QS. Al-'Ashr [103]: 1-3",
        text: "Demi masa. Sungguh, manusia berada dalam kerugian, kecuali orang-orang yang beriman dan mengerjakan kebajikan serta saling menasihati untuk kebenaran dan kesabaran.",
        topic: "Menghargai waktu",
    },
    DailyVerse {
        reference: "QS. Thaha [20]: 114",
        text: "Dan katakanlah: Ya Tuhanku, tambahkanlah kepadaku ilmu pengetahuan.",
        topic: "Doa memohon tambahan ilmu",
    },
    DailyVerse {
        reference: "QS. Al-Baqarah [2]: 153",
        text: "Wahai orang-orang yang beriman, mohonlah pertolongan kepada Allah dengan sabar dan sholat. Sungguh, Allah beserta orang-orang yang sabar.",
        topic: "Sabar dan menjaga sholat",
    },
    DailyVerse {
        reference: "QS. Ibrahim [14]: 7",
        text: "Sesungguhnya jika kamu bersyukur, niscaya Aku akan menambah nikmat kepadamu.",
        topic: "Bersyukur atas nikmat",
    },
    DailyVerse {
        reference: "QS. Al-Baqarah [2]: 286",
        text: "Allah tidak membebani seseorang melainkan sesuai dengan kesanggupannya.",
        topic: "Rahmat dan kesanggupan manusia",
    },
    DailyVerse {
        reference: "QS. Al-Ma'idah [5]: 2",
        text: "Dan tolong-menolonglah kamu dalam mengerjakan kebajikan dan takwa, dan jangan tolong-menolong dalam berbuat dosa dan permusuhan.",
        topic: "Tolong-menolong dalam kebaikan",
    },
    DailyVerse {
        reference: "QS. Ar-Ra'd [13]: 28",
        text: "Ingatlah, hanya dengan mengingat Allah hati menjadi tenteram.",
        topic: "Ketenangan hati dengan dzikir",
    },
    DailyVerse {
        reference: "QS. Al-'Ankabut [29]: 45",
        text: "Dirikanlah sholat. Sesungguhnya sholat itu mencegah dari perbuatan keji dan mungkar.",
        topic: "Keutamaan mendirikan sholat",
    },
    DailyVerse {
        reference: "QS. Al-Isra' [17]: 23",
        text: "Dan Tuhanmu telah memerintahkan agar kamu jangan menyembah selain Dia dan hendaklah berbuat baik kepada ibu bapak.",
        topic: "Berbakti kepada orang tua",
    },
    DailyVerse {
        reference: "QS. Az-Zumar [39]: 9",
        text: "Katakanlah: Apakah sama orang-orang yang mengetahui dengan orang-orang yang tidak mengetahui? Sebenarnya hanya orang yang berakal sehat yang dapat menerima pelajaran.",
        topic: "Kemuliaan orang berilmu",
    },
    DailyVerse {
        reference: "QS. An-Nahl [16]: 97",
        text: "Barang siapa mengerjakan kebajikan, baik laki-laki maupun perempuan dalam keadaan beriman, maka pasti akan Kami berikan kepadanya kehidupan yang baik.",
        topic: "Buah amal kebajikan",
    },
    DailyVerse {
        reference: "QS. Al-Hujurat [49]: 13",
        text: "Sesungguhnya yang paling mulia di antara kamu di sisi Allah ialah orang yang paling bertakwa.",
        topic: "Kemuliaan ketakwaan",
    },
    DailyVerse {
        reference: "QS. Al-Baqarah [2]: 152",
        text: "Maka ingatlah kepada-Ku, Aku pun akan ingat kepadamu. Bersyukurlah kepada-Ku, dan janganlah kamu ingkar kepada-Ku.",
        topic: "Mengingat Allah dan bersyukur",
    },
    DailyVerse {
        reference: "QS. Ali 'Imran [3]: 159",
        text: "Maka berkat rahmat Allah engkau berlaku lemah lembut terhadap mereka. Apabila engkau telah membulatkan tekad, maka bertawakallah kepada Allah.",
        topic: "Lemah lembut dan tawakal",
    },
    DailyVerse {
        reference: "QS. Luqman [31]: 17",
        text: "Wahai anakku, laksanakanlah sholat dan suruhlah manusia berbuat yang makruf dan cegahlah dari yang mungkar serta bersabarlah terhadap apa yang menimpamu.",
        topic: "Nasihat Luqman kepada anaknya",
    },
    DailyVerse {
        reference: "QS. Al-Hasyr [59]: 18",
        text: "Wahai orang-orang yang beriman, bertakwalah kepada Allah dan hendaklah setiap orang memperhatikan apa yang telah diperbuatnya untuk hari esok.",
        topic: "Muhasabah untuk hari esok",
    },
    DailyVerse {
        reference: "QS. At-Talaq [65]: 2-3",
        text: "Barang siapa bertakwa kepada Allah niscaya Dia akan membukakan jalan keluar baginya, dan memberinya rezeki dari arah yang tidak disangka-sangkanya.",
        topic: "Jalan keluar bagi orang bertakwa",
    },
    DailyVerse {
        reference: "QS. Al-Furqan [25]: 63",
        text: "Adapun hamba-hamba Tuhan Yang Maha Pengasih itu adalah orang-orang yang berjalan di bumi dengan rendah hati.",
        topic: "Sikap rendah hati",
    },
    DailyVerse {
        reference: "QS. Fushshilat [41]: 34",
        text: "Tolaklah kejahatan itu dengan cara yang lebih baik, sehingga orang yang ada rasa permusuhan antara kamu dan dia akan seperti teman yang setia.",
        topic: "Membalas keburukan dengan kebaikan",
    },
    DailyVerse {
        reference: "QS. Al-Baqarah [2]: 186",
        text: "Apabila hamba-hamba-Ku bertanya kepadamu tentang Aku, maka sesungguhnya Aku dekat. Aku kabulkan permohonan orang yang berdoa apabila dia berdoa kepada-Ku.",
        topic: "Kedekatan Allah dan doa",
    },
    DailyVerse {
        reference: "QS. An-Nisa' [4]: 58",
        text: "Sungguh, Allah menyuruhmu menyampaikan amanat kepada yang berhak menerimanya, dan apabila kamu menetapkan hukum di antara manusia hendaknya kamu menetapkannya dengan adil.",
        topic: "Menjaga amanah dan keadilan",
    },
    DailyVerse {
        reference: "QS. Al-Baqarah [2]: 261",
        text: "Perumpamaan orang yang menginfakkan hartanya di jalan Allah seperti sebutir biji yang menumbuhkan tujuh tangkai, pada setiap tangkai ada seratus biji.",
        topic: "Keberkahan berbagi",
    },
];

/// Cache harian Ayat Hari Ini dari MyQuran API v2 (`/v2/quran/ayat/acak`)
/// disimpan di `data/daily_verse.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachedDailyVerse {
    pub date: String,      // "2026-11-29"
    pub reference: String, // "QS. 'Abasa [80]: 22"
    #[serde(default)]
    pub arab: String,
    #[serde(default)]
    pub latin: String,
    pub text: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub fetched_at: String,
}

impl CachedDailyVerse {
    pub fn data_path() -> PathBuf {
        Schedule::data_path().with_file_name("daily_verse.json")
    }

    pub fn load() -> Option<Self> {
        Self::load_from(&Self::data_path())
    }

    pub fn load_from(path: &Path) -> Option<Self> {
        let text = fs::read_to_string(path).ok()?;
        let v: Self = serde_json::from_str(&text).ok()?;
        if v.reference.trim().is_empty() || v.text.trim().is_empty() {
            return None;
        }
        Some(v)
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to(&Self::data_path())
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        write_json_pretty(path, self)
    }

    pub fn is_for_date(&self, date: NaiveDate) -> bool {
        self.date == date.format("%Y-%m-%d").to_string()
    }
}

/// Ambil satu ayat acak dari MyQuran API v2 (`GET /v2/quran/ayat/acak`) untuk Ayat Hari Ini.
pub fn fetch_random_verse(today: NaiveDate) -> Result<CachedDailyVerse, String> {
    let agent = build_http_agent()?;
    let body = http_get_text(&agent, MYQURAN_RANDOM_AYAT_URL)?;
    let fetched_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    parse_myquran_random_ayat_json(&body, today, &fetched_at)
}

#[derive(Deserialize)]
struct MyQuranAyatResp {
    #[serde(default)]
    status: Option<bool>,
    data: Option<MyQuranAyatData>,
}

#[derive(Deserialize)]
struct MyQuranAyatData {
    #[serde(default)]
    info: Option<MyQuranAyatInfo>,
    #[serde(default)]
    ayat: Option<MyQuranAyatBody>,
}

#[derive(Deserialize)]
struct MyQuranAyatInfo {
    #[serde(default)]
    surat: Option<MyQuranSuratInfo>,
}

#[derive(Deserialize)]
struct MyQuranSuratInfo {
    #[serde(default)]
    id: serde_json::Value,
    #[serde(default)]
    nama: Option<MyQuranSuratNama>,
}

#[derive(Deserialize)]
struct MyQuranSuratNama {
    #[serde(default)]
    id: String,
}

#[derive(Deserialize)]
struct MyQuranAyatBody {
    #[serde(default)]
    arab: String,
    #[serde(default)]
    surah: serde_json::Value,
    #[serde(default)]
    ayah: serde_json::Value,
    #[serde(default)]
    latin: String,
    #[serde(default)]
    text: String,
}

pub fn parse_myquran_random_ayat_json(
    body: &str,
    today: NaiveDate,
    fetched_at: &str,
) -> Result<CachedDailyVerse, String> {
    let parsed: MyQuranAyatResp =
        serde_json::from_str(body).map_err(|e| format!("JSON ayat MyQuran tidak valid: {e}"))?;
    if parsed.status == Some(false) {
        return Err("MyQuran ayat mengembalikan status=false".to_string());
    }
    let Some(data) = parsed.data else {
        return Err("field 'data' ayat MyQuran kosong".to_string());
    };
    let Some(ayat) = data.ayat else {
        return Err("field 'ayat' MyQuran kosong".to_string());
    };
    let text = ayat.text.trim().to_string();
    if text.is_empty() {
        return Err("teks terjemahan ayat kosong".to_string());
    }

    let surah_info = data.info.and_then(|i| i.surat);
    let surah_name = surah_info
        .as_ref()
        .and_then(|s| s.nama.as_ref())
        .map(|n| n.id.trim().to_string())
        .filter(|s| !s.is_empty());
    let surah_num = json_value_to_string(&ayat.surah)
        .filter(|s| !s.is_empty())
        .or_else(|| surah_info.as_ref().and_then(|s| json_value_to_string(&s.id)))
        .unwrap_or_default();
    let ayah_num = json_value_to_string(&ayat.ayah).unwrap_or_default();

    let reference = match (surah_name, surah_num.is_empty(), ayah_num.is_empty()) {
        (Some(name), false, false) => format!("QS. {name} [{surah_num}]: {ayah_num}"),
        (Some(name), _, false) => format!("QS. {name}: {ayah_num}"),
        (None, false, false) => format!("QS. {surah_num}: {ayah_num}"),
        _ => "Al-Qur'an".to_string(),
    };

    Ok(CachedDailyVerse {
        date: today.format("%Y-%m-%d").to_string(),
        reference,
        arab: ayat.arab.trim().to_string(),
        latin: sanitize_latin_for_ui(ayat.latin.trim()),
        text,
        source: SOURCE_MYQURAN.to_string(),
        fetched_at: fetched_at.to_string(),
    })
}

/// Bersihkan diakritik transliterasi Arab-Latin (seperti `ḥ`, `ṭ`, `ṣ`, `ḍ`, `ẓ`, `ā`, `ī`, `ū`)
/// yang tidak tersedia di font sistem Windows sehingga tidak pernah muncul kotak kosong (`□`).
pub fn sanitize_latin_for_ui(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            // Abaikan combining diacritical marks (mis. dot-below / macron gabungan)
            '\u{0300}'..='\u{036F}' => {}
            'ā' | 'á' | 'à' | 'â' | 'ä' => out.push('a'),
            'Ā' | 'Á' | 'À' | 'Â' | 'Ä' => out.push('A'),
            'ī' | 'í' | 'ì' | 'î' | 'ï' => out.push('i'),
            'Ī' | 'Í' | 'Ì' | 'Î' | 'Ï' => out.push('I'),
            'ū' | 'ú' | 'ù' | 'û' | 'ü' => out.push('u'),
            'Ū' | 'Ú' | 'Ù' | 'Û' | 'Ü' => out.push('U'),
            'ḥ' | 'ĥ' => out.push('h'),
            'Ḥ' | 'Ĥ' => out.push('H'),
            'ḫ' => out.push_str("kh"),
            'Ḫ' => out.push_str("Kh"),
            'ṭ' => out.push('t'),
            'Ṭ' => out.push('T'),
            'ṣ' | 'ṡ' | 'ś' | 'š' => out.push('s'),
            'Ṣ' | 'Ṡ' | 'Ś' | 'Š' => out.push('S'),
            'ḍ' => out.push('d'),
            'Ḍ' => out.push('D'),
            'ẓ' | 'ż' | 'ẕ' => out.push('z'),
            'Ẓ' | 'Ż' | 'Ẕ' => out.push('Z'),
            'ḳ' => out.push('q'),
            'Ḳ' => out.push('Q'),
            '‘' | '’' | 'ʼ' | 'ʻ' | 'ʾ' | 'ʿ' => out.push('\''),
            _ => out.push(ch),
        }
    }
    out
}

/// Ambil Ayat Hari Ini offline (fallback saat tidak ada internet & belum ada cache online).
pub fn daily_verse_for(date: NaiveDate, offset: isize) -> &'static DailyVerse {
    let len = DAILY_VERSES.len() as isize;
    let base = (date.year() as isize * 366 + date.ordinal0() as isize) + offset;
    let idx = base.rem_euclid(len) as usize;
    &DAILY_VERSES[idx]
}

/// Filter daftar kota berdasarkan kata kunci (nama lokasi atau ID, case-insensitive).
pub fn filter_cities<'a>(cities: &'a [PrayerCity], query: &str) -> Vec<&'a PrayerCity> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return cities.iter().collect();
    }
    cities
        .iter()
        .filter(|c| {
            c.lokasi.to_ascii_lowercase().contains(&q) || c.id.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

fn build_http_agent() -> Result<ureq::Agent, String> {
    let tls = native_tls::TlsConnector::new()
        .map_err(|e| format!("gagal inisialisasi TLS Windows: {e}"))?;
    Ok(ureq::AgentBuilder::new()
        .tls_connector(Arc::new(tls))
        .timeout_connect(StdDuration::from_secs(8))
        .timeout_read(StdDuration::from_secs(15))
        .timeout_write(StdDuration::from_secs(10))
        .user_agent("BelSekolah/0.1 (Windows)")
        .build())
}

fn http_get_text(agent: &ureq::Agent, url: &str) -> Result<String, String> {
    let resp = agent
        .get(url)
        .call()
        .map_err(|e| format!("gagal HTTP GET {url}: {e}"))?;
    resp.into_string()
        .map_err(|e| format!("gagal membaca respons {url}: {e}"))
}

/// Ambil seluruh daftar kota dari MyQuran (`/v2/sholat/kota/semua`).
pub fn fetch_all_cities() -> Result<Vec<PrayerCity>, String> {
    let agent = build_http_agent()?;
    let body = http_get_text(&agent, MYQURAN_CITIES_URL)?;
    parse_myquran_cities_json(&body)
}

/// Ambil jadwal sholat sebulan penuh untuk `(city_id, city_name, year, month)`:
/// 1) Coba sumber utama **MyQuran API v2**.
/// 2) Hanya jika MyQuran gagal, coba sumber cadangan **Kemenag SIHAT**
///    (resolusi dinamis `provinsi -> kabko -> jadwal` berdasarkan nama kota).
pub fn fetch_month_with_fallback(
    city_id: &str,
    city_name: &str,
    region_hint: Option<&str>,
    year: i32,
    month: u32,
) -> Result<FetchMonthOutcome, String> {
    let agent = build_http_agent()?;
    let fetched_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    match fetch_month_myquran(&agent, city_id, city_name, year, month, &fetched_at) {
        Ok(cache) => Ok(FetchMonthOutcome {
            cache,
            fallback_reason: None,
        }),
        Err(myquran_err) => {
            match fetch_month_sihat(
                &agent,
                city_id,
                city_name,
                region_hint,
                year,
                month,
                &fetched_at,
            ) {
                Ok(cache) => Ok(FetchMonthOutcome {
                    cache,
                    fallback_reason: Some(myquran_err),
                }),
                Err(sihat_err) => Err(format!(
                    "MyQuran gagal ({myquran_err}); cadangan Kemenag SIHAT juga gagal ({sihat_err})"
                )),
            }
        }
    }
}

fn fetch_month_myquran(
    agent: &ureq::Agent,
    city_id: &str,
    fallback_city_name: &str,
    year: i32,
    month: u32,
    fetched_at: &str,
) -> Result<PrayerCache, String> {
    let url = format!(
        "{MYQURAN_SCHEDULE_BASE}/{}/{year}/{month:02}",
        url_encode(city_id.trim())
    );
    let body = http_get_text(agent, &url)?;
    parse_myquran_month_json(&body, city_id, fallback_city_name, year, month, fetched_at)
}

/// Fetch cadangan Kemenag SIHAT: selalu resolve `provinsi -> kabko -> jadwal` berdasarkan nama.
/// Tidak pernah meng-hardcode token ID provinsi maupun kabko.
fn fetch_month_sihat(
    agent: &ureq::Agent,
    city_id: &str,
    city_name: &str,
    region_hint: Option<&str>,
    year: i32,
    month: u32,
    fetched_at: &str,
) -> Result<PrayerCache, String> {
    let prov_body = http_get_text(agent, &format!("{SIHAT_BASE}/provinsi"))?;
    let mut provinces = parse_sihat_list_json(&prov_body)?;
    if provinces.is_empty() {
        return Err("daftar provinsi SIHAT kosong".to_string());
    }

    // Prioritaskan provinsi yang paling mungkin cocok (berdasarkan region_hint atau nama kota)
    // agar tidak perlu menanyakan 34 provinsi jika bisa ketemu di 1-2 permintaan awal.
    let target_city_norm = normalize_place_name(city_name);
    let hint_norm = region_hint
        .map(normalize_place_name)
        .filter(|s| !s.is_empty());

    provinces.sort_by_key(|p| {
        let p_norm = normalize_place_name(&p.name);
        if let Some(ref h) = hint_norm {
            if p_norm == *h || p_norm.contains(h) || h.contains(&p_norm) {
                return 0;
            }
        }
        if target_city_norm.contains(&p_norm)
            || (target_city_norm.contains("JAKARTA") && p_norm.contains("JAKARTA"))
            || (target_city_norm.contains("YOGYAKARTA") && p_norm.contains("YOGYAKARTA"))
        {
            return 1;
        }
        2
    });

    let mut matched: Option<(SihatItem, SihatItem)> = None;
    for prov in &provinces {
        let url = format!("{SIHAT_BASE}/kabko?prov={}", url_encode(&prov.id));
        let Ok(kabko_body) = http_get_text(agent, &url) else {
            continue;
        };
        let Ok(kabkos) = parse_sihat_list_json(&kabko_body) else {
            continue;
        };
        if let Some(found) = find_matching_sihat_kabko(&kabkos, city_name) {
            matched = Some((prov.clone(), found));
            break;
        }
    }

    let Some((prov, kabko)) = matched else {
        return Err(format!(
            "kota '{city_name}' tidak ditemukan di daftar kabko Kemenag SIHAT"
        ));
    };

    let jadwal_url = format!(
        "{SIHAT_BASE}/jadwal?prov={}&kabko={}&thn={year}&bln={month}",
        url_encode(&prov.id),
        url_encode(&kabko.id)
    );
    let jadwal_body = http_get_text(agent, &jadwal_url)?;
    parse_sihat_month_json(
        &jadwal_body,
        city_id,
        &kabko.name,
        &prov.name,
        year,
        month,
        fetched_at,
    )
}

// --- Parser JSON (dipisahkan agar dapat diuji penuh lewat unit test tanpa internet) ---

#[derive(Deserialize)]
struct MyQuranCitiesResp {
    #[serde(default)]
    data: Vec<MyQuranCityRaw>,
}

#[derive(Deserialize)]
struct MyQuranCityRaw {
    id: serde_json::Value,
    lokasi: String,
}

pub fn parse_myquran_cities_json(body: &str) -> Result<Vec<PrayerCity>, String> {
    let parsed: MyQuranCitiesResp =
        serde_json::from_str(body).map_err(|e| format!("JSON daftar kota tidak valid: {e}"))?;
    let mut cities: Vec<PrayerCity> = parsed
        .data
        .into_iter()
        .filter_map(|c| {
            let id = json_value_to_string(&c.id)?;
            let lokasi = c.lokasi.trim().to_string();
            if id.is_empty() || lokasi.is_empty() {
                None
            } else {
                Some(PrayerCity { id, lokasi })
            }
        })
        .collect();
    if cities.is_empty() {
        return Err("daftar kota MyQuran kosong".to_string());
    }
    cities.sort_by(|a, b| a.lokasi.cmp(&b.lokasi));
    Ok(cities)
}

#[derive(Deserialize)]
struct MyQuranMonthResp {
    #[serde(default)]
    status: Option<bool>,
    data: Option<MyQuranMonthData>,
}

#[derive(Deserialize)]
struct MyQuranMonthData {
    #[serde(default)]
    lokasi: String,
    #[serde(default)]
    daerah: String,
    #[serde(default)]
    jadwal: Vec<MyQuranDayRaw>,
}

#[derive(Deserialize)]
struct MyQuranDayRaw {
    #[serde(default)]
    tanggal: String,
    #[serde(default)]
    imsak: String,
    #[serde(default)]
    subuh: String,
    #[serde(default)]
    terbit: String,
    #[serde(default)]
    dhuha: String,
    #[serde(default)]
    dzuhur: String,
    #[serde(default)]
    ashar: String,
    #[serde(default)]
    maghrib: String,
    #[serde(default)]
    isya: String,
    #[serde(default)]
    date: String,
}

pub fn parse_myquran_month_json(
    body: &str,
    city_id: &str,
    fallback_city_name: &str,
    year: i32,
    month: u32,
    fetched_at: &str,
) -> Result<PrayerCache, String> {
    let parsed: MyQuranMonthResp =
        serde_json::from_str(body).map_err(|e| format!("JSON jadwal MyQuran tidak valid: {e}"))?;
    if parsed.status == Some(false) {
        return Err("MyQuran mengembalikan status=false".to_string());
    }
    let Some(data) = parsed.data else {
        return Err("field 'data' MyQuran kosong".to_string());
    };
    let mut days: Vec<PrayerTimes> = data
        .jadwal
        .into_iter()
        .filter_map(|d| {
            let date = d.date.trim().to_string();
            if date.is_empty() {
                return None;
            }
            Some(PrayerTimes {
                date,
                tanggal: d.tanggal.trim().to_string(),
                imsak: clean_hhmm(&d.imsak),
                subuh: clean_hhmm(&d.subuh),
                terbit: clean_hhmm(&d.terbit),
                dhuha: clean_hhmm(&d.dhuha),
                dzuhur: clean_hhmm(&d.dzuhur),
                ashar: clean_hhmm(&d.ashar),
                maghrib: clean_hhmm(&d.maghrib),
                isya: clean_hhmm(&d.isya),
            })
        })
        .collect();
    if days.is_empty() {
        return Err("daftar jadwal MyQuran kosong".to_string());
    }
    days.sort_by(|a, b| a.date.cmp(&b.date));

    let city_name = if data.lokasi.trim().is_empty() {
        fallback_city_name.to_string()
    } else {
        data.lokasi.trim().to_string()
    };
    Ok(PrayerCache {
        city_id: city_id.to_string(),
        city_name,
        region: data.daerah.trim().to_string(),
        year,
        month,
        source: SOURCE_MYQURAN.to_string(),
        fetched_at: fetched_at.to_string(),
        days,
    })
}

#[derive(Debug, Clone, Deserialize)]
struct SihatItem {
    id: String,
    name: String,
}

#[derive(Deserialize)]
struct SihatListResp {
    #[serde(default)]
    data: Vec<SihatItem>,
}

fn parse_sihat_list_json(body: &str) -> Result<Vec<SihatItem>, String> {
    let parsed: SihatListResp =
        serde_json::from_str(body).map_err(|e| format!("JSON daftar SIHAT tidak valid: {e}"))?;
    Ok(parsed
        .data
        .into_iter()
        .filter(|i| !i.id.trim().is_empty() && !i.name.trim().is_empty())
        .collect())
}

#[derive(Deserialize)]
struct SihatMonthResp {
    #[serde(default)]
    status: serde_json::Value,
    #[serde(default)]
    prov: String,
    #[serde(default)]
    kabko: String,
    #[serde(default)]
    data: BTreeMap<String, SihatDayRaw>,
}

#[derive(Deserialize)]
struct SihatDayRaw {
    #[serde(default)]
    tanggal: String,
    #[serde(default)]
    imsak: String,
    #[serde(default)]
    subuh: String,
    #[serde(default)]
    terbit: String,
    #[serde(default)]
    dhuha: String,
    #[serde(default)]
    dzuhur: String,
    #[serde(default)]
    ashar: String,
    #[serde(default)]
    maghrib: String,
    #[serde(default)]
    isya: String,
}

pub fn parse_sihat_month_json(
    body: &str,
    city_id: &str,
    fallback_city_name: &str,
    fallback_region: &str,
    year: i32,
    month: u32,
    fetched_at: &str,
) -> Result<PrayerCache, String> {
    let parsed: SihatMonthResp =
        serde_json::from_str(body).map_err(|e| format!("JSON jadwal SIHAT tidak valid: {e}"))?;
    let status_ok = match &parsed.status {
        serde_json::Value::Number(n) => n.as_i64() == Some(1),
        serde_json::Value::Bool(b) => *b,
        serde_json::Value::String(s) => s == "1" || s.eq_ignore_ascii_case("true"),
        _ => !parsed.data.is_empty(),
    };
    if !status_ok || parsed.data.is_empty() {
        return Err("respons jadwal SIHAT kosong atau status gagal".to_string());
    }

    let days: Vec<PrayerTimes> = parsed
        .data
        .into_iter()
        .map(|(date, d)| PrayerTimes {
            date: date.trim().to_string(),
            tanggal: d.tanggal.trim().to_string(),
            imsak: clean_hhmm(&d.imsak),
            subuh: clean_hhmm(&d.subuh),
            terbit: clean_hhmm(&d.terbit),
            dhuha: clean_hhmm(&d.dhuha),
            dzuhur: clean_hhmm(&d.dzuhur),
            ashar: clean_hhmm(&d.ashar),
            maghrib: clean_hhmm(&d.maghrib),
            isya: clean_hhmm(&d.isya),
        })
        .collect();

    let city_name = if parsed.kabko.trim().is_empty() {
        fallback_city_name.to_string()
    } else {
        parsed.kabko.trim().to_string()
    };
    let region = if parsed.prov.trim().is_empty() {
        fallback_region.to_string()
    } else {
        parsed.prov.trim().to_string()
    };

    Ok(PrayerCache {
        city_id: city_id.to_string(),
        city_name,
        region,
        year,
        month,
        source: SOURCE_SIHAT.to_string(),
        fetched_at: fetched_at.to_string(),
        days,
    })
}

fn find_matching_sihat_kabko(kabkos: &[SihatItem], city_name: &str) -> Option<SihatItem> {
    let target = normalize_place_name(city_name);
    if target.is_empty() {
        return None;
    }
    if let Some(exact) = kabkos
        .iter()
        .find(|k| normalize_place_name(&k.name) == target)
    {
        return Some(exact.clone());
    }
    kabkos
        .iter()
        .find(|k| {
            let kn = normalize_place_name(&k.name);
            kn.contains(&target) || target.contains(&kn)
        })
        .cloned()
}

fn normalize_place_name(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_uppercase()
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn json_value_to_string(v: &serde_json::Value) -> Option<String> {
    match v {
        serde_json::Value::String(s) => Some(s.trim().to_string()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn clean_hhmm(raw: &str) -> String {
    let s = raw.trim();
    if let Some(t) = parse_hhmm(s) {
        t.format("%H:%M").to_string()
    } else {
        s.to_string()
    }
}

pub fn parse_hhmm(raw: &str) -> Option<NaiveTime> {
    let s = raw.trim();
    NaiveTime::parse_from_str(s, "%H:%M")
        .or_else(|_| NaiveTime::parse_from_str(s, "%H:%M:%S"))
        .ok()
}

fn write_json_pretty<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| format!("gagal buat folder: {e}"))?;
        }
    }
    let text = serde_json::to_string_pretty(value)
        .map_err(|e| format!("gagal format JSON: {e}"))?;
    fs::write(path, text).map_err(|e| format!("gagal menulis {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prayer_config_defaults_to_jakarta_1301_and_roundtrips() {
        let dir = std::env::temp_dir().join(format!("bel_prayer_cfg_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("prayer_config.json");

        let def = PrayerConfig::load_from(&path);
        assert_eq!(def.city_id, "1301");
        assert_eq!(def.city_name, "KOTA JAKARTA");
        assert!(def.adzan_enabled);
        assert!(def.per_prayer.subuh && def.per_prayer.dzuhur && def.per_prayer.isya);

        let mut custom = def;
        custom.city_id = "1225".to_string();
        custom.city_name = "KOTA DEPOK".to_string();
        custom.per_prayer.subuh = false;
        custom.adzan_sound = "data/sounds/adzan.mp3".to_string();
        custom.adzan_subuh_sound = "data/sounds/adzan-subuh.mp3".to_string();
        custom.adzan_volume = 0.85;
        custom.save_to(&path).unwrap();

        let loaded = PrayerConfig::load_from(&path);
        assert_eq!(loaded.city_id, "1225");
        assert_eq!(loaded.city_name, "KOTA DEPOK");
        assert!(!loaded.per_prayer.subuh);
        assert!(loaded.per_prayer.dzuhur);
        assert_eq!(loaded.adzan_sound, "data/sounds/adzan.mp3");
        assert_eq!(loaded.adzan_subuh_sound, "data/sounds/adzan-subuh.mp3");
        assert_eq!(loaded.sound_for(PrayerName::Subuh), "data/sounds/adzan-subuh.mp3");
        assert_eq!(loaded.sound_for(PrayerName::Dzuhur), "data/sounds/adzan.mp3");
        assert_eq!(loaded.sound_for(PrayerName::Ashar), "data/sounds/adzan.mp3");
        assert_eq!(loaded.sound_for(PrayerName::Maghrib), "data/sounds/adzan.mp3");
        assert_eq!(loaded.sound_for(PrayerName::Isya), "data/sounds/adzan.mp3");
        assert!((loaded.adzan_volume - 0.85).abs() < 1e-6);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_myquran_and_sihat_month_json_identically_and_cache_checks_city() {
        let myquran = r#"{
            "status": true,
            "data": {
                "id": 1225,
                "lokasi": "KOTA DEPOK",
                "daerah": "JAWA BARAT",
                "jadwal": [
                    {
                        "tanggal": "Minggu, 29/11/2026",
                        "imsak": "03:56",
                        "subuh": "04:06",
                        "terbit": "05:24",
                        "dhuha": "05:53",
                        "dzuhur": "11:45",
                        "ashar": "15:09",
                        "maghrib": "17:58",
                        "isya": "19:13",
                        "date": "2026-11-29"
                    }
                ]
            }
        }"#;
        let sihat = r#"{
            "status": 1,
            "prov": "JAWA BARAT",
            "kabko": "KOTA DEPOK",
            "data": {
                "2026-11-29": {
                    "tanggal": "Minggu, 29/11/2026",
                    "imsak": "03:56",
                    "subuh": "04:06",
                    "terbit": "05:24",
                    "dhuha": "05:53",
                    "dzuhur": "11:45",
                    "ashar": "15:09",
                    "maghrib": "17:58",
                    "isya": "19:13"
                }
            }
        }"#;

        let c1 = parse_myquran_month_json(
            myquran,
            "1225",
            "KOTA DEPOK",
            2026,
            11,
            "2026-11-29 09:00:00",
        )
        .unwrap();
        let c2 = parse_sihat_month_json(
            sihat,
            "1225",
            "KOTA DEPOK",
            "JAWA BARAT",
            2026,
            11,
            "2026-11-29 09:00:00",
        )
        .unwrap();

        assert_eq!(c1.source, SOURCE_MYQURAN);
        assert_eq!(c2.source, SOURCE_SIHAT);
        assert_eq!(c1.days, c2.days);
        assert!(c1.matches_month("1225", 2026, 11));
        assert!(!c1.matches_month("1301", 2026, 11));
        assert!(!c1.matches_city("1301"));

        let d = NaiveDate::from_ymd_opt(2026, 11, 29).unwrap();
        let day = c1.for_date(d).unwrap();
        assert_eq!(day.imsak, "03:56");
        assert_eq!(day.subuh, "04:06");
        assert_eq!(day.dzuhur, "11:45");
        assert_eq!(day.isya, "19:13");
    }

    #[test]
    fn url_encode_escapes_sihat_token_symbols() {
        assert_eq!(url_encode("ab+c/d=e f"), "ab%2Bc%2Fd%3De%20f");
        assert_eq!(url_encode("1301"), "1301");
    }

    #[test]
    fn sihat_kabko_matching_ignores_punctuation_and_case() {
        let items = vec![
            SihatItem {
                id: "tok1".to_string(),
                name: "KAB. BOGOR".to_string(),
            },
            SihatItem {
                id: "tok2".to_string(),
                name: "KOTA DEPOK".to_string(),
            },
        ];
        assert_eq!(
            find_matching_sihat_kabko(&items, "kota depok").unwrap().id,
            "tok2"
        );
        assert_eq!(
            find_matching_sihat_kabko(&items, "KAB BOGOR").unwrap().id,
            "tok1"
        );
    }

    #[test]
    fn next_prayer_finds_upcoming_today_and_tomorrow_subuh() {
        let cache = PrayerCache {
            city_id: "1301".to_string(),
            city_name: "KOTA JAKARTA".to_string(),
            region: "DKI JAKARTA".to_string(),
            year: 2026,
            month: 11,
            source: SOURCE_MYQURAN.to_string(),
            fetched_at: "2026-11-29 09:00:00".to_string(),
            days: vec![
                PrayerTimes {
                    date: "2026-11-29".to_string(),
                    tanggal: "Minggu, 29/11/2026".to_string(),
                    imsak: "03:56".to_string(),
                    subuh: "04:06".to_string(),
                    terbit: "05:24".to_string(),
                    dhuha: "05:53".to_string(),
                    dzuhur: "11:45".to_string(),
                    ashar: "15:09".to_string(),
                    maghrib: "17:58".to_string(),
                    isya: "19:13".to_string(),
                },
                PrayerTimes {
                    date: "2026-11-30".to_string(),
                    tanggal: "Senin, 30/11/2026".to_string(),
                    imsak: "03:56".to_string(),
                    subuh: "04:07".to_string(),
                    terbit: "05:24".to_string(),
                    dhuha: "05:53".to_string(),
                    dzuhur: "11:45".to_string(),
                    ashar: "15:09".to_string(),
                    maghrib: "17:58".to_string(),
                    isya: "19:13".to_string(),
                },
            ],
        };

        let morning = Local
            .from_local_datetime(
                &NaiveDate::from_ymd_opt(2026, 11, 29)
                    .unwrap()
                    .and_hms_opt(9, 0, 0)
                    .unwrap(),
            )
            .single()
            .unwrap();
        let next1 = cache.next_prayer(morning).unwrap();
        assert_eq!(next1.name, PrayerName::Dzuhur);
        assert_eq!(next1.time_str, "11:45");

        let late_night = Local
            .from_local_datetime(
                &NaiveDate::from_ymd_opt(2026, 11, 29)
                    .unwrap()
                    .and_hms_opt(21, 0, 0)
                    .unwrap(),
            )
            .single()
            .unwrap();
        let next2 = cache.next_prayer(late_night).unwrap();
        assert_eq!(next2.name, PrayerName::Subuh);
        assert_eq!(next2.time_str, "04:07");
    }

    #[test]
    fn due_adzan_fires_once_respects_toggles_and_is_independent_of_school_bells() {
        let cache = PrayerCache {
            city_id: "1225".to_string(),
            city_name: "KOTA DEPOK".to_string(),
            region: "JAWA BARAT".to_string(),
            year: 2026,
            month: 11,
            source: SOURCE_MYQURAN.to_string(),
            fetched_at: "2026-11-29 09:00:00".to_string(),
            days: vec![PrayerTimes {
                date: "2026-11-29".to_string(),
                tanggal: "Minggu, 29/11/2026".to_string(),
                imsak: "03:56".to_string(),
                subuh: "04:06".to_string(),
                terbit: "05:24".to_string(),
                dhuha: "05:53".to_string(),
                dzuhur: "11:45".to_string(),
                ashar: "15:09".to_string(),
                maghrib: "17:58".to_string(),
                isya: "19:13".to_string(),
            }],
        };

        let mut cfg = PrayerConfig {
            city_id: "1225".to_string(),
            city_name: "KOTA DEPOK".to_string(),
            adzan_enabled: true,
            per_prayer: PerPrayerAdzan::default(),
            adzan_sound: String::new(),
            adzan_subuh_sound: String::new(),
            adzan_volume: 1.0,
        };
        let dt = |h, m, s| {
            Local
                .from_local_datetime(
                    &NaiveDate::from_ymd_opt(2026, 11, 29)
                        .unwrap()
                        .and_hms_opt(h, m, s)
                        .unwrap(),
                )
                .single()
                .unwrap()
        };

        let mut triggered = HashSet::new();
        // 1 detik sebelum Dzuhur (11:44:59) -> belum jatuh tempo
        assert!(due_adzan_prayers(dt(11, 44, 59), &cache, &cfg, &triggered, 10).is_empty());

        // Tepat 11:45:00 -> Dzuhur jatuh tempo 1x
        let due1 = due_adzan_prayers(dt(11, 45, 0), &cache, &cfg, &triggered, 10);
        assert_eq!(due1.len(), 1);
        assert_eq!(due1[0].0, PrayerName::Dzuhur);
        assert_eq!(due1[0].1, "11:45");
        triggered.insert(due1[0].2.clone());

        // 3 detik kemudian (11:45:03) -> anti-bunyi-ganda mencegah bunyi kedua
        assert!(due_adzan_prayers(dt(11, 45, 3), &cache, &cfg, &triggered, 10).is_empty());

        // Bel sekolah terdekat (11:59) tetap independen di scheduler::is_due
        assert!(scheduler::is_due(dt(11, 59, 0), dt(11, 59, 0), 10));

        // Matikan Ashar saja -> Ashar tidak bunyi, Maghrib tetap bunyi
        cfg.per_prayer.ashar = false;
        assert!(due_adzan_prayers(dt(15, 9, 0), &cache, &cfg, &triggered, 10).is_empty());
        let due_maghrib = due_adzan_prayers(dt(17, 58, 2), &cache, &cfg, &triggered, 10);
        assert_eq!(due_maghrib.len(), 1);
        assert_eq!(due_maghrib[0].0, PrayerName::Maghrib);

        // Matikan global adzan_enabled -> Isya tidak bunyi
        cfg.adzan_enabled = false;
        assert!(due_adzan_prayers(dt(19, 13, 0), &cache, &cfg, &triggered, 10).is_empty());

        // Kota config berbeda dari cache -> tidak bunyi jadwal kota lama
        cfg.adzan_enabled = true;
        cfg.city_id = "1301".to_string();
        assert!(due_adzan_prayers(dt(19, 13, 0), &cache, &cfg, &triggered, 10).is_empty());
    }

    #[test]
    fn city_filter_matches_name_and_id_case_insensitively() {
        let cities = vec![
            PrayerCity {
                id: "1301".to_string(),
                lokasi: "KOTA JAKARTA".to_string(),
            },
            PrayerCity {
                id: "1225".to_string(),
                lokasi: "KOTA DEPOK".to_string(),
            },
            PrayerCity {
                id: "1219".to_string(),
                lokasi: "KOTA BANDUNG".to_string(),
            },
        ];
        assert_eq!(filter_cities(&cities, "").len(), 3);
        assert_eq!(filter_cities(&cities, "depok")[0].id, "1225");
        assert_eq!(filter_cities(&cities, "1301")[0].lokasi, "KOTA JAKARTA");
        assert!(filter_cities(&cities, "surabaya").is_empty());
    }

    #[test]
    fn daily_verses_rotate_deterministically_and_handle_negative_offset() {
        let d1 = NaiveDate::from_ymd_opt(2026, 11, 29).unwrap();
        let d2 = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        let v1 = daily_verse_for(d1, 0);
        let v2 = daily_verse_for(d2, 0);
        assert!(!v1.reference.is_empty() && !v1.text.is_empty());
        assert_ne!(v1.reference, v2.reference);
        assert_eq!(daily_verse_for(d1, 1).reference, v2.reference);
        assert_eq!(daily_verse_for(d2, -1).reference, v1.reference);
    }

    #[test]
    fn parses_myquran_random_ayat_json_and_roundtrips_cache() {
        let sample = r#"{
            "status": true,
            "data": {
                "info": {
                    "surat": {
                        "id": 80,
                        "nama": { "ar": "عبس", "id": "'Abasa" }
                    }
                },
                "ayat": {
                    "arab": "ثُمَّ اِذَا شَاۤءَ اَنْشَرَهٗۗ",
                    "ayah": "22",
                    "surah": "80",
                    "latin": "Summa iza sya'a ansyarah(u).",
                    "text": "Kemudian, jika menghendaki, Dia membangkitkannya kembali."
                }
            }
        }"#;
        let today = NaiveDate::from_ymd_opt(2026, 11, 29).unwrap();
        let parsed =
            parse_myquran_random_ayat_json(sample, today, "2026-11-29 09:50:00").unwrap();
        assert_eq!(parsed.reference, "QS. 'Abasa [80]: 22");
        assert!(!parsed.arab.is_empty());
        assert_eq!(parsed.latin, "Summa iza sya'a ansyarah(u).");
        assert_eq!(
            parsed.text,
            "Kemudian, jika menghendaki, Dia membangkitkannya kembali."
        );
        assert!(parsed.is_for_date(today));
        assert!(!parsed.is_for_date(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap()));

        let dir = std::env::temp_dir().join(format!("bel_daily_verse_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("daily_verse.json");
        parsed.save_to(&path).unwrap();
        assert_eq!(CachedDailyVerse::load_from(&path).unwrap(), parsed);
        let _ = fs::remove_dir_all(&dir);

        // Pastikan diakritik transliterasi Arab-Latin dibersihkan agar tidak muncul kotak kosong
        assert_eq!(
            sanitize_latin_for_ui("Wa iż qālullāhumma huwal-ḥaqqa fa amṭir ḥijāratam"),
            "Wa iz qalullahumma huwal-haqqa fa amtir hijaratam"
        );
    }

    #[test]
    #[ignore = "butuh koneksi internet live ke MyQuran & Kemenag SIHAT"]
    fn live_fetch_jakarta_depok_and_sihat_fallback_match_spec() {
        // 1) Daftar kota MyQuran mengandung 1301 (KOTA JAKARTA) dan 1225 (KOTA DEPOK)
        let cities = fetch_all_cities().expect("fetch_all_cities gagal");
        assert!(cities
            .iter()
            .any(|c| c.id == "1301" && c.lokasi.eq_ignore_ascii_case("KOTA JAKARTA")));
        assert!(cities
            .iter()
            .any(|c| c.id == "1225" && c.lokasi.eq_ignore_ascii_case("KOTA DEPOK")));

        // 2) Fetch MyQuran default Jakarta 2026-11
        let jkt = fetch_month_with_fallback("1301", "KOTA JAKARTA", None, 2026, 11)
            .expect("fetch Jakarta gagal");
        assert_eq!(jkt.cache.source, SOURCE_MYQURAN);
        assert_eq!(jkt.cache.city_id, "1301");
        assert_eq!(jkt.cache.days.len(), 30);

        // 3) Fetch MyQuran Depok 2026-11 dan verifikasi tanggal 29 Nov 2026 sesuai §2.3
        let dpk = fetch_month_with_fallback("1225", "KOTA DEPOK", None, 2026, 11)
            .expect("fetch Depok gagal");
        assert_eq!(dpk.cache.source, SOURCE_MYQURAN);
        let d29 = NaiveDate::from_ymd_opt(2026, 11, 29).unwrap();
        let day_myq = dpk.cache.for_date(d29).expect("2026-11-29 tidak ada");
        assert_eq!(day_myq.imsak, "03:56");
        assert_eq!(day_myq.subuh, "04:06");
        assert_eq!(day_myq.terbit, "05:24");
        assert_eq!(day_myq.dhuha, "05:53");
        assert_eq!(day_myq.dzuhur, "11:45");
        assert_eq!(day_myq.ashar, "15:09");
        assert_eq!(day_myq.maghrib, "17:58");
        assert_eq!(day_myq.isya, "19:13");

        // 4) Verifikasi cadangan Kemenag SIHAT (resolusi dinamis provinsi -> kabko -> jadwal)
        let agent = build_http_agent().expect("build_http_agent gagal");
        let sihat_dpk = fetch_month_sihat(
            &agent,
            "1225",
            "KOTA DEPOK",
            None,
            2026,
            11,
            "2026-11-29 09:00:00",
        )
        .expect("fallback SIHAT Depok gagal");
        assert_eq!(sihat_dpk.source, SOURCE_SIHAT);
        let day_sihat = sihat_dpk.for_date(d29).expect("SIHAT 2026-11-29 tidak ada");
        assert_eq!(day_sihat.imsak, day_myq.imsak);
        assert_eq!(day_sihat.subuh, day_myq.subuh);
        assert_eq!(day_sihat.terbit, day_myq.terbit);
        assert_eq!(day_sihat.dhuha, day_myq.dhuha);
        assert_eq!(day_sihat.dzuhur, day_myq.dzuhur);
        assert_eq!(day_sihat.ashar, day_myq.ashar);
        assert_eq!(day_sihat.maghrib, day_myq.maghrib);
        assert_eq!(day_sihat.isya, day_myq.isya);

        let sihat_jkt = fetch_month_sihat(
            &agent,
            "1301",
            "KOTA JAKARTA",
            None,
            2026,
            11,
            "2026-11-29 09:00:00",
        )
        .expect("fallback SIHAT Jakarta gagal");
        assert_eq!(sihat_jkt.source, SOURCE_SIHAT);
        assert_eq!(sihat_jkt.days.len(), 30);

        // 5) Verifikasi Ayat Hari Ini live dari MyQuran /v2/quran/ayat/acak
        let verse = fetch_random_verse(d29).expect("fetch_random_verse gagal");
        assert_eq!(verse.source, SOURCE_MYQURAN);
        assert!(verse.reference.starts_with("QS."));
        assert!(!verse.text.is_empty());
    }
}
