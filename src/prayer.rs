// Rustamic (Dynamic Rust) — Hypoo fork
// Copyright (C) 2026 AndrewNg (AndrewQng) <https://github.com/AndrewQng/DynamicRust>
// SPDX-License-Identifier: GPL-3.0-only
//
//! Prayer times for Cairo, Egypt + multi-offset pre-prayer alerts.
//!
//! Calculation is 100% offline (no network, no API key): NOAA solar-position
//! algorithm (equation of time + solar declination, iterated per event)
//! for fixed Cairo coordinates (30.0444°N, 31.2357°E), using the Egyptian
//! General Authority of Survey conventions — the same method Aladhan
//! exposes as method 5:
//!   Fajr  19.5° below horizon, Isha 17.5° below horizon,
//!   sunrise/sunset depression 0.833°, Asr with the standard shadow factor.
//! Verified against Aladhan method-5 Cairo timings within 1 minute
//! (2026-12-25 winter and 2026-07-15 summer DST reference days).
//!
//! Egypt timezone Africa/Cairo: UTC+2 standard, UTC+3 daylight saving
//! from the last Friday of April to the last Friday of October
//! (in effect since 2023; years before 2023 are treated as UTC+2).

use std::collections::HashSet;

pub const CAIRO_LAT: f64 = 30.0444;
pub const CAIRO_LNG: f64 = 31.2357;

/// Default pre-prayer alert offsets (minutes before each prayer).
/// The user can enable several at once (e.g. 15 and 5 minutes before)
/// and can set any custom values in `prayerAlertOffsets` in config.json.
pub const DEFAULT_ALERT_OFFSETS: [i32; 2] = [15, 5];

/// Offset chips offered in the Widgets panel (minutes before the prayer;
/// 0 = exactly at prayer time).
pub const ALERT_OFFSET_CHIPS: [i32; 6] = [0, 5, 10, 15, 30, 60];

/// Alerts still fire if the app wakes up within this many seconds after
/// the target instant (e.g. after sleep/suspend), instead of being lost.
pub const ALERT_GRACE_SECS: i64 = 300;

const FAJR_ZENITH_DEG: f64 = 90.0 + 19.5;
const ISHA_ZENITH_DEG: f64 = 90.0 + 17.5;
const SUN_ZENITH_DEG: f64 = 90.0 + 0.833;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PrayerDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalDateTime {
    pub date: PrayerDate,
    /// Seconds since local midnight (0..86400).
    pub secs_of_day: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrayerKind {
    Fajr,
    Sunrise,
    Dhuhr,
    Asr,
    Maghrib,
    Isha,
}

impl PrayerKind {
    pub const ALL: [PrayerKind; 6] = [
        PrayerKind::Fajr,
        PrayerKind::Sunrise,
        PrayerKind::Dhuhr,
        PrayerKind::Asr,
        PrayerKind::Maghrib,
        PrayerKind::Isha,
    ];

    /// Prayers that carry alerts (sunrise/shurouq is not a prayer itself).
    pub fn is_alertable(self) -> bool {
        !matches!(self, PrayerKind::Sunrise)
    }

    pub fn name_ar(self) -> &'static str {
        match self {
            PrayerKind::Fajr => "الفجر",
            PrayerKind::Sunrise => "الشروق",
            PrayerKind::Dhuhr => "الظهر",
            PrayerKind::Asr => "العصر",
            PrayerKind::Maghrib => "المغرب",
            PrayerKind::Isha => "العشاء",
        }
    }

    pub fn name_en(self) -> &'static str {
        match self {
            PrayerKind::Fajr => "Fajr",
            PrayerKind::Sunrise => "Sunrise",
            PrayerKind::Dhuhr => "Dhuhr",
            PrayerKind::Asr => "Asr",
            PrayerKind::Maghrib => "Maghrib",
            PrayerKind::Isha => "Isha",
        }
    }
}

