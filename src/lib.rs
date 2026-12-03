#![doc = include_str!("../README.md")]

pub mod calendar;
pub mod error;
#[cfg(feature = "laravel")]
pub mod laravel;
pub mod numerals;
pub mod soriyatra;
pub mod types;

pub use calendar::{
    KhmerDateExt, KhmerNewYear, PHNOM_PENH_TZ, aharkun, aharkun_mod, avoman, be_year, bodithey,
    days_in_khmer_year, days_in_lunar_month, find_lunar_date, is_khmer_leap_day,
    is_khmer_leap_month, is_khmer_solar_leap, jolaksakaraj_year, khmer_new_year, kromthupul,
    leap_type, maybe_be_year, meak_bochea, moha_sakaraj_year, month_dates, pchum_ben,
    to_khmer_lunar_date, to_khmer_lunar_dates, visakha_bochea, water_festival, zodiac,
};
pub use error::{ChhankitekError, Result};
#[cfg(feature = "laravel")]
pub use laravel::{Chhankitek, ChhankitekConfig, ChhankitekServiceProvider};
pub use numerals::{ToKhmerNumerals, to_khmer_numerals, trim_khmer_number};
pub use soriyatra::{
    LunarDateLerngSak, NewYearDaySotin, SoriyatraLerngSak, TimeOfNewYear, YearInfo,
};
pub use types::{
    KhmerLunarDate, KhmerWeekday, LeapType, LunarDay, LunarMonth, MoonPhase, RawLunarDate, Sak,
    SolarMonth, Zodiac,
};

/// Convenient re-exports for extension traits and core types.
pub mod prelude {
    pub use crate::calendar::{KhmerDateExt, KhmerNewYear};
    #[cfg(feature = "laravel")]
    pub use crate::laravel::{Chhankitek, ChhankitekConfig, ChhankitekServiceProvider};
    pub use crate::numerals::ToKhmerNumerals;
    pub use crate::types::{
        KhmerLunarDate, KhmerWeekday, LeapType, LunarDay, LunarMonth, MoonPhase, Sak, SolarMonth,
        Zodiac,
    };
}
