use std::fmt;

use jiff::civil::{Date, Weekday};

use crate::numerals::ToKhmerNumerals;

/// Khmer lunar month.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LunarMonth {
    /// មិគសិរ (0)
    Migasir = 0,
    /// បុស្ស (1)
    Puss = 1,
    /// មាឃ (2)
    Meak = 2,
    /// ផល្គុន (3)
    Phalkun = 3,
    /// ចេត្រ (4)
    Chet = 4,
    /// ពិសាខ (5)
    Pisak = 5,
    /// ជេស្ឋ (6)
    Jesth = 6,
    /// អាសាឍ (7)
    Asadh = 7,
    /// ស្រាពណ៍ (8)
    Srap = 8,
    /// ភទ្របទ (9)
    Phatrabot = 9,
    /// អស្សុជ (10)
    Assoch = 10,
    /// កត្តិក (11)
    Kadeuk = 11,
    /// បឋមាសាឍ (12 — first leap month in Adhikameas years)
    Pathamasadh = 12,
    /// ទុតិយាសាឍ (13 — second leap month in Adhikameas years)
    Tutiyasadh = 13,
}

impl LunarMonth {
    /// Khmer name of the lunar month.
    pub const fn as_khmer(self) -> &'static str {
        match self {
            Self::Migasir => "មិគសិរ",
            Self::Puss => "បុស្ស",
            Self::Meak => "មាឃ",
            Self::Phalkun => "ផល្គុន",
            Self::Chet => "ចេត្រ",
            Self::Pisak => "ពិសាខ",
            Self::Jesth => "ជេស្ឋ",
            Self::Asadh => "អាសាឍ",
            Self::Srap => "ស្រាពណ៍",
            Self::Phatrabot => "ភទ្របទ",
            Self::Assoch => "អស្សុជ",
            Self::Kadeuk => "កត្តិក",
            Self::Pathamasadh => "បឋមាសាឍ",
            Self::Tutiyasadh => "ទុតិយាសាឍ",
        }
    }

    /// Zero-based index matching the traditional Chhankitek table.
    pub const fn index(self) -> u8 {
        self as u8
    }

    /// Return the next lunar month in sequence, accounting for leap-month (`is_leap_month`) years.
    pub const fn next(self, is_leap_month: bool) -> Self {
        match self {
            Self::Migasir => Self::Puss,
            Self::Puss => Self::Meak,
            Self::Meak => Self::Phalkun,
            Self::Phalkun => Self::Chet,
            Self::Chet => Self::Pisak,
            Self::Pisak => Self::Jesth,
            Self::Jesth => {
                if is_leap_month {
                    Self::Pathamasadh
                } else {
                    Self::Asadh
                }
            }
            Self::Pathamasadh => Self::Tutiyasadh,
            Self::Tutiyasadh | Self::Asadh => Self::Srap,
            Self::Srap => Self::Phatrabot,
            Self::Phatrabot => Self::Assoch,
            Self::Assoch => Self::Kadeuk,
            Self::Kadeuk => Self::Migasir,
        }
    }
}

impl fmt::Display for LunarMonth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_khmer())
    }
}

/// Khmer solar (Gregorian) month.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SolarMonth {
    /// មករា (January)
    January = 1,
    /// កុម្ភៈ (February)
    February = 2,
    /// មីនា (March)
    March = 3,
    /// មេសា (April)
    April = 4,
    /// ឧសភា (May)
    May = 5,
    /// មិថុនា (June)
    June = 6,
    /// កក្កដា (July)
    July = 7,
    /// សីហា (August)
    August = 8,
    /// កញ្ញា (September)
    September = 9,
    /// តុលា (October)
    October = 10,
    /// វិច្ឆិកា (November)
    November = 11,
    /// ធ្នូ (December)
    December = 12,
}

impl SolarMonth {
    /// Construct from a 1-based month number (`1..=12`).
    #[must_use]
    pub const fn from_number(month: i8) -> Option<Self> {
        match month {
            1 => Some(Self::January),
            2 => Some(Self::February),
            3 => Some(Self::March),
            4 => Some(Self::April),
            5 => Some(Self::May),
            6 => Some(Self::June),
            7 => Some(Self::July),
            8 => Some(Self::August),
            9 => Some(Self::September),
            10 => Some(Self::October),
            11 => Some(Self::November),
            12 => Some(Self::December),
            _ => None,
        }
    }