/// One day of Cairo prayer times, as minutes since local midnight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrayerTimes {
    pub fajr: u32,
    pub sunrise: u32,
    pub dhuhr: u32,
    pub asr: u32,
    pub maghrib: u32,
    pub isha: u32,
}

impl PrayerTimes {
    pub fn at(&self, kind: PrayerKind) -> u32 {
        match kind {
            PrayerKind::Fajr => self.fajr,
            PrayerKind::Sunrise => self.sunrise,
            PrayerKind::Dhuhr => self.dhuhr,
            PrayerKind::Asr => self.asr,
            PrayerKind::Maghrib => self.maghrib,
            PrayerKind::Isha => self.isha,
        }
    }
}

// ---------------------------------------------------------------------
// Calendar helpers (Howard Hinnant's civil calendar algorithms)
// ---------------------------------------------------------------------

/// Days since 1970-01-01 for a civil date.
pub fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year } as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400; // [0, 399]
    let mp = if month > 2 {
        month as i64 - 3
    } else {
        month as i64 + 9
    }; // [0,11]
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn civil_from_days(days: i64) -> PrayerDate {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; // [0, 399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32; // [1,31]
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32; // [1,12]
    PrayerDate {
        year: (if month <= 2 { y + 1 } else { y }) as i32,
        month,
        day,
    }
}

pub fn add_days(date: PrayerDate, delta: i64) -> PrayerDate {
    civil_from_days(days_from_civil(date.year, date.month, date.day) + delta)
}

pub fn abs_secs(date: PrayerDate, secs_of_day: i64) -> i64 {
    days_from_civil(date.year, date.month, date.day) * 86_400 + secs_of_day
}

/// 0 = Monday .. 6 = Sunday (1970-01-01 was a Thursday).
fn weekday_mon0(date: PrayerDate) -> i64 {
    let days = days_from_civil(date.year, date.month, date.day);
    (days.rem_euclid(7) + 3) % 7
}

fn last_weekday_of_month(year: i32, month: u32, weekday_mon0_target: i64) -> PrayerDate {
    // Last day of month = first day of next month minus one day.
    let (ny, nm) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let last = add_days(PrayerDate { year: ny, month: nm, day: 1 }, -1);
    let diff = (weekday_mon0(last) - weekday_mon0_target).rem_euclid(7);
    add_days(last, -diff)
}

/// Africa/Cairo UTC offset in hours for a date: +3 during DST
/// (last Friday of April .. last Friday of October, since 2023), else +2.
pub fn cairo_utc_offset_hours(date: PrayerDate) -> i32 {
    if date.year < 2023 {
        return 2;
    }
    let dst_start = last_weekday_of_month(date.year, 4, 4); // Friday
    let dst_end = last_weekday_of_month(date.year, 10, 4); // Friday (exclusive)
    let d = days_from_civil(date.year, date.month, date.day);
    let s = days_from_civil(dst_start.year, dst_start.month, dst_start.day);
    let e = days_from_civil(dst_end.year, dst_end.month, dst_end.day);
    if d >= s && d < e {
        3
    } else {
        2
    }
}

// ---------------------------------------------------------------------
// Solar calculation (NOAA)
// ---------------------------------------------------------------------

fn day_of_year(date: PrayerDate) -> (f64, f64) {
    let leap = (date.year % 4 == 0 && date.year % 100 != 0) || date.year % 400 == 0;
    let days_in_month = [
        31,
        if leap { 29 } else { 28 },
        31, 30, 31, 30, 31, 31, 30, 31, 30, 31,
    ];
    let mut n = date.day as f64;
    for &dim in days_in_month.iter().take((date.month.saturating_sub(1)) as usize) {
        n += dim as f64;
    }
    (n, if leap { 366.0 } else { 365.0 })
}

