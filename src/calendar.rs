use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan, ZonedDateTime};

use crate::error::{ChhankitekError, Result};
use crate::soriyatra::SoriyatraLerngSak;
use crate::types::{
    KhmerLunarDate, KhmerWeekday, LeapType, LunarDay, LunarMonth, RawLunarDate, Sak, Zodiac,
};

/// Default IANA timezone for Cambodian calendar calculations.
pub const PHNOM_PENH_TZ: &str = "Asia/Phnom_Penh";

/// Resolved Khmer New Year (Moha Songkran) date/time and astronomical details.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct KhmerNewYear {
    /// Exact Moha Songkran moment in `Asia/Phnom_Penh` time.
    pub moment: ZonedDateTime,
    /// Number of celebration days (3 or 4).
    pub days: u8,
    /// Underlying Soriyatra calculation.
    pub soriyatra: SoriyatraLerngSak,
}

/// Aharkun (អាហារគុណ) for a Buddhist Era year.
pub const fn aharkun(be_year: i32) -> i64 {
    ((be_year as i64 * 292_207) + 499).div_euclid(800) + 4
}

/// Aharkun modulus (`(BE * 292207 + 499) % 800`).
pub const fn aharkun_mod(be_year: i32) -> i64 {
    ((be_year as i64 * 292_207) + 499).rem_euclid(800)
}

/// Kromathupul (ក្រមធុបុល) for a Buddhist Era year.
pub const fn kromthupul(be_year: i32) -> i64 {
    800 - aharkun_mod(be_year)
}

/// Whether the Khmer solar year is a leap year (`kromthupul <= 207`).
pub const fn is_khmer_solar_leap(be_year: i32) -> bool {
    kromthupul(be_year) <= 207
}

/// Avoman (អាវមាន, `0..=691`) for a Buddhist Era year.
pub const fn avoman(be_year: i32) -> i64 {
    (11 * aharkun(be_year) + 25).rem_euclid(692)
}

/// Bodithey (បូតិថី, `0..=29`) for a Buddhist Era year.
pub const fn bodithey(be_year: i32) -> i64 {
    let ahk = aharkun(be_year);
    let avml = (11 * ahk + 25).div_euclid(692);
    (avml + ahk + 29).rem_euclid(30)
}

const fn bodithey_leap_raw(be_year: i32) -> u8 {
    let avm = avoman(be_year);
    let bod = bodithey(be_year);

    let mut bod_leap = bod >= 25 || bod <= 5;

    let avm_leap = if is_khmer_solar_leap(be_year) {
        avm <= 126
    } else if avm <= 137 {
        avoman(be_year + 1) != 0
    } else {
        false
    };

    if bod == 25 && bodithey(be_year + 1) == 5 {
        bod_leap = false;
    }

    if bod == 24 && bodithey(be_year + 1) == 6 {
        bod_leap = true;
    }

    match (bod_leap, avm_leap) {
        (true, true) => 3,
        (true, false) => 1,
        (false, true) => 2,
        (false, false) => 0,
    }
}

/// Leap classification of a Buddhist Era year after deferring simultaneous leap-day.
pub const fn leap_type(be_year: i32) -> LeapType {
    match bodithey_leap_raw(be_year) {
        3 | 1 => LeapType::LeapMonth,
        2 => LeapType::LeapDay,
        _ => {
            if bodithey_leap_raw(be_year - 1) == 3 {
                LeapType::LeapDay
            } else {
                LeapType::Regular
            }
        }
    }
}

/// Whether the Buddhist Era year has a leap month (Adhikameas, 384 days).
pub const fn is_khmer_leap_month(be_year: i32) -> bool {
    matches!(leap_type(be_year), LeapType::LeapMonth)
}

/// Whether the Buddhist Era year has a leap day (Chhantrea Thimeas, 355 days).
pub const fn is_khmer_leap_day(be_year: i32) -> bool {
    matches!(leap_type(be_year), LeapType::LeapDay)
}

