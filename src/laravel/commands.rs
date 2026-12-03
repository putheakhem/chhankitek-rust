use jiff::civil::Date;
use laravel::console::{Console, command};
use laravel::container::Inject;

use super::Chhankitek;

/// Display today's (or a given Gregorian date's) Khmer Lunar Date.
#[command("chhankitek:today")]
pub async fn today(
    /// Optional Gregorian date in YYYY-MM-DD format (defaults to today).
    date: Option<Date>,
    console: &mut Console,
    chhankitek: Inject<Chhankitek>,
) -> laravel::Result<()> {
    let lunar = match date {
        Some(date) => chhankitek.from_date(date).await?,
        None => chhankitek.today().await?,
    };

    console.line(lunar.to_string());

    Ok(())
}

/// Display the Khmer New Year (Moha Songkran) date and time for a Gregorian year.
#[command("chhankitek:new-year")]
pub async fn new_year(
    /// Gregorian year (defaults to the current year).
    year: Option<i16>,
    console: &mut Console,
    chhankitek: Inject<Chhankitek>,
) -> laravel::Result<()> {
    let year = year.unwrap_or_else(|| laravel::now().year());
    let info = chhankitek.new_year(year).await?;

    console.line(format!(
        "Khmer New Year {year}: {} ({} days)",
        info.moment.strftime("%Y-%m-%d %H:%M %Z"),
        info.days,
    ));

    Ok(())
}
