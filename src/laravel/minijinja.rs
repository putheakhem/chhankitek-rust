use jiff::civil::Date;
use jiff::{Timestamp, ZonedDateTime};
use laravel::view::minijinja::{Environment, Error, ErrorKind, Value};

use crate::calendar::KhmerDateExt;
use crate::numerals::to_khmer_numerals;

/// Register `chhankitek` and `khmer_number` filters on a MiniJinja environment.
pub fn register_filters(env: &mut Environment<'static>, default_timezone: String) {
    env.add_filter(
        "chhankitek",
        move |value: Value, tz: Option<String>| -> Result<String, Error> {
            let input = value.as_str().ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidOperation,
                    "chhankitek filter expects a date or timestamp string",
                )
            })?;

            let timezone = tz.as_deref().unwrap_or(&default_timezone);
            let lunar = parse_and_convert(input, timezone)
                .map_err(|err| Error::new(ErrorKind::InvalidOperation, err.to_string()))?;

            Ok(lunar.to_string())
        },
    );

    env.add_filter("khmer_number", |value: Value| -> String {
        to_khmer_numerals(value.to_string())
    });
}

fn parse_and_convert(input: &str, timezone: &str) -> crate::Result<crate::KhmerLunarDate> {
    if let Ok(zoned) = input.parse::<ZonedDateTime>() {
        return zoned.to_khmer_lunar_date_in_tz(timezone);
    }

    if let Ok(ts) = input.parse::<Timestamp>() {
        return ts.to_khmer_lunar_date_in_tz(timezone);
    }

    let date: Date = input.parse()?;
    date.to_khmer_lunar_date()
}