/// Number of days in a Khmer lunar month for a given Buddhist Era year (`29` or `30`).
#[must_use]
pub const fn days_in_lunar_month(month: LunarMonth, be_year: i32) -> u8 {
    if matches!(month, LunarMonth::Jesth) && is_khmer_leap_day(be_year) {
        return 30;
    }

    if matches!(month, LunarMonth::Pathamasadh | LunarMonth::Tutiyasadh) {
        return 30;
    }

    if month.index().is_multiple_of(2) {
        29
    } else {
        30
    }
}

/// Total number of days in a Khmer lunar year (354, 355, or 384).
pub const fn days_in_khmer_year(be_year: i32) -> i64 {
    match leap_type(be_year) {
        LeapType::LeapMonth => 384,
        LeapType::LeapDay => 355,
        LeapType::Regular => 354,
    }
}

/// Approximate Buddhist Era year used during lunar epoch iteration.
pub fn maybe_be_year(date: Date) -> i32 {
    if date.month() <= 4 {
        date.year() as i32 + 543
    } else {
        date.year() as i32 + 544
    }
}

/// Convert a Gregorian year to Moha Sakaraj (`AD - 77`).
pub const fn moha_sakaraj_year(gregorian_year: i16) -> i32 {
    gregorian_year as i32 - 77
}

/// Resolve the raw lunar day (0-based) and lunar month for a Gregorian civil date.
pub fn find_lunar_date(target: Date) -> Result<RawLunarDate> {
    let mut epoch = Date::constant(1900, 1, 1);
    let mut month = LunarMonth::Puss;

    if target < epoch {
        loop {
            let days = days_in_khmer_year(maybe_be_year(epoch));
            epoch = epoch.checked_sub(days.days())?;
            if target >= epoch {
                break;
            }
        }
    } else {
        // Step forward by whole Khmer years while safely far from the target.
        loop {
            let next_epoch_year = epoch.checked_add(1.year())?;
            let days = days_in_khmer_year(maybe_be_year(next_epoch_year));
            let remaining = epoch.until(target)?.get_days() as i64;
            if remaining <= days {
                break;
            }
            epoch = epoch.checked_add(days.days())?;
        }
    }

    let mut days_between = epoch.until(target)?.get_days() as i64;

    loop {
        let days_in_month = i64::from(days_in_lunar_month(month, maybe_be_year(epoch)));
        if days_between < days_in_month {
            break;
        }

        epoch = epoch.checked_add(days_in_month.days())?;
        month = month.next(is_khmer_leap_month(maybe_be_year(epoch)));
        days_between -= days_in_month;
    }

    Ok(RawLunarDate {
        day: days_between as u8,
        month,
        gregorian: target,
    })
}

#[derive(Debug, Clone)]
struct YearAnchors {
    visakha: Date,
    new_year: KhmerNewYear,
}

fn year_anchor_cache() -> &'static RwLock<HashMap<i16, YearAnchors>> {
    static CACHE: OnceLock<RwLock<HashMap<i16, YearAnchors>>> = OnceLock::new();
    CACHE.get_or_init(|| RwLock::new(HashMap::new()))
}

fn year_anchors(gregorian_year: i16) -> Result<YearAnchors> {
    if let Ok(guard) = year_anchor_cache().read()
        && let Some(cached) = guard.get(&gregorian_year)
    {
        return Ok(cached.clone());
    }

    let anchors = YearAnchors {
        visakha: compute_visakha_bochea(gregorian_year)?,
        new_year: compute_khmer_new_year(gregorian_year)?,
    };

    if let Ok(mut guard) = year_anchor_cache().write() {
        guard.insert(gregorian_year, anchors.clone());
    }

    Ok(anchors)
}

/// Find Visakha Bochea day (15th waxing moon of ពិសាខ) for a Gregorian year.
pub fn visakha_bochea(gregorian_year: i16) -> Result<Date> {
    Ok(year_anchors(gregorian_year)?.visakha)
}

