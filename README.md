<div align="center">

# Chhankitek (ចន្ទគតិ)

Convert Gregorian dates to the **Khmer Lunar Calendar (ប្រតិទិនចន្ទគតិខ្មែរ)** with astronomical precision in Rust — works as a standalone pure Rust crate or with **Laravel for Rust** (`laravel-rust`).

[![Crates.io](https://img.shields.io/crates/v/chhankitek.svg)](https://crates.io/crates/chhankitek)
[![Docs.rs](https://docs.rs/chhankitek/badge.svg)](https://docs.rs/chhankitek)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/putheakhem/chhankitek-rust/blob/main/LICENSE)

[API Docs (docs.rs)](https://docs.rs/chhankitek) · [Live Calendar Demo](https://thecodehub.dev/calendar) · [Changelog](https://github.com/putheakhem/chhankitek-rust/blob/main/CHANGELOG.md)

</div>

## Features

- **Traditional Cambodian Astronomical Algorithms** — Accurate Buddhist Era (`ព.ស.`), Jolak Sakaraj, Moha Sakaraj, waxing/waning moon phases (`កើត` / `រោច`), 12-animal zodiac (`ឆ្នាំសត្វ`), 10-year era suffix (`ស័ក`), and leap years (Adhikameas & Chhantrea Thimeas).
- **Khmer New Year & Lunar Festivals** — Exact Moha Songkran (`មហាសង្ក្រាន្ត`) date/time in `Asia/Phnom_Penh`, Visakha Bochea (`វិសាខបូជា`), Meak Bochea (`មាឃបូជា`), Pchum Ben (`ភ្ជុំបិណ្ឌ`), Water Festival (`បុណ្យអុំទូក`), and Buddhist Holy Days (`ថ្ងៃសីល`).
- **Fast O(1) Range Generation** — Built-in in-process year-anchor caching computes monthly and yearly calendar grids in O(1) per day.
- **Timezone-Safe** — Automatically resolves `Timestamp` and `ZonedDateTime` values in `Asia/Phnom_Penh` (or a custom IANA timezone) so near-midnight UTC instants map to the right Cambodian day.
- **Pure Rust or Laravel for Rust** — Zero framework requirement when `default-features = false`, or first-class `ChhankitekServiceProvider`, `Inject<Chhankitek>`, `laravel::cache`, CLI commands, and MiniJinja template filters.

## Table of Contents

- [Requirements](#requirements)
- [Installation](#installation)
- [Basic Usage](#basic-usage)
- [Pure Rust Usage (without Laravel)](#pure-rust-usage-without-laravel)
- [Practical Examples](#practical-examples)
- [Available Methods & API Reference](#available-methods--api-reference)
- [Caching & Configuration](#caching--configuration)
- [Understanding the Khmer Calendar](#understanding-the-khmer-calendar)
- [Contributing](#contributing)
- [License & Credits](#license--credits)

## Requirements

- **Rust**: `1.99+` (Edition `2024`)
- **Date/Time**: `jiff 1.0` (bundled TZDB included; re-exported as `laravel::time` in Laravel for Rust)
- **Laravel for Rust** *(optional)*: `laravel-rust 0.3` (enabled by default via the `laravel` feature)

## Installation

### Laravel for Rust

```sh
cargo add chhankitek
```

To also enable MiniJinja template filters (`|chhankitek` and `|khmer_number`):

```sh
cargo add chhankitek --features minijinja
```

Register `ChhankitekServiceProvider` in `src/app.rs`:

```rust,ignore
use chhankitek::ChhankitekServiceProvider;
use laravel::Application;

Application::configure()
    .with_providers(|providers| {
        providers.add(ChhankitekServiceProvider);
    })
```

### Pure Rust (without Laravel)

Disable default features and opt into `serde` if you want JSON serialization:

```toml
[dependencies]
chhankitek = { version = "0.3", default-features = false, features = ["serde"] }
jiff = "1.0"
```

### Feature Flags

| Feature | Default | Description |
| --- | :---: | --- |
| `laravel` | Yes | `ChhankitekServiceProvider`, `ChhankitekConfig`, `Inject<Chhankitek>`, `laravel::cache` support, and console commands |
| `serde` | Yes | `Serialize` / `Deserialize` derives on all calendar types for JSON APIs and Inertia props |
| `minijinja` | No | Registers `chhankitek` and `khmer_number` MiniJinja template filters (implies `laravel`) |

## Basic Usage

### Using the `KhmerDateExt` Trait

Import `chhankitek::prelude::*` to call `.to_khmer_lunar_date()` directly on `jiff::civil::Date`, `jiff::Timestamp`, or `jiff::ZonedDateTime`:

```rust
use chhankitek::prelude::*;
use jiff::civil::date;

let lunar = date(2025, 5, 11).to_khmer_lunar_date().unwrap();

assert_eq!(
    lunar.to_string(),
    "ថ្ងៃអាទិត្យ ១៥ កើត ខែពិសាខ ឆ្នាំម្សាញ់ សប្តស័ក ពុទ្ធសករាជ ២៥៦៨"
);
assert_eq!(lunar.day_of_week(), "អាទិត្យ");
assert_eq!(lunar.lunar_day_khmer(), "១៥ កើត");
assert_eq!(lunar.lunar_month, LunarMonth::Pisak);
assert_eq!(lunar.zodiac, Zodiac::Snake);
assert_eq!(lunar.sak, Sak::Saptasak);
assert_eq!(lunar.be_year, 2568);
assert!(lunar.is_full_moon());
assert!(lunar.is_holy_day());
```

### Using Helper Functions

If you prefer explicit function calls without importing the extension trait:

```rust
use chhankitek::{LunarMonth, to_khmer_lunar_date};
use jiff::civil::date;

let lunar = to_khmer_lunar_date(date(2026, 4, 14)).unwrap();

assert_eq!(lunar.lunar_month, LunarMonth::Chet);
assert_eq!(lunar.be_year, 2569);
```

## Pure Rust Usage (without Laravel)

`chhankitek` works completely standalone in CLI tools, libraries, WebAssembly, or any Rust web framework (Axum, Actix, Rocket, etc.) with `default-features = false`:

```rust
use chhankitek::prelude::*;
use chhankitek::{khmer_new_year, month_dates, visakha_bochea};
use jiff::Timestamp;

// 1. Convert a UTC timestamp (automatically converted to Asia/Phnom_Penh)
let ts: Timestamp = "2026-04-13T18:00:00Z".parse().unwrap(); // 2026-04-14 01:00 +07
let lunar = ts.to_khmer_lunar_date().unwrap();
assert_eq!(lunar.be_year, 2569);

// 2. Compute all days in a Gregorian month in O(1) per day
let april_2026 = month_dates(2026, 4).unwrap();
assert_eq!(april_2026.len(), 30);

// 3. Query Khmer New Year and Visakha Bochea
let new_year = khmer_new_year(2026).unwrap();
assert_eq!(new_year.moment.date().to_string(), "2026-04-14");
assert_eq!(new_year.days, 3);

let visakha = visakha_bochea(2026).unwrap();
assert_eq!(visakha.to_string(), "2026-05-01");
```

## Practical Examples

### Example 1 — Inspect Today's Lunar Date & Holy Days

```rust
use chhankitek::prelude::*;
use jiff::civil::date;

let lunar = date(2026, 5, 1).to_khmer_lunar_date().unwrap();

println!("Full Khmer Date : {lunar}");
println!("Weekday         : {}", lunar.day_of_week());
println!("Lunar Day       : {}", lunar.lunar_day_khmer());
println!("Lunar Month     : {}", lunar.lunar_month_khmer());
println!("Zodiac & Sak    : {} {}", lunar.zodiac_khmer(), lunar.sak_khmer());
println!("Buddhist Era    : ព.ស. {}", lunar.be_year_khmer());
println!("Holy Day (ថ្ងៃសីល): {}", lunar.is_holy_day());
```

### Example 2 — Build a Monthly Calendar Grid

Use `month_dates` or `to_khmer_lunar_dates` (or `chhankitek.from_date_range` in Laravel) to compute consecutive days without repeated epoch walks:

```rust
use chhankitek::{month_dates, to_khmer_lunar_dates};
use jiff::civil::date;

// Full Gregorian month
let days = month_dates(2026, 12).unwrap();
let holy_days: Vec<_> = days.iter().filter(|(_, lunar)| lunar.is_holy_day()).collect();
assert!(!holy_days.is_empty());

// Arbitrary 42-day calendar grid (e.g., 6-week Sunday–Saturday sheet)
let grid = to_khmer_lunar_dates(date(2026, 11, 29), 42).unwrap();
assert_eq!(grid.len(), 42);
```

### Example 3 — Display in a MiniJinja Template (`features = ["minijinja"]`)

```html
<p>{{ post.created_at|chhankitek }}</p>
<p>{{ post.created_at|chhankitek("Asia/Phnom_Penh") }}</p>
<p>ពុទ្ធសករាជ {{ year|khmer_number }}</p>
```

### Example 4 — JSON API / Inertia Handler in Laravel for Rust

```rust,ignore
use chhankitek::prelude::*;
use laravel::container::Inject;
use laravel::prelude::*;

pub async fn show(chhankitek: Inject<Chhankitek>) -> laravel::Result<Json<KhmerLunarDate>> {
    let today = chhankitek.today().await?;

    Ok(Json(today))
}
```

### Example 5 — Khmer New Year & Major Lunar Festivals

```rust
use chhankitek::{khmer_new_year, meak_bochea, pchum_ben, visakha_bochea, water_festival};

let new_year = khmer_new_year(2027).unwrap();
assert_eq!(new_year.moment.date().to_string(), "2027-04-14");
assert_eq!(new_year.days, 3);

let visakha = visakha_bochea(2027).unwrap();
assert_eq!(visakha.to_string(), "2027-05-20");

let meak = meak_bochea(2027).unwrap();          // ១៥ កើត ខែមាឃ
let pchum = pchum_ben(2027).unwrap();           // ១៥ រោច ខែភទ្របទ
let water = water_festival(2027).unwrap();      // [14 Waxing, 15 Waxing, 1 Waning] ខែកត្តិក

assert_eq!(water.len(), 3);
assert!(meak < visakha && visakha < pchum && pchum < water[0]);
```

### Example 6 — Khmer Numerals & Solar Months

```rust
use chhankitek::prelude::*;
use chhankitek::trim_khmer_number;

assert_eq!(2570.to_khmer_numerals(), "២៥៧០");
assert_eq!("2027-04-14".to_khmer_numerals(), "២០២៧-០៤-១៤");
assert_eq!(trim_khmer_number("\u{200B} ២៥៧០ "), "២៥៧០");
assert_eq!(SolarMonth::April.as_khmer(), "មេសា");
assert_eq!(SolarMonth::April.as_english(), "April");
assert_eq!(SolarMonth::from_number(4), Some(SolarMonth::April));
```

## Available Methods & API Reference

### `KhmerLunarDate`

| Method / Field | Return Type | Example Output | Description |
| --- | --- | --- | --- |
| `to_string()` (`Display`) | `String` | `"ថ្ងៃអាទិត្យ ១៥ កើត ខែពិសាខ ឆ្នាំម្សាញ់ សប្តស័ក ពុទ្ធសករាជ ២៥៦៨"` | Full traditional Khmer lunar date |
| `day_of_week()` | `&'static str` | `"អាទិត្យ"` | Khmer weekday name (without `ថ្ងៃ`) |
| `lunar_day_khmer()` | `String` | `"១៥ កើត"` | Formatted lunar day & phase |
| `lunar_month_khmer()` | `&'static str` | `"ពិសាខ"` | Khmer lunar month name |
| `zodiac_khmer()` | `&'static str` | `"ម្សាញ់"` | Khmer animal zodiac name |
| `sak_khmer()` | `&'static str` | `"សប្តស័ក"` | Khmer 10-year era suffix (`ស័ក`) |
| `be_year_khmer()` | `String` | `"២៥៦៨"` | Buddhist Era year in Khmer numerals |
| `be_year` | `i32` | `2568` | Numeric Buddhist Era year |
| `lunar_day` | `LunarDay` | `{ count: 15, phase: Waxing }` | Fortnight day (`1..=15`) & `MoonPhase` |
| `lunar_month` | `LunarMonth` | `LunarMonth::Pisak` | Typed lunar month enum |
| `weekday` | `KhmerWeekday` | `KhmerWeekday::Sunday` | Typed weekday enum |
| `zodiac` | `Zodiac` | `Zodiac::Snake` | Typed 12-animal zodiac enum |
| `sak` | `Sak` | `Sak::Saptasak` | Typed 10-year era suffix enum |
| `days_in_month()` | `u8` | `29` or `30` | Total days in the current lunar month |
| `is_full_moon()` | `bool` | `true` | `true` on `១៥ កើត` |
| `is_new_moon()` | `bool` | `false` | `true` on `១៤ រោច` (29-day) or `១៥ រោច` (30-day) |
| `is_holy_day()` | `bool` | `true` | `true` on Buddhist Holy Days (`ថ្ងៃសីល`) |

### `Chhankitek` Service (`features = ["laravel"]`)

| Method | Signature | Description |
| --- | --- | --- |
| `today()` | `async fn today(&self) -> Result<KhmerLunarDate>` | Converts `laravel::now()` (respects `app.travel(...)` in tests) |
| `from_date(date)` | `async fn from_date(&self, date: Date) -> Result<KhmerLunarDate>` | Converts a civil `Date` (with optional `laravel::cache`) |
| `from_zoned(dt)` | `async fn from_zoned(&self, dt: &ZonedDateTime) -> Result<KhmerLunarDate>` | Converts a `ZonedDateTime` in the configured timezone |
| `from_timestamp(ts)` | `async fn from_timestamp(&self, ts: Timestamp) -> Result<KhmerLunarDate>` | Converts a `Timestamp` in the configured timezone |
| `from_date_range(start, count)` | `fn from_date_range(&self, start: Date, count: usize) -> Result<Vec<(Date, KhmerLunarDate)>>` | Computes `count` consecutive days in O(1) per day |
| `new_year(year)` | `async fn new_year(&self, year: i16) -> Result<KhmerNewYear>` | Computes Khmer New Year (Moha Songkran) moment & duration |
| `visakha_bochea(year)` | `async fn visakha_bochea(&self, year: i16) -> Result<Date>` | Finds Visakha Bochea day for a Gregorian year |
| `Chhankitek::convert_sync(date)` | `fn convert_sync(date: Date) -> Result<KhmerLunarDate>` | Synchronous conversion without external cache |

### Console Commands (`features = ["laravel"]`)

```sh
laravel chhankitek:today
laravel chhankitek:today 2025-05-11
laravel chhankitek:new-year 2026
```

### Error Handling

All fallible functions return `chhankitek::Result<T>` (`std::result::Result<T, ChhankitekError>`). When the `laravel` feature is enabled, `ChhankitekError` derives `laravel::errors::Status` (`422` for invalid timezones or date parsing errors; `500` for internal astronomical lookup failures).

## Caching & Configuration

- **In-Process Year-Anchor Cache (Always On)**: Every year's Khmer New Year and Visakha Bochea anchors are cached in a process-wide `RwLock<HashMap<i16, YearAnchors>>`, making repeated conversions and range scans fast with zero database or network I/O.
- **External `laravel::cache` (Opt-In)**: Set `CHHANKITEK_CACHE_ENABLED=true` to also persist individual date, New Year, and Visakha Bochea lookups in your configured Laravel cache store (Redis, database, etc.).

| Environment Variable | Default | Description |
| --- | --- | --- |
| `CHHANKITEK_TIMEZONE` | `Asia/Phnom_Penh` | IANA timezone used when converting instants (validated at boot) |
| `CHHANKITEK_CACHE_ENABLED` | `false` | Opt-in external `laravel::cache` storage |
| `CHHANKITEK_CACHE_TTL_DAYS` | `365` | Cache TTL in days when external caching is enabled |
| `CHHANKITEK_CACHE_STORE` | *(default store)* | Optional named `laravel::cache` store |

## Understanding the Khmer Calendar

### Lunar Months (`LunarMonth`)

A regular Khmer lunar year has 12 alternating 29-day and 30-day months. In a leap-month year (*Adhikameas*), `អាសាឍ` (`Asadh`) is replaced by two 30-day months: `បឋមាសាឍ` (`Pathamasadh`) and `ទុតិយាសាឍ` (`Tutiyasadh`).

| Index | Enum Variant | Khmer | Days |
| :---: | --- | --- | :---: |
| 0 | `LunarMonth::Migasir` | មិគសិរ | 29 |
| 1 | `LunarMonth::Puss` | បុស្ស | 30 |
| 2 | `LunarMonth::Meak` | មាឃ | 29 |
| 3 | `LunarMonth::Phalkun` | ផល្គុន | 30 |
| 4 | `LunarMonth::Chet` | ចេត្រ | 29 |
| 5 | `LunarMonth::Pisak` | ពិសាខ | 30 |
| 6 | `LunarMonth::Jesth` | ជេស្ឋ | 29 *(30 in LeapDay year)* |
| 7 | `LunarMonth::Asadh` | អាសាឍ | 30 |
| 8 | `LunarMonth::Srap` | ស្រាពណ៍ | 29 |
| 9 | `LunarMonth::Phatrabot` | ភទ្របទ | 30 |
| 10 | `LunarMonth::Assoch` | អស្សុជ | 29 |
| 11 | `LunarMonth::Kadeuk` | កត្តិក | 30 |
| 12 | `LunarMonth::Pathamasadh` | បឋមាសាឍ | 30 *(LeapMonth only)* |
| 13 | `LunarMonth::Tutiyasadh` | ទុតិយាសាឍ | 30 *(LeapMonth only)* |

### Lunar Days, Moon Phases & Buddhist Holy Days (`ថ្ងៃសីល`)

Each lunar month is divided into two fortnights:
- **Waxing (`MoonPhase::Waxing` / `កើត`)**: Days `1` through `15` (`១ កើត` – `១៥ កើត`, full moon).
- **Waning (`MoonPhase::Waning` / `រោច`)**: Days `1` through `14` (29-day month) or `15` (30-day month).

**Buddhist Holy Days (`ថ្ងៃសីល` / Thngai Sil)** occur four times per lunar month (`lunar.is_holy_day()`):
- `៨ កើត` (8th waxing moon)
- `១៥ កើត` (15th waxing / full moon)
- `៨ រោច` (8th waning moon)
- `១៤ រោច` or `១៥ រោច` (last waning day / new moon)

### 12-Year Animal Zodiac (`Zodiac`)

| Index | Variant | Khmer | Index | Variant | Khmer |
| :---: | --- | --- | :---: | --- | --- |
| 0 | `Zodiac::Rat` | ជូត | 6 | `Zodiac::Horse` | មមី |
| 1 | `Zodiac::Ox` | ឆ្លូវ | 7 | `Zodiac::Goat` | មមែ |
| 2 | `Zodiac::Tiger` | ខាល | 8 | `Zodiac::Monkey` | វក |
| 3 | `Zodiac::Rabbit` | ថោះ | 9 | `Zodiac::Rooster` | រកា |
| 4 | `Zodiac::Dragon` | រោង | 10 | `Zodiac::Dog` | ច |
| 5 | `Zodiac::Snake` | ម្សាញ់ | 11 | `Zodiac::Pig` | កុរ |

### 10-Year Era Suffix (`Sak` / `ស័ក`)

Derived from `Jolak Sakaraj % 10`:

`Samridhisak` (សំរឹទ្ធិស័ក, 0) · `Ekasak` (ឯកស័ក, 1) · `Tosak` (ទោស័ក, 2) · `Treisak` (ត្រីស័ក, 3) · `Chatvasak` (ចត្វាស័ក, 4) · `Panchasak` (បញ្ចស័ក, 5) · `Chhasak` (ឆស័ក, 6) · `Saptasak` (សប្តស័ក, 7) · `Atthasak` (អដ្ឋស័ក, 8) · `Noppasak` (នព្វស័ក, 9)

### Leap Years (`LeapType`) & Astronomical Primitives

| `LeapType` | Khmer Term | Months | Days |
| --- | --- | :---: | :---: |
| `LeapType::Regular` | ឆ្នាំធម្មតា | 12 | 354 |
| `LeapType::LeapDay` | ចន្ទ្រាធិមាស (Chhantrea Thimeas) | 12 (`ជេស្ឋ` = 30 days) | 355 |
| `LeapType::LeapMonth` | អធិកមាស (Adhikameas) | 13 (`បឋមាសាឍ` + `ទុតិយាសាឍ`) | 384 |

Low-level Soriyatra calculations (`aharkun`, `aharkun_mod`, `kromthupul`, `avoman`, `bodithey`, `leap_type`, `days_in_khmer_year`, `days_in_lunar_month`, `is_khmer_leap_month`, `is_khmer_leap_day`, `is_khmer_solar_leap`) are also exported at the crate root:

```rust
use chhankitek::{LeapType, days_in_khmer_year, leap_type};

assert_eq!(leap_type(2569), LeapType::LeapDay);
assert_eq!(days_in_khmer_year(2569), 355);
```

## Contributing

Contributions, bug reports, and astronomical verification cases are welcome!

```sh
cargo test --all-features
cargo test --no-default-features
cargo clippy --all-targets --all-features -- -D warnings
cargo doc --all-features --no-deps
```

## License & Credits

MIT. Based on the Khmer Chhankitek astronomical algorithm by **Mr. Phylypo Tum**, [momentkh](https://github.com/ThyrithSor/momentkh), and [asorasoft/chhankitek](https://github.com/putheakhem/chhankitek).