    /// 1-based Gregorian month number (`1..=12`).
    #[must_use]
    pub const fn number(self) -> i8 {
        self as i8
    }

    /// Khmer name of the solar month, e.g. `"មេសា"`.
    #[must_use]
    pub const fn as_khmer(self) -> &'static str {
        match self {
            Self::January => "មករា",
            Self::February => "កុម្ភៈ",
            Self::March => "មីនា",
            Self::April => "មេសា",
            Self::May => "ឧសភា",
            Self::June => "មិថុនា",
            Self::July => "កក្កដា",
            Self::August => "សីហា",
            Self::September => "កញ្ញា",
            Self::October => "តុលា",
            Self::November => "វិច្ឆិកា",
            Self::December => "ធ្នូ",
        }
    }

    /// English name of the solar month, e.g. `"April"`.
    #[must_use]
    pub const fn as_english(self) -> &'static str {
        match self {
            Self::January => "January",
            Self::February => "February",
            Self::March => "March",
            Self::April => "April",
            Self::May => "May",
            Self::June => "June",
            Self::July => "July",
            Self::August => "August",
            Self::September => "September",
            Self::October => "October",
            Self::November => "November",
            Self::December => "December",
        }
    }
}

impl fmt::Display for SolarMonth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_khmer())
    }
}

/// Phase of the lunar fortnight: waxing (`កើត`) or waning (`រោច`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MoonPhase {
    /// កើត (waxing moon, days 1–15)
    Waxing = 0,
    /// រោច (waning moon, days 1–15)
    Waning = 1,
}

impl MoonPhase {
    /// Khmer name of the moon phase.
    pub const fn as_khmer(self) -> &'static str {
        match self {
            Self::Waxing => "កើត",
            Self::Waning => "រោច",
        }
    }
}

impl fmt::Display for MoonPhase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_khmer())
    }
}

/// Day of the week in Khmer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum KhmerWeekday {
    /// អាទិត្យ
    Sunday = 0,
    /// ចន្ទ
    Monday = 1,
    /// អង្គារ
    Tuesday = 2,
    /// ពុធ
    Wednesday = 3,
    /// ព្រហស្បតិ៍
    Thursday = 4,
    /// សុក្រ
    Friday = 5,
    /// សៅរ៍
    Saturday = 6,
}

impl KhmerWeekday {
    /// Khmer name of the weekday (without the `ថ្ងៃ` prefix).
    pub const fn as_khmer(self) -> &'static str {
        match self {
            Self::Sunday => "អាទិត្យ",
            Self::Monday => "ចន្ទ",
            Self::Tuesday => "អង្គារ",
            Self::Wednesday => "ពុធ",
            Self::Thursday => "ព្រហស្បតិ៍",
            Self::Friday => "សុក្រ",
            Self::Saturday => "សៅរ៍",
        }
    }

    /// Construct from a zero-based index (`0 = Sunday ..= 6 = Saturday`).
    pub const fn from_index(index: i32) -> Self {
        match index.rem_euclid(7) {
            0 => Self::Sunday,
            1 => Self::Monday,
            2 => Self::Tuesday,
            3 => Self::Wednesday,
            4 => Self::Thursday,
            5 => Self::Friday,
            _ => Self::Saturday,
        }
    }
}

impl From<Weekday> for KhmerWeekday {
    fn from(weekday: Weekday) -> Self {
        match weekday {
            Weekday::Sunday => Self::Sunday,
            Weekday::Monday => Self::Monday,
            Weekday::Tuesday => Self::Tuesday,
            Weekday::Wednesday => Self::Wednesday,
            Weekday::Thursday => Self::Thursday,
            Weekday::Friday => Self::Friday,
            Weekday::Saturday => Self::Saturday,
        }
    }
}

impl fmt::Display for KhmerWeekday {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_khmer())
    }
}

/// Twelve-year Khmer animal zodiac cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Zodiac {
    /// ជូត (Rat)
    Rat = 0,
    /// ឆ្លូវ (Ox)
    Ox = 1,
    /// ខាល (Tiger)
    Tiger = 2,
    /// ថោះ (Rabbit)
    Rabbit = 3,
    /// រោង (Dragon)
    Dragon = 4,
    /// ម្សាញ់ (Snake)
    Snake = 5,
    /// មមី (Horse)
    Horse = 6,
    /// មមែ (Goat)
    Goat = 7,
    /// វក (Monkey)
    Monkey = 8,
    /// រកា (Rooster)
    Rooster = 9,
    /// ច (Dog)
    Dog = 10,
    /// កុរ (Pig)
    Pig = 11,
}