fn compute_visakha_bochea(gregorian_year: i16) -> Result<Date> {
    let mut date = Date::new(gregorian_year, 1, 1)?;
    let raw = find_lunar_date(date)?;
    let mut day = raw.day;
    let mut month = raw.month;
    let mut month_len = days_in_lunar_month(
        month,
        maybe_be_year(date.checked_sub(i64::from(day).days())?),
    );

    for _ in 0..366 {
        if month == LunarMonth::Pisak && day == 14 {
            return Ok(date);
        }

        date = date.tomorrow()?;
        day += 1;
        if day >= month_len {
            day = 0;
            month = month.next(is_khmer_leap_month(maybe_be_year(date)));
            month_len = days_in_lunar_month(month, maybe_be_year(date));
        }
    }

    Err(ChhankitekError::VisakhaBocheaNotFound {
        year: gregorian_year,
    })
}

/// Find Meak Bochea day (`១៥ កើត ខែមាឃ`) for a Gregorian year.
pub fn meak_bochea(gregorian_year: i16) -> Result<Date> {
    find_lunar_festival(gregorian_year, "Meak Bochea", |lunar| {
        lunar.lunar_month == LunarMonth::Meak && lunar.is_full_moon()
    })
}

/// Find Pchum Ben day (`១៥ រោច ខែភទ្របទ`) for a Gregorian year.
pub fn pchum_ben(gregorian_year: i16) -> Result<Date> {
    find_lunar_festival(gregorian_year, "Pchum Ben", |lunar| {
        lunar.lunar_month == LunarMonth::Phatrabot && lunar.is_new_moon()
    })
}

/// Find the three days of the Water Festival / Bon Om Touk (`១៤ កើត`, `១៥ កើត`, `១ រោច` of `ខែកត្តិក`).
pub fn water_festival(gregorian_year: i16) -> Result<[Date; 3]> {
    let day1 = find_lunar_festival(gregorian_year, "Water Festival", |lunar| {
        lunar.lunar_month == LunarMonth::Kadeuk
            && lunar.lunar_day.phase == crate::MoonPhase::Waxing
            && lunar.lunar_day.count == 14
    })?;
    let day2 = day1.tomorrow()?;
    let day3 = day2.tomorrow()?;

    Ok([day1, day2, day3])
}

/// Convert every day in a Gregorian month (`year`, `month` in `1..=12`) into [`KhmerLunarDate`]s.
pub fn month_dates(year: i16, month: i8) -> Result<Vec<(Date, KhmerLunarDate)>> {
    let first = Date::new(year, month, 1)?;
    let count = first.days_in_month() as usize;

    to_khmer_lunar_dates(first, count)
}

fn find_lunar_festival(
    gregorian_year: i16,
    festival: &'static str,
    predicate: impl Fn(&KhmerLunarDate) -> bool,
) -> Result<Date> {
    let start = Date::new(gregorian_year, 1, 1)?;
    let days_in_year = if start.in_leap_year() { 366 } else { 365 };

    for (date, lunar) in to_khmer_lunar_dates(start, days_in_year)? {
        if predicate(&lunar) {
            return Ok(date);
        }
    }

    Err(ChhankitekError::FestivalNotFound {
        festival,
        year: gregorian_year,
    })
}

/// Calculate the exact Khmer New Year (Moha Songkran) date and time in `Asia/Phnom_Penh`.
pub fn khmer_new_year(gregorian_year: i16) -> Result<KhmerNewYear> {
    Ok(year_anchors(gregorian_year)?.new_year)
}

fn compute_khmer_new_year(gregorian_year: i16) -> Result<KhmerNewYear> {
    let js_year = (gregorian_year as i32 + 544) - 1182;
    let soriyatra = SoriyatraLerngSak::new(js_year)?;
    let days = soriyatra.number_of_new_year_days();
    let time = soriyatra.time_of_new_year;

    // Soriyatra hour 24:00 rolls to 00:00 on 18 April in Phnom Penh local time.
    let (epoch_date, hour) = if time.hour >= 24 {
        (
            Date::new(gregorian_year, 4, 17)?.tomorrow()?,
            time.hour - 24,
        )
    } else {
        (Date::new(gregorian_year, 4, 17)?, time.hour)
    };

    let epoch_lerng_sak = epoch_date
        .at(hour as i8, time.minute as i8, 0, 0)
        .in_tz(PHNOM_PENH_TZ)?;

    let lunar = find_lunar_date(epoch_lerng_sak.date())?;
    let lerng_sak = soriyatra.lunar_date_lerng_sak;
    let be_year = maybe_be_year(epoch_lerng_sak.date());

    let diff_from_epoch = diff_in_lunar_days(
        lerng_sak.month,
        lerng_sak.day,
        lunar.month,
        lunar.day,
        be_year,
    )?;

    let shift_days = diff_from_epoch + (days as i64) - 1;
    let moment = epoch_lerng_sak.checked_sub(shift_days.days())?;

    Ok(KhmerNewYear {
        moment,
        days,
        soriyatra,
    })
}

