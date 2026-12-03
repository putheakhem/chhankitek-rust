use thiserror::Error;

/// Errors returned by Khmer lunar calendar calculations.
#[derive(Debug, Error)]
#[non_exhaustive]
#[cfg_attr(feature = "laravel", derive(laravel::errors::Status))]
pub enum ChhankitekError {
    /// Failed to determine the Khmer New Year time (no sotin with `angsar == 0`).
    #[error(
        "failed to calculate Khmer New Year time for JS year {js_year}: no sotin with angsar = 0"
    )]
    #[cfg_attr(feature = "laravel", status(500))]
    TimeOfNewYear { js_year: i32 },

    /// Failed to locate Visakha Bochea day within the requested Gregorian year.
    #[error("cannot find Visakha Bochea day for Gregorian year {year}")]
    #[cfg_attr(feature = "laravel", status(500))]
    VisakhaBocheaNotFound { year: i16 },

    /// Two lunar months were too far apart to measure a short-range distance.
    #[error("Khmer lunar months {from:?} and {to:?} are not adjacent in BE year {be_year}")]
    #[cfg_attr(feature = "laravel", status(500))]
    NonAdjacentMonths {
        from: crate::LunarMonth,
        to: crate::LunarMonth,
        be_year: i32,
    },

    /// Failed to locate a lunar festival within the requested Gregorian year.
    #[error("cannot find {festival} for Gregorian year {year}")]
    #[cfg_attr(feature = "laravel", status(500))]
    FestivalNotFound { festival: &'static str, year: i16 },

    /// Invalid or unsupported timezone name.
    #[error("invalid timezone `{timezone}`: {source}")]
    #[cfg_attr(feature = "laravel", status(422))]
    InvalidTimezone {
        timezone: String,
        #[source]
        source: jiff::Error,
    },

    /// Underlying date/time arithmetic or conversion error.
    #[error(transparent)]
    #[cfg_attr(feature = "laravel", status(422))]
    Time(#[from] jiff::Error),
}

pub type Result<T> = std::result::Result<T, ChhankitekError>;
