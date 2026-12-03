use crate::error::{ChhankitekError, Result};
use crate::types::LunarMonth;

/// Astronomical year parameters for a Jolak Sakaraj (ចុល្លសករាជ) year.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct YearInfo {
    pub harkun: i64,
    pub kromathopol: i64,
    pub avaman: i64,
    pub bodithey: i64,
}

/// Lunar date (zero-based day + month) on which Lerng Sak (ថ្ងៃឡើងស័ក) falls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LunarDateLerngSak {
    pub day: u8,
    pub month: LunarMonth,
}

/// Solar position (Sotin) used to compute the days of Khmer New Year.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NewYearDaySotin {
    pub sotin: i64,
    pub reasey: i64,
    pub angsar: i64,
    pub libda: i64,
}

/// Hour and minute of Moha Songkran (ម៉ោងទេវតាចុះ) in Phnom Penh local time.
///
/// Note that `hour` may be `24` (with `minute == 0`) when the sun crosses the
/// Angsar boundary with `libda == 0`, representing midnight ending the Sotin day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TimeOfNewYear {
    pub hour: u8,
    pub minute: u8,
}

/// Complete Soriyatra calculation for a Khmer New Year.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SoriyatraLerngSak {
    pub js_year: i32,
    pub info: YearInfo,
    pub has_366_days: bool,
    pub is_athikameas: bool,
    pub is_chantreathimeas: bool,
    pub jesth_has_30: bool,
    pub day_lerng_sak: u8,
    pub lunar_date_lerng_sak: LunarDateLerngSak,
    pub new_years_day_sotins: [NewYearDaySotin; 4],
    pub time_of_new_year: TimeOfNewYear,
}

impl SoriyatraLerngSak {
    /// Compute Soriyatra New Year astronomical data for a Jolak Sakaraj year.
    pub fn new(js_year: i32) -> Result<Self> {
        let info = Self::year_info(js_year);
        let has_366_days = Self::has_366_days(js_year);
        let is_athikameas = Self::is_athikameas(js_year);
        let is_chantreathimeas = Self::is_chantreathimeas(js_year);
        let jesth_has_30 = Self::compute_jesth_has_30(js_year, is_athikameas, is_chantreathimeas);
        let day_lerng_sak = (info.harkun - 2).rem_euclid(7) as u8;
        let lunar_date_lerng_sak = Self::compute_lunar_date_lerng_sak(js_year, info.bodithey);
        let new_years_day_sotins = Self::compute_new_year_day_sotins(js_year);
        let time_of_new_year = Self::compute_time_of_new_year(js_year, &new_years_day_sotins)?;

        Ok(Self {
            js_year,
            info,
            has_366_days,
            is_athikameas,
            is_chantreathimeas,
            jesth_has_30,
            day_lerng_sak,
            lunar_date_lerng_sak,
            new_years_day_sotins,
            time_of_new_year,
        })
    }

    /// Number of New Year celebration days (3 or 4).
    pub const fn number_of_new_year_days(&self) -> u8 {
        if self.new_years_day_sotins[0].angsar == 0 {
            4
        } else {
            3
        }
    }

    /// Compute Harkun, Kromathopol, Avaman, and Bodithey for a JS year.
    pub const fn year_info(js_year: i32) -> YearInfo {
        let h = 292_207_i64 * (js_year as i64) + 373;
        let harkun = h.div_euclid(800) + 1;
        let kromathopol = 800 - h.rem_euclid(800);

        let a = 11 * harkun + 650;
        let avaman = a.rem_euclid(692);
        let bodithey = (harkun + a.div_euclid(692)).rem_euclid(30);

        YearInfo {
            harkun,
            kromathopol,
            avaman,
            bodithey,
        }
    }

    pub const fn has_366_days(js_year: i32) -> bool {
        Self::year_info(js_year).kromathopol <= 207
    }

    pub const fn is_athikameas(js_year: i32) -> bool {
        let info = Self::year_info(js_year);
        let next = Self::year_info(js_year + 1);

        !(info.bodithey == 25 && next.bodithey == 5)
            && (info.bodithey > 24
                || info.bodithey < 6
                || (info.bodithey == 24 && next.bodithey == 6))
    }

    pub const fn is_chantreathimeas(js_year: i32) -> bool {
        let info = Self::year_info(js_year);
        let next = Self::year_info(js_year + 1);
        let prev = Self::year_info(js_year - 1);
        let has_366 = Self::has_366_days(js_year);

        (has_366 && info.avaman < 127)
            || (!(info.avaman == 137 && next.avaman == 0)
                && ((!has_366 && info.avaman < 138) || (prev.avaman == 137 && info.avaman == 0)))
    }

    const fn compute_jesth_has_30(
        js_year: i32,
        is_athikameas: bool,
        is_chantreathimeas: bool,
    ) -> bool {
        if is_athikameas && is_chantreathimeas {
            return false;
        }

        if !is_chantreathimeas
            && Self::is_athikameas(js_year - 1)
            && Self::is_chantreathimeas(js_year - 1)
        {
            return true;
        }

        is_chantreathimeas
    }

