<div align="center">

# Chhankitek

Khmer Lunar Calendar (**ចន្ទគតិ**) for Rust and **Laravel for Rust** (`laravel-rust`).

[![Crates.io](https://img.shields.io/crates/v/chhankitek.svg)](https://crates.io/crates/chhankitek)
[![Docs.rs](https://docs.rs/chhankitek/badge.svg)](https://docs.rs/chhankitek)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/putheakhem/chhankitek-rust/blob/main/LICENSE)

</div>

## Documentation

Full API documentation is available on [docs.rs/chhankitek](https://docs.rs/chhankitek).

## Installation

### Laravel for Rust

```sh
cargo add chhankitek
```

If you also want MiniJinja template filters (`chhankitek` and `khmer_number`):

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

```toml
[dependencies]
chhankitek = { version = "0.2", default-features = false, features = ["serde"] }
```

| Feature | Default | Description |
| --- | :---: | --- |
| `laravel` | Yes | Service provider, config, `Inject<Chhankitek>`, cache support, and CLI commands |
| `serde` | Yes | `Serialize` / `Deserialize` for JSON and Inertia props |
| `minijinja` | No | `chhankitek` and `khmer_number` template filters |

## Usage

### Convert a Date

```rust
use chhankitek::prelude::*;
use jiff::civil::date;

let lunar = date(2025, 5, 11).to_khmer_lunar_date().unwrap();

assert_eq!(
    lunar.to_string(),
    "ថ្ងៃអាទិត្យ ១៥ កើត ខែពិសាខ ឆ្នាំម្សាញ់ សប្តស័ក ពុទ្ធសករាជ ២៥៦៨"
);
assert_eq!(lunar.lunar_month, LunarMonth::Pisak);
assert_eq!(lunar.zodiac, Zodiac::Snake);
assert_eq!(lunar.be_year, 2568);
assert!(lunar.is_holy_day());
```

When converting a `Timestamp` or `ZonedDateTime`, `chhankitek` converts it to `Asia/Phnom_Penh` automatically so near-midnight UTC timestamps resolve to the right Cambodian day.

### In a Laravel for Rust Handler

```rust,ignore
use chhankitek::prelude::*;
use laravel::container::Inject;
use laravel::prelude::*;

pub async fn show(chhankitek: Inject<Chhankitek>) -> laravel::Result<Json<KhmerLunarDate>> {
    let today = chhankitek.today().await?;

    Ok(Json(today))
}
```

For monthly or yearly calendar grids, use `from_date_range` (or `chhankitek::month_dates`) to compute consecutive days in O(1) per day:

```rust,ignore
let days = chhankitek.from_date_range(date(2026, 4, 1), 30)?;
```

### Khmer New Year & Lunar Festivals

```rust
use chhankitek::{khmer_new_year, meak_bochea, pchum_ben, visakha_bochea, water_festival};

let new_year = khmer_new_year(2026).unwrap(); // 2026-04-14 10:48 +07 (3 days)
let visakha = visakha_bochea(2025).unwrap();  // 2025-05-11
let meak = meak_bochea(2025).unwrap();        // ១៥ កើត ខែមាឃ
let pchum = pchum_ben(2025).unwrap();         // ១៥ រោច ខែភទ្របទ
let water = water_festival(2025).unwrap();    // 3 days in ខែកត្តិក
```

### Khmer Numerals & Solar Months

```rust
use chhankitek::prelude::*;

assert_eq!(2569.to_khmer_numerals(), "២៥៦៩");
assert_eq!("2026-04-14".to_khmer_numerals(), "២០២៦-០៤-១៤");
assert_eq!(SolarMonth::April.as_khmer(), "មេសា");
```

### MiniJinja Filters (`features = ["minijinja"]`)

```html
<p>{{ post.created_at|chhankitek }}</p>
<p>ពុទ្ធសករាជ {{ year|khmer_number }}</p>
```

### Console Commands

```sh
laravel chhankitek:today
laravel chhankitek:today 2025-05-11
laravel chhankitek:new-year 2026
```

## Configuration

| Environment Variable | Default | Description |
| --- | --- | --- |
| `CHHANKITEK_TIMEZONE` | `Asia/Phnom_Penh` | Timezone used when converting instants (validated at boot) |
| `CHHANKITEK_CACHE_ENABLED` | `false` | Opt-in external `laravel::cache` storage (in-process caching is always on) |
| `CHHANKITEK_CACHE_TTL_DAYS` | `365` | Cache TTL in days when external caching is enabled |
| `CHHANKITEK_CACHE_STORE` | *(default store)* | Optional named `laravel::cache` store |

## License

MIT. Based on the Khmer Chhankitek algorithm by **Mr. Phylypo Tum**, [momentkh](https://github.com/ThyrithSor/momentkh), and [asorasoft/chhankitek](https://github.com/putheakhem/chhankitek).