/// Calculate the Buddhist Era (BE) year for a Gregorian civil date.
///
/// The BE year increments on the day after Visakha Bochea.
pub fn be_year(date: Date) -> Result<i32> {
    let visakha = visakha_bochea(date.year())?;

    if date > visakha {
        Ok(date.year() as i32 + 544)
    } else {
        Ok(date.year() as i32 + 543)
    }
}

/// Calculate the Jolak Sakaraj year for a Gregorian civil date (in Phnom Penh calendar).
pub fn jolaksakaraj_year(date: Date) -> Result<i32> {
    let anchors = year_anchors(date.year())?;

    if is_before_new_year(date, &anchors.new_year) {
        Ok(i32::from(date.year()) + 543 - 1182)
    } else {
        Ok(i32::from(date.year()) + 544 - 1182)
    }
}

/// Calculate the Khmer zodiac animal for a Gregorian civil date.
pub fn zodiac(date: Date) -> Result<Zodiac> {
    let anchors = year_anchors(date.year())?;

    let be = if is_before_new_year(date, &anchors.new_year) {
        i32::from(date.year()) + 543
    } else {
        i32::from(date.year()) + 544
    };

    Ok(Zodiac::from_index(be + 4))
}

/// Convert a Gregorian civil date into a full [`KhmerLunarDate`].
pub fn to_khmer_lunar_date(date: Date) -> Result<KhmerLunarDate> {
    let raw = find_lunar_date(date)?;
    let anchors = year_anchors(date.year())?;

    Ok(build_khmer_lunar_date(date, raw.day, raw.month, &anchors))
}

/// Convert `count` consecutive Gregorian civil dates starting at `start` into [`KhmerLunarDate`]s.
///
/// Computes the lunar epoch once for `start` and steps forward in O(1) per day, making
/// monthly and yearly calendar grids orders of magnitude faster than converting each day separately.
pub fn to_khmer_lunar_dates(start: Date, count: usize) -> Result<Vec<(Date, KhmerLunarDate)>> {
    if count == 0 {
        return Ok(Vec::new());
    }

    let mut results = Vec::with_capacity(count);
    let mut current = start;
    let raw = find_lunar_date(current)?;
    let mut day = raw.day;
    let mut month = raw.month;
    let mut month_len = days_in_lunar_month(
        month,
        maybe_be_year(current.checked_sub(i64::from(day).days())?),
    );
    let mut cached_year = current.year();
    let mut anchors = year_anchors(cached_year)?;

    for idx in 0..count {
        if current.year() != cached_year {
            cached_year = current.year();
            anchors = year_anchors(cached_year)?;
        }

        results.push((
            current,
            build_khmer_lunar_date(current, day, month, &anchors),
        ));

        if idx + 1 < count {
            current = current.tomorrow()?;
            day += 1;
            if day >= month_len {
                day = 0;
                month = month.next(is_khmer_leap_month(maybe_be_year(current)));
                month_len = days_in_lunar_month(month, maybe_be_year(current));
            }
        }
    }

    Ok(results)
}

fn is_before_new_year(date: Date, new_year: &KhmerNewYear) -> bool {
    let ny_date = new_year.moment.date();
    match date.cmp(&ny_date) {
        std::cmp::Ordering::Less => true,
        std::cmp::Ordering::Greater => false,
        std::cmp::Ordering::Equal => new_year.moment.hour() > 0 || new_year.moment.minute() > 0,
    }
}

