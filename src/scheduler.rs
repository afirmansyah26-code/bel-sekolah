//! Scheduler: hitung kapan bel (dan peringatannya) berikutnya bunyi.
//!
//! Aturan yang dikunci Andi:
//! - Bel utama bunyi persis di jam yang ditentukan.
//! - Peringatan 5 menit sebelum bel (bisa diubah per alarm, 0 = mati).
//! - Peringatan tidak pernah menggantikan bel utama.

use crate::schedule::Alarm;
use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, NaiveTime, TimeZone};

/// Waktu bel berikutnya untuk satu alarm, mulai dari `from` (inklusif +1 detik).
/// Mencari sampai 8 hari ke depan, supaya pola hari seperti "Senin saja" ketemu.
pub fn next_occurrence(alarm: &Alarm, from: DateTime<Local>) -> Option<DateTime<Local>> {
    let t: NaiveTime = alarm.time_parsed()?;
    let today = from.date_naive();
    for offset in 0..8 {
        let date: NaiveDate = today + Duration::days(offset);
        if !alarm.days.matches(date.weekday()) {
            continue;
        }
        let candidate = Local
            .from_local_datetime(&date.and_time(t))
            .single()?;
        if candidate > from {
            return Some(candidate);
        }
    }
    None
}

/// Waktu peringatan untuk satu kejadian bel. `None` kalau warning_minutes == 0.
pub fn warning_time(alarm: &Alarm, bell_time: DateTime<Local>) -> Option<DateTime<Local>> {
    if alarm.warning_minutes == 0 {
        None
    } else {
        Some(bell_time - Duration::minutes(alarm.warning_minutes as i64))
    }
}

/// Apakah `now` sudah melewati `target` tapi masih dalam jendela `window_secs`
/// detik setelahnya? Dipakai supaya bel tidak kelewat kalau UI sempat lag 1-2 detik,
/// tapi tidak bunyi dua kali.
pub fn is_due(now: DateTime<Local>, target: DateTime<Local>, window_secs: i64) -> bool {
    now >= target && now < target + Duration::seconds(window_secs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schedule::Days;

    fn mk_alarm(time: &str, days: Days, warning_minutes: u32) -> Alarm {
        Alarm {
            id: 1,
            time: time.to_string(),
            days,
            name: "TES".to_string(),
            sound: String::new(),
            volume: 1.0,
            warning_minutes,
            enabled: true,
        }
    }

    fn dt(y: i32, m: u32, d: u32, h: u32, min: u32, s: u32) -> DateTime<Local> {
        let nd = NaiveDate::from_ymd_opt(y, m, d).unwrap();
        let nt = NaiveTime::from_hms_opt(h, min, s).unwrap();
        Local.from_local_datetime(&nd.and_time(nt)).single().unwrap()
    }

    #[test]
    fn next_occurrence_everyday_weekdays_and_monday_only() {
        // Jumat 2026-11-27 18:00
        let fri_evening = dt(2026, 11, 27, 18, 0, 0);

        let everyday = mk_alarm("06:10", Days::Everyday, 0);
        assert_eq!(
            next_occurrence(&everyday, fri_evening).unwrap(),
            dt(2026, 11, 28, 6, 10, 0)
        );

        let weekdays = mk_alarm("07:30", Days::Weekdays, 5);
        assert_eq!(
            next_occurrence(&weekdays, fri_evening).unwrap(),
            dt(2026, 11, 30, 7, 30, 0) // lompat Sabtu & Minggu ke Senin
        );

        // Senin 2026-11-30 08:05 → Senin saja jam 08:00 harus lompat 7 hari ke 2026-12-07
        let mon_after = dt(2026, 11, 30, 8, 5, 0);
        let monday_only = mk_alarm("08:00", Days::Custom(vec![0]), 5);
        assert_eq!(
            next_occurrence(&monday_only, mon_after).unwrap(),
            dt(2026, 12, 7, 8, 0, 0)
        );
    }

    #[test]
    fn warning_time_respects_zero_and_positive_minutes() {
        let bell = dt(2026, 11, 30, 7, 30, 0);
        let a_on = mk_alarm("07:30", Days::Weekdays, 5);
        let a_off = mk_alarm("07:30", Days::Weekdays, 0);

        assert_eq!(warning_time(&a_on, bell), Some(dt(2026, 11, 30, 7, 25, 0)));
        assert_eq!(warning_time(&a_off, bell), None);
    }

    #[test]
    fn is_due_boundaries_ten_second_window() {
        let target = dt(2026, 11, 30, 7, 30, 0);
        assert!(!is_due(dt(2026, 11, 30, 7, 29, 59), target, 10));
        assert!(is_due(dt(2026, 11, 30, 7, 30, 0), target, 10));
        assert!(is_due(dt(2026, 11, 30, 7, 30, 9), target, 10));
        assert!(!is_due(dt(2026, 11, 30, 7, 30, 10), target, 10));
        assert!(!is_due(dt(2026, 11, 30, 7, 30, 11), target, 10));
    }
}