/// Equation of time (minutes) and solar declination (radians) at a local hour.
fn sun_position(date: PrayerDate, local_hour: f64) -> (f64, f64) {
    let (n, year_days) = day_of_year(date);
    let gamma = 2.0 * std::f64::consts::PI / year_days * (n - 1.0 + (local_hour - 12.0) / 24.0);
    let eq_time = 229.18
        * (0.000075 + 0.001868 * gamma.cos() - 0.032077 * gamma.sin()
            - 0.014615 * (2.0 * gamma).cos()
            - 0.040849 * (2.0 * gamma).sin());
    let decl = 0.006918 - 0.399912 * gamma.cos() + 0.070257 * gamma.sin()
        - 0.006758 * (2.0 * gamma).cos()
        + 0.000907 * (2.0 * gamma).sin()
        - 0.002697 * (3.0 * gamma).cos()
        + 0.00148 * (3.0 * gamma).sin();
    (eq_time, decl)
}

/// Hour angle (degrees) achieving solar zenith `zenith_deg` at lat/decl.
fn hour_angle_deg(lat_rad: f64, decl: f64, zenith_deg: f64) -> f64 {
    let cos_h = (zenith_deg.to_radians().cos() / (lat_rad.cos() * decl.cos()))
        - lat_rad.tan() * decl.tan();
    cos_h.clamp(-1.0, 1.0).acos().to_degrees()
}

/// Cairo prayer times for `date`, as minutes since local (Africa/Cairo) midnight.
pub fn prayer_times(date: PrayerDate) -> PrayerTimes {
    let lat = CAIRO_LAT.to_radians();
    let tz = cairo_utc_offset_hours(date) as f64;

    // Approximate hours used to evaluate the sun position; 3 fixed-point
    // iterations converge to well under a minute.
    let mut approx = [5.0_f64, 6.5, 12.0, 15.0, 18.0, 19.0]; // Fajr..Isha index order below
    // Index mapping: 0 Fajr, 1 Sunrise, 2 Dhuhr, 3 Asr, 4 Maghrib, 5 Isha
    let mut mins = [0.0_f64; 6];
    for _ in 0..3 {
        let solar_noon = |hour: f64| -> (f64, f64) {
            let (eq_time, decl) = sun_position(date, hour);
            (720.0 - eq_time - 4.0 * CAIRO_LNG + 60.0 * tz, decl)
        };
        let (noon_f, decl_f) = solar_noon(approx[0]);
        mins[0] = noon_f - 4.0 * hour_angle_deg(lat, decl_f, FAJR_ZENITH_DEG);
        let (noon_s, decl_s) = solar_noon(approx[1]);
        mins[1] = noon_s - 4.0 * hour_angle_deg(lat, decl_s, SUN_ZENITH_DEG);
        let (noon_d, _) = solar_noon(approx[2]);
        mins[2] = noon_d;
        let (noon_a, decl_a) = solar_noon(approx[3]);
        // Asr (standard/shafi'i, shadow factor 1): sun altitude whose shadow
        // equals the object's height plus its noon shadow.
        let alt_deg = (1.0f64 / (1.0 + (lat - decl_a).tan())).atan().to_degrees();
        let cos_h = ((alt_deg.to_radians().sin() - lat.sin() * decl_a.sin())
            / (lat.cos() * decl_a.cos()))
        .clamp(-1.0, 1.0);
        mins[3] = noon_a + 4.0 * cos_h.acos().to_degrees();
        let (noon_m, decl_m) = solar_noon(approx[4]);
        mins[4] = noon_m + 4.0 * hour_angle_deg(lat, decl_m, SUN_ZENITH_DEG);
        let (noon_i, decl_i) = solar_noon(approx[5]);
        mins[5] = noon_i + 4.0 * hour_angle_deg(lat, decl_i, ISHA_ZENITH_DEG);
        for (approx_h, mins_v) in approx.iter_mut().zip(mins.iter()) {
            *approx_h = mins_v / 60.0;
        }
    }
    let to_mins = |v: f64| -> u32 { v.round().clamp(0.0, 1439.0) as u32 };
    PrayerTimes {
        fajr: to_mins(mins[0]),
        sunrise: to_mins(mins[1]),
        dhuhr: to_mins(mins[2]),
        asr: to_mins(mins[3]),
        maghrib: to_mins(mins[4]),
        isha: to_mins(mins[5]),
    }
}