fn build_khmer_lunar_date(
    date: Date,
    raw_day: u8,
    month: LunarMonth,
    anchors: &YearAnchors,
) -> KhmerLunarDate {
    let be = if date > anchors.visakha {
        i32::from(date.year()) + 544
    } else {
        i32::from(date.year()) + 543
    };

    let ny_be = if is_before_new_year(date, &anchors.new_year) {
        i32::from(date.year()) + 543
    } else {
        i32::from(date.year()) + 544
    };
    let js = ny_be - 1182;

    KhmerLunarDate {
        weekday: KhmerWeekday::from(date.weekday()),
        lunar_day: LunarDay::from_zero_based(raw_day),
        lunar_month: month,
        zodiac: Zodiac::from_index(ny_be + 4),
        sak: Sak::from_index(js),
        be_year: be,
    }
}

/// Extension trait adding `.to_khmer_lunar_date()` directly to `jiff` date/time types
/// (which `laravel-rust` re-exports as `laravel::time`).
pub trait KhmerDateExt {
    /// Convert this date/time to a [`KhmerLunarDate`].
    ///
    /// For [`Timestamp`] and [`ZonedDateTime`], the instant is converted to `Asia/Phnom_Penh`
    /// before extracting the calendar date so near-midnight UTC timestamps resolve to
    /// the correct Cambodian day.
    fn to_khmer_lunar_date(&self) -> Result<KhmerLunarDate>;

    /// Convert this date/time to a [`KhmerLunarDate`] using a specific IANA timezone.
    fn to_khmer_lunar_date_in_tz(&self, timezone: &str) -> Result<KhmerLunarDate>;
}

impl KhmerDateExt for Date {
    fn to_khmer_lunar_date(&self) -> Result<KhmerLunarDate> {
        to_khmer_lunar_date(*self)
    }

    fn to_khmer_lunar_date_in_tz(&self, _timezone: &str) -> Result<KhmerLunarDate> {
        to_khmer_lunar_date(*self)
    }
}

impl KhmerDateExt for ZonedDateTime {
    fn to_khmer_lunar_date(&self) -> Result<KhmerLunarDate> {
        self.to_khmer_lunar_date_in_tz(PHNOM_PENH_TZ)
    }

    fn to_khmer_lunar_date_in_tz(&self, timezone: &str) -> Result<KhmerLunarDate> {
        let tz = load_tz(timezone)?;
        to_khmer_lunar_date(self.with_time_zone(tz).date())
    }
}

impl KhmerDateExt for Timestamp {
    fn to_khmer_lunar_date(&self) -> Result<KhmerLunarDate> {
        self.to_khmer_lunar_date_in_tz(PHNOM_PENH_TZ)
    }

    fn to_khmer_lunar_date_in_tz(&self, timezone: &str) -> Result<KhmerLunarDate> {
        let _ = load_tz(timezone)?;
        to_khmer_lunar_date(self.in_tz(timezone)?.date())
    }
}

pub(crate) fn load_tz(timezone: &str) -> Result<TimeZone> {
    TimeZone::get(timezone).map_err(|source| ChhankitekError::InvalidTimezone {
        timezone: timezone.to_owned(),
        source,
    })
}

fn diff_in_lunar_days(
    from_month: LunarMonth,
    from_day: u8,
    to_month: LunarMonth,
    to_day: u8,
    be_year: i32,
) -> Result<i64> {
    if let Some(forward) = days_between_lunar_months(from_month, to_month, be_year) {
        return Ok(forward + to_day as i64 - from_day as i64);
    }

    if let Some(backward) = days_between_lunar_months(to_month, from_month, be_year) {
        return Ok(-(backward + from_day as i64 - to_day as i64));
    }

    Err(ChhankitekError::NonAdjacentMonths {
        from: from_month,
        to: to_month,
        be_year,
    })
}

fn days_between_lunar_months(
    from_month: LunarMonth,
    to_month: LunarMonth,
    be_year: i32,
) -> Option<i64> {
    let mut days = 0_i64;
    let mut month = from_month;
    let is_leap = is_khmer_leap_month(be_year);

    for _ in 0..3 {
        if month == to_month {
            return Some(days);
        }
        days += i64::from(days_in_lunar_month(month, be_year));
        month = month.next(is_leap);
    }

    None
}