impl Zodiac {
    /// Khmer name of the zodiac animal.
    pub const fn as_khmer(self) -> &'static str {
        match self {
            Self::Rat => "ជូត",
            Self::Ox => "ឆ្លូវ",
            Self::Tiger => "ខាល",
            Self::Rabbit => "ថោះ",
            Self::Dragon => "រោង",
            Self::Snake => "ម្សាញ់",
            Self::Horse => "មមី",
            Self::Goat => "មមែ",
            Self::Monkey => "វក",
            Self::Rooster => "រកា",
            Self::Dog => "ច",
            Self::Pig => "កុរ",
        }
    }

    pub const fn from_index(index: i32) -> Self {
        match index.rem_euclid(12) {
            0 => Self::Rat,
            1 => Self::Ox,
            2 => Self::Tiger,
            3 => Self::Rabbit,
            4 => Self::Dragon,
            5 => Self::Snake,
            6 => Self::Horse,
            7 => Self::Goat,
            8 => Self::Monkey,
            9 => Self::Rooster,
            10 => Self::Dog,
            _ => Self::Pig,
        }
    }
}

impl fmt::Display for Zodiac {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_khmer())
    }
}

/// Ten-year Khmer era suffix (ស័ក / Sak), derived from `Jolak Sakaraj % 10`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Sak {
    /// សំរឹទ្ធិស័ក (0)
    Samridhisak = 0,
    /// ឯកស័ក (1)
    Ekasak = 1,
    /// ទោស័ក (2)
    Tosak = 2,
    /// ត្រីស័ក (3)
    Treisak = 3,
    /// ចត្វាស័ក (4)
    Chatvasak = 4,
    /// បញ្ចស័ក (5)
    Panchasak = 5,
    /// ឆស័ក (6)
    Chhasak = 6,
    /// សប្តស័ក (7)
    Saptasak = 7,
    /// អដ្ឋស័ក (8)
    Atthasak = 8,
    /// នព្វស័ក (9)
    Noppasak = 9,
}

impl Sak {
    /// Khmer name of the era suffix.
    pub const fn as_khmer(self) -> &'static str {
        match self {
            Self::Samridhisak => "សំរឹទ្ធិស័ក",
            Self::Ekasak => "ឯកស័ក",
            Self::Tosak => "ទោស័ក",
            Self::Treisak => "ត្រីស័ក",
            Self::Chatvasak => "ចត្វាស័ក",
            Self::Panchasak => "បញ្ចស័ក",
            Self::Chhasak => "ឆស័ក",
            Self::Saptasak => "សប្តស័ក",
            Self::Atthasak => "អដ្ឋស័ក",
            Self::Noppasak => "នព្វស័ក",
        }
    }

    pub const fn from_index(index: i32) -> Self {
        match index.rem_euclid(10) {
            0 => Self::Samridhisak,
            1 => Self::Ekasak,
            2 => Self::Tosak,
            3 => Self::Treisak,
            4 => Self::Chatvasak,
            5 => Self::Panchasak,
            6 => Self::Chhasak,
            7 => Self::Saptasak,
            8 => Self::Atthasak,
            _ => Self::Noppasak,
        }
    }
}

impl fmt::Display for Sak {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_khmer())
    }
}

/// Leap classification of a Khmer Buddhist Era lunar year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LeapType {
    /// 12 months, 354 days.
    Regular,
    /// Adhikameas (អធិកមាស): 13 months, 384 days.
    LeapMonth,
    /// Chhantrea Thimeas (ចន្ទ្រាធិមាស): 12 months with 30 days in ជេស្ឋ, 355 days.
    LeapDay,
}

/// Day within a lunar fortnight (1–15) paired with its [`MoonPhase`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LunarDay {
    /// 1-based day count within the waxing or waning fortnight (`1..=15`).
    pub count: u8,
    /// Waxing (`កើត`) or waning (`រោច`).
    pub phase: MoonPhase,
}

impl LunarDay {
    /// Convert a zero-based day within a lunar month (`0..=29`) into a [`LunarDay`].
    pub const fn from_zero_based(day: u8) -> Self {
        Self {
            count: (day % 15) + 1,
            phase: if day > 14 {
                MoonPhase::Waning
            } else {
                MoonPhase::Waxing
            },
        }
    }