// ---------------------------------------------------------------------
// Local wall clock
// ---------------------------------------------------------------------

pub fn now_local() -> LocalDateTime {
    #[cfg(target_os = "windows")]
    unsafe {
        let st = windows::Win32::System::SystemInformation::GetLocalTime();
        LocalDateTime {
            date: PrayerDate {
                year: st.wYear as i32,
                month: (st.wMonth as u32).clamp(1, 12),
                day: (st.wDay as u32).clamp(1, 31),
            },
            secs_of_day: (st.wHour as u32 * 3600 + st.wMinute as u32 * 60 + st.wSecond as u32)
                .min(86399),
        }
    }
    #[cfg(not(target_os = "windows"))]
    unsafe {
        let mut t: libc::time_t = 0;
        libc::time(&mut t);
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        LocalDateTime {
            date: PrayerDate {
                year: tm.tm_year + 1900,
                month: (tm.tm_mon + 1).clamp(1, 12) as u32,
                day: tm.tm_mday.clamp(1, 31) as u32,
            },
            secs_of_day: ((tm.tm_hour.max(0) as u32) * 3600
                + (tm.tm_min.max(0) as u32) * 60
                + (tm.tm_sec.max(0) as u32))
                .min(86399),
        }
    }
}

// ---------------------------------------------------------------------
// Alerts
// ---------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlertEvent {
    pub prayer: PrayerKind,
    pub date: PrayerDate,
    /// Whole minutes before the prayer (0 = at prayer time/adhan).
    pub offset_mins: i32,
    /// Prayer time, minutes since local midnight.
    pub prayer_mins: u32,
}

/// Clamp to 0..=720, drop duplicates, sort descending. Display/order in the
/// UI chips follows `ALERT_OFFSET_CHIPS`; storage order does not matter.
pub fn normalize_offsets(raw: &[i32]) -> Vec<i32> {
    let mut out: Vec<i32> = raw.iter().copied().map(|v| v.clamp(0, 720)).collect();
    out.sort_unstable_by(|a, b| b.cmp(a));
    out.dedup();
    out
}

fn fired_key(date: PrayerDate, prayer: PrayerKind, offset_mins: i32) -> String {
    format!(
        "{:04}-{:02}-{:02}|{}|{}",
        date.year,
        date.month,
        date.day,
        prayer.name_en(),
        offset_mins
    )
}

/// All alert instants (absolute seconds) for prayers around `base_date`.
fn alert_targets(
    date: PrayerDate,
    offsets: &[i32],
    out: &mut Vec<(i64, PrayerKind, PrayerDate, i32, u32)>,
) {
    let times = prayer_times(date);
    for kind in PrayerKind::ALL {
        if !kind.is_alertable() {
            continue;
        }
        let prayer_abs = abs_secs(date, times.at(kind) as i64 * 60);
        for &off in offsets {
            out.push((prayer_abs - off as i64 * 60, kind, date, off, times.at(kind)));
        }
    }
}