    const fn compute_lunar_date_lerng_sak(js_year: i32, mut bodithey: i64) -> LunarDateLerngSak {
        if Self::is_athikameas(js_year - 1) && Self::is_chantreathimeas(js_year - 1) {
            bodithey = (bodithey + 1) % 30;
        }

        let (day, month) = if bodithey >= 6 {
            ((bodithey - 1) as u8, LunarMonth::Chet)
        } else {
            (bodithey as u8, LunarMonth::Pisak)
        };

        LunarDateLerngSak { day, month }
    }

    fn compute_new_year_day_sotins(js_year: i32) -> [NewYearDaySotin; 4] {
        let sotins = if Self::has_366_days(js_year - 1) {
            [363_i64, 364, 365, 366]
        } else {
            [362_i64, 363, 364, 365]
        };

        let prev_info = Self::year_info(js_year - 1);

        sotins.map(|sotin| {
            let sun_inauguration = Self::sun_inauguration_as_libda(sotin, prev_info);
            let reasey = sun_inauguration.div_euclid(30 * 60);
            let angsar = sun_inauguration.rem_euclid(30 * 60).div_euclid(60);
            let libda = sun_inauguration.rem_euclid(60);

            NewYearDaySotin {
                sotin,
                reasey,
                angsar,
                libda,
            }
        })
    }

    const fn sun_inauguration_as_libda(sotin: i64, prev_info: YearInfo) -> i64 {
        let sun_avg = Self::sun_average_as_libda(sotin, prev_info);
        let left_over = Self::left_over(sun_avg);
        let kaen = left_over.div_euclid(30 * 60);
        let (reasey, angsar, libda) = Self::last_left_over(kaen, left_over);

        let (khan, pouichalip) = if angsar >= 15 {
            (2 * reasey + 1, 60 * (angsar - 15) + libda)
        } else {
            (2 * reasey, 60 * angsar + libda)
        };

        let phol_as_libda = Self::phol_as_libda(khan, pouichalip);

        if kaen <= 5 {
            sun_avg - phol_as_libda
        } else {
            sun_avg + phol_as_libda
        }
    }

    const fn sun_average_as_libda(sotin: i64, prev_info: YearInfo) -> i64 {
        let r2 = 800 * sotin + prev_info.kromathopol;
        let reasey = r2.div_euclid(24_350);
        let r3 = r2.rem_euclid(24_350);
        let angsar = r3.div_euclid(811);
        let r4 = r3.rem_euclid(811);
        let libda = r4.div_euclid(14) - 3;

        (30 * 60 * reasey) + (60 * angsar) + libda
    }

    const fn left_over(sun_avg: i64) -> i64 {
        let s1 = (30 * 60 * 2) + (60 * 20);
        let mut left_over = sun_avg - s1;

        if sun_avg < s1 {
            left_over += 30 * 60 * 12;
        }

        left_over
    }

    const fn last_left_over(kaen: i64, left_over: i64) -> (i64, i64, i64) {
        let rs = match kaen {
            0..=2 => kaen,
            3..=5 => (30 * 60 * 6) - left_over,
            6..=8 => left_over - (30 * 60 * 6),
            9..=11 => ((30 * 60 * 11) + (60 * 29) + 60) - left_over,
            _ => 0,
        };

        (
            rs.div_euclid(30 * 60),
            rs.rem_euclid(30 * 60).div_euclid(60),
            rs.rem_euclid(60),
        )
    }

    const fn phol_as_libda(khan: i64, pouichalip: i64) -> i64 {
        const MULTIPLICITIES: [i64; 6] = [35, 32, 27, 22, 13, 5];
        const CHHAYAS: [i64; 6] = [0, 35, 67, 94, 116, 129];

        let (multiplicity, chhaya) = if khan >= 0 && khan <= 5 {
            (MULTIPLICITIES[khan as usize], CHHAYAS[khan as usize])
        } else {
            (0, 134)
        };

        let q = (pouichalip * multiplicity).div_euclid(900);
        let total = q + chhaya;
        let angsar = total.div_euclid(60);
        let libda = total.rem_euclid(60);

        (60 * angsar) + libda
    }

    fn compute_time_of_new_year(
        js_year: i32,
        sotins: &[NewYearDaySotin; 4],
    ) -> Result<TimeOfNewYear> {
        let first = sotins
            .iter()
            .find(|s| s.angsar == 0)
            .ok_or(ChhankitekError::TimeOfNewYear { js_year })?;

        let minutes = (24 * 60) - (first.libda * 24);

        Ok(TimeOfNewYear {
            hour: minutes.div_euclid(60) as u8,
            minute: minutes.rem_euclid(60) as u8,
        })
    }
}