    /// Format in Khmer, e.g. `"១៥ កើត"` or `"៤ រោច"`.
    pub fn to_khmer_string(self) -> String {
        format!(
            "{} {}",
            self.count.to_khmer_numerals(),
            self.phase.as_khmer()
        )
    }
}

impl fmt::Display for LunarDay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {}",
            self.count.to_khmer_numerals(),
            self.phase.as_khmer()
        )
    }
}

/// Raw lunar day (0-based) and lunar month resolved for a Gregorian date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RawLunarDate {
    /// Zero-based day within the lunar month (`0..=29`).
    pub day: u8,
    /// Lunar month.
    pub month: LunarMonth,
    /// The corresponding Gregorian civil date (in Phnom Penh local calendar).
    pub gregorian: Date,
}

/// Fully resolved Khmer Lunar Date (Chhankitek).
///
/// Implements [`fmt::Display`] to format the full traditional Khmer date string:
/// `ថ្ងៃអាទិត្យ ១៥ កើត ខែពិសាខ ឆ្នាំម្សាញ់ សប្តស័ក ពុទ្ធសករាជ ២៥៦៨`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct KhmerLunarDate {
    pub weekday: KhmerWeekday,
    pub lunar_day: LunarDay,
    pub lunar_month: LunarMonth,
    pub zodiac: Zodiac,
    pub sak: Sak,
    pub be_year: i32,
}

impl KhmerLunarDate {
    /// Khmer weekday name without `ថ្ងៃ`, e.g. `"អាទិត្យ"`.
    pub const fn day_of_week(&self) -> &'static str {
        self.weekday.as_khmer()
    }

    /// Formatted Khmer lunar day, e.g. `"១៥ កើត"`.
    pub fn lunar_day_khmer(&self) -> String {
        self.lunar_day.to_khmer_string()
    }

    /// Khmer lunar month name, e.g. `"ពិសាខ"`.
    pub const fn lunar_month_khmer(&self) -> &'static str {
        self.lunar_month.as_khmer()
    }

    /// Khmer zodiac animal name, e.g. `"ម្សាញ់"`.
    pub const fn zodiac_khmer(&self) -> &'static str {
        self.zodiac.as_khmer()
    }

    /// Khmer era suffix (Sak), e.g. `"សប្តស័ក"`.
    pub const fn sak_khmer(&self) -> &'static str {
        self.sak.as_khmer()
    }

    /// Buddhist Era year formatted in Khmer numerals, e.g. `"២៥៦៨"`.
    #[must_use]
    pub fn be_year_khmer(&self) -> String {
        self.be_year.to_khmer_numerals()
    }

    /// Total days in this lunar month (`29` or `30`).
    #[must_use]
    pub const fn days_in_month(&self) -> u8 {
        crate::calendar::days_in_lunar_month(self.lunar_month, self.be_year)
    }

    /// Whether this date is the full moon (`១៥ កើត`).
    #[must_use]
    pub const fn is_full_moon(&self) -> bool {
        matches!(self.lunar_day.phase, MoonPhase::Waxing) && self.lunar_day.count == 15
    }

    /// Whether this date is the new moon / dark moon (`១៤ រោច` on 29-day months, `១៥ រោច` on 30-day months).
    #[must_use]
    pub const fn is_new_moon(&self) -> bool {
        let waning_end = self.days_in_month() - 15;
        matches!(self.lunar_day.phase, MoonPhase::Waning) && self.lunar_day.count == waning_end
    }

    /// Whether this date is a Buddhist holy day (`ថ្ងៃសីល` / Thngai Sil):
    /// 8th waxing, 15th waxing (full moon), 8th waning, or month-end waning (new moon).
    #[must_use]
    pub const fn is_holy_day(&self) -> bool {
        self.is_full_moon() || self.is_new_moon() || self.lunar_day.count == 8
    }
}

impl fmt::Display for KhmerLunarDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ថ្ងៃ{} {} ខែ{} ឆ្នាំ{} {} ពុទ្ធសករាជ {}",
            self.weekday.as_khmer(),
            self.lunar_day,
            self.lunar_month.as_khmer(),
            self.zodiac.as_khmer(),
            self.sak.as_khmer(),
            self.be_year.to_khmer_numerals(),
        )
    }
}