/// Fire any alerts whose instant has been reached (within the grace window)
/// and that have not fired yet for this date/prayer/offset combination.
/// A given offset fires at most once — several offsets can therefore be
/// enabled simultaneously (e.g. 15 min before AND 5 min before AND at time).
pub fn collect_due_alerts(
    now: &LocalDateTime,
    offsets: &[i32],
    fired: &mut HashSet<String>,
) -> Vec<AlertEvent> {
    let offsets = normalize_offsets(offsets);
    if offsets.is_empty() {
        return Vec::new();
    }
    let now_abs = abs_secs(now.date, now.secs_of_day as i64);

    // Prune keys of days that can no longer produce alerts.
    let keep_prefixes: Vec<String> = (-1..=1)
        .map(|d| {
            let date = add_days(now.date, d);
            format!("{:04}-{:02}-{:02}|", date.year, date.month, date.day)
        })
        .collect();
    fired.retain(|k| keep_prefixes.iter().any(|p| k.starts_with(p)));

    let mut targets = Vec::new();
    for delta in -1..=1 {
        alert_targets(add_days(now.date, delta), &offsets, &mut targets);
    }
    let mut events = Vec::new();
    for (target, kind, date, off, prayer_mins) in targets {
        if now_abs >= target && now_abs < target + ALERT_GRACE_SECS {
            let key = fired_key(date, kind, off);
            if fired.insert(key) {
                events.push(AlertEvent {
                    prayer: kind,
                    date,
                    offset_mins: off,
                    prayer_mins,
                });
            }
        }
    }
    events.sort_by_key(|e| e.offset_mins);
    events
}

/// Seconds from `now` until the next alert instant (0 if one is due now),
/// for scheduling a zero-CPU kernel wakeup in the main loop.
pub fn secs_until_next_alert(now: &LocalDateTime, offsets: &[i32]) -> Option<u64> {
    let offsets = normalize_offsets(offsets);
    if offsets.is_empty() {
        return None;
    }
    let now_abs = abs_secs(now.date, now.secs_of_day as i64);
    let mut targets = Vec::new();
    for delta in -1..=2 {
        alert_targets(add_days(now.date, delta), &offsets, &mut targets);
    }
    let mut best: Option<i64> = None;
    for (target, ..) in targets {
        // Strictly future instants only: instants already due (within grace)
        // are fired by `collect_due_alerts` first, so tick never busy-loops.
        if target > now_abs {
            let cand = (target - now_abs).max(0);
            best = Some(match best {
                Some(b) => b.min(cand),
                None => cand,
            });
        }
    }
    best.map(|s| s as u64)
}

/// The next prayer (excluding sunrise) at or after `now`, scanning today
/// and tomorrow. Returns (kind, date, prayer minutes-of-day).
pub fn next_prayer(now: &LocalDateTime) -> (PrayerKind, PrayerDate, u32) {
    let now_abs = abs_secs(now.date, now.secs_of_day as i64);
    let mut best: Option<(i64, PrayerKind, PrayerDate, u32)> = None;
    for delta in 0..=1 {
        let date = add_days(now.date, delta);
        let times = prayer_times(date);
        for kind in PrayerKind::ALL {
            if !kind.is_alertable() {
                continue;
            }
            let at = abs_secs(date, times.at(kind) as i64 * 60);
            if at >= now_abs && best.map(|(b, ..)| at < b).unwrap_or(true) {
                best = Some((at, kind, date, times.at(kind)));
            }
        }
    }
    let (_, kind, date, mins) = best.expect("tomorrow always has prayers");
    (kind, date, mins)
}

// ---------------------------------------------------------------------
// Formatting
// ---------------------------------------------------------------------

/// "5:16" (24h) or "5:16 ص" / "5:16 م" (12h Arabic صباحاً/مساءً).
pub fn fmt_time(mins_of_day: u32, h24: bool) -> String {
    let h = mins_of_day / 60;
    let m = mins_of_day % 60;
    if h24 {
        format!("{h:02}:{m:02}")
    } else {
        let suffix = if h < 12 { "ص" } else { "م" };
        let h12 = match h % 12 {
            0 => 12,
            v => v,
        };
        format!("{h12}:{m:02} {suffix}")
    }
}

/// "2:04:09" countdown for a duration in seconds.
pub fn fmt_countdown(total_secs: u64) -> String {
    let h = total_secs / 3600;
    let m = (total_secs % 3600) / 60;
    let s = total_secs % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

/// Arabic alert title for an event.
pub fn alert_title(event: &AlertEvent) -> String {
    if event.offset_mins <= 0 {
        format!("حان الآن وقت صلاة {}", event.prayer.name_ar())
    } else if event.offset_mins == 60 {
        format!("بعد ساعة: صلاة {}", event.prayer.name_ar())
    } else {
        format!(
            "تبقّى {} دقيقة على صلاة {}",
            event.offset_mins,
            event.prayer.name_ar()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(year: i32, month: u32, day: u32) -> PrayerDate {
        PrayerDate { year, month, day }
    }

    fn hm(s: &str) -> u32 {
        let (h, m) = s.split_once(':').unwrap();
        h.parse::<u32>().unwrap() * 60 + m.parse::<u32>().unwrap()
    }

    fn close(actual: u32, reference: &str) -> bool {
        actual.abs_diff(hm(reference)) <= 2
    }

    #[test]
    fn cairo_winter_matches_aladhan_method5() {
        // Aladhan timingsByCity Cairo 2026-12-25, method 5 (Egyptian General Authority of Survey)
        let t = prayer_times(d(2026, 12, 25));
        assert!(close(t.fajr, "05:16"), "fajr {} vs 05:16", fmt_time(t.fajr, true));
        assert!(close(t.sunrise, "06:49"), "sunrise {}", fmt_time(t.sunrise, true));
        assert!(close(t.dhuhr, "11:55"), "dhuhr {}", fmt_time(t.dhuhr, true));
        assert!(close(t.asr, "14:43"), "asr {}", fmt_time(t.asr, true));
        assert!(close(t.maghrib, "17:02"), "maghrib {}", fmt_time(t.maghrib, true));
        assert!(close(t.isha, "18:25"), "isha {}", fmt_time(t.isha, true));
    }

    #[test]
    fn cairo_summer_dst_matches_aladhan_method5() {
        // Aladhan timingsByCity Cairo 2026-07-15 (UTC+3 DST), method 5
        let t = prayer_times(d(2026, 7, 15));
        assert!(close(t.fajr, "04:21"), "fajr {}", fmt_time(t.fajr, true));
        assert!(close(t.sunrise, "06:04"), "sunrise {}", fmt_time(t.sunrise, true));
        assert!(close(t.dhuhr, "13:01"), "dhuhr {}", fmt_time(t.dhuhr, true));
        assert!(close(t.asr, "16:38"), "asr {}", fmt_time(t.asr, true));
        assert!(close(t.maghrib, "19:58"), "maghrib {}", fmt_time(t.maghrib, true));
        assert!(close(t.isha, "21:29"), "isha {}", fmt_time(t.isha, true));
    }

    #[test]
    fn dst_boundaries_2026() {
        // Last Friday of April 2026 = Apr 24; last Friday of October 2026 = Oct 30.
        assert_eq!(cairo_utc_offset_hours(d(2026, 4, 23)), 2);
        assert_eq!(cairo_utc_offset_hours(d(2026, 4, 24)), 3);
        assert_eq!(cairo_utc_offset_hours(d(2026, 10, 29)), 3);
        assert_eq!(cairo_utc_offset_hours(d(2026, 10, 30)), 2);
        assert_eq!(cairo_utc_offset_hours(d(2026, 1, 15)), 2);
        assert_eq!(cairo_utc_offset_hours(d(2026, 7, 15)), 3);
    }

    #[test]
    fn civil_roundtrip_and_add_days() {
        for date in [d(2026, 12, 25), d(2024, 2, 29), d(2026, 1, 1), d(2026, 12, 31)] {
            let days = days_from_civil(date.year, date.month, date.day);
            assert_eq!(civil_from_days(days), date);
        }
        assert_eq!(add_days(d(2026, 12, 31), 1), d(2027, 1, 1));
        assert_eq!(add_days(d(2026, 1, 1), -1), d(2025, 12, 31));
        assert_eq!(add_days(d(2024, 2, 28), 1), d(2024, 2, 29));
    }

    #[test]
    fn multiple_offsets_each_fire_once() {
        let times = prayer_times(d(2026, 12, 25));
        let at = |mins_before_fajr: i32| LocalDateTime {
            date: d(2026, 12, 25),
            secs_of_day: (times.fajr as i64 * 60 - mins_before_fajr as i64 * 60) as u32,
        };
        let mut fired = HashSet::new();
        // 15 minutes before Fajr
        let ev = collect_due_alerts(&at(15), &[15, 5, 0], &mut fired);
        assert_eq!(ev.len(), 1);
        assert_eq!(ev[0].prayer, PrayerKind::Fajr);
        assert_eq!(ev[0].date, d(2026, 12, 25));
        assert_eq!(ev[0].offset_mins, 15);
        // Same instant again: must not fire twice.
        assert!(collect_due_alerts(&at(15), &[15, 5, 0], &mut fired).is_empty());
        // 5 minutes before Fajr: the second, independent alert.
        let ev = collect_due_alerts(&at(5), &[15, 5, 0], &mut fired);
        assert_eq!(ev.len(), 1);
        assert_eq!(ev[0].offset_mins, 5);
        // Exactly at prayer time (adhan).
        let ev = collect_due_alerts(&at(0), &[15, 5, 0], &mut fired);
        assert_eq!(ev.len(), 1);
        assert_eq!(ev[0].offset_mins, 0);
        assert!(alert_title(&ev[0]).contains("حان الآن"));
    }

    #[test]
    fn alert_title_mentions_remaining_minutes() {
        let t = alert_title(&AlertEvent {
            prayer: PrayerKind::Maghrib,
            date: d(2026, 12, 25),
            offset_mins: 15,
            prayer_mins: hm("17:02"),
        });
        assert!(t.contains("15") && t.contains("المغرب"), "{t}");
    }

    #[test]
    fn normalize_offsets_clamps_dedups_sorts() {
        assert_eq!(normalize_offsets(&[5, 15, 5, -3, 9999]), vec![720, 15, 5, 0]);
        assert!(normalize_offsets(&[]).is_empty());
    }

    #[test]
    fn secs_until_next_alert_skips_sunrise() {
        // Just after Fajr in Cairo: next alerts are for Dhuhr; sunrise never alerts.
        let times = prayer_times(d(2026, 12, 25));
        let now = LocalDateTime {
            date: d(2026, 12, 25),
            secs_of_day: times.fajr * 60 + 60,
        };
        let secs = secs_until_next_alert(&now, &[15]).unwrap();
        let expected = (times.dhuhr as i64 * 60 - 15 * 60) - (times.fajr as i64 * 60 + 60);
        assert_eq!(secs, expected as u64);
    }

    #[test]
    fn next_prayer_excludes_sunrise_and_rolls_to_tomorrow() {
        let times = prayer_times(d(2026, 12, 25));
        // After Fajr (but before sunrise): next prayer is Dhuhr, not sunrise.
        let now = LocalDateTime {
            date: d(2026, 12, 25),
            secs_of_day: times.fajr * 60 + 30,
        };
        let (kind, date, _) = next_prayer(&now);
        assert_eq!(kind, PrayerKind::Dhuhr);
        assert_eq!(date, d(2026, 12, 25));
        // After Isha: next is tomorrow's Fajr.
        let now = LocalDateTime {
            date: d(2026, 12, 25),
            secs_of_day: times.isha * 60 + 60,
        };
        let (kind, date, _) = next_prayer(&now);
        assert_eq!(kind, PrayerKind::Fajr);
        assert_eq!(date, d(2026, 12, 26));
    }

    #[test]
    fn times_are_ordered_through_the_day() {
        let t = prayer_times(d(2026, 6, 1));
        assert!(t.fajr < t.sunrise && t.sunrise < t.dhuhr && t.dhuhr < t.asr);
        assert!(t.asr < t.maghrib && t.maghrib < t.isha);
    }
}
