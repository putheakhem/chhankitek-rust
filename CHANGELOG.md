# Changelog

All notable changes to `chhankitek` will be documented in this file.

## [0.3.1] - 2026-12-13

### Changed
- Expanded `README.md` and crate-level `docs.rs` documentation with requirements, feature flags, pure Rust and Laravel for Rust examples, full API reference tables, caching/configuration guide, and Khmer Lunar Calendar reference tables.

## [0.3.0] - 2026-12-10

### Changed
- Upgraded `laravel-rust` dependency from `0.2` to `0.3`.

## [0.2.0] - 2026-12-04

### Changed
- Upgraded `laravel-rust` dependency from `0.1` to `0.2`.

## [0.1.0] - 2026-12-03

### Added
- Strongly-typed Khmer Lunar Calendar (Chhankitek) domain model: `LunarMonth`, `SolarMonth`, `MoonPhase`, `KhmerWeekday`, `Zodiac`, `Sak`, `LeapType`, `LunarDay`, `KhmerLunarDate`, `KhmerNewYear`, and `SoriyatraLerngSak`.
- Fast calendar calculations (`to_khmer_lunar_date`, `to_khmer_lunar_dates`, `month_dates`, `khmer_new_year`, `visakha_bochea`, `meak_bochea`, `pchum_ben`, `water_festival`) with in-process year-anchor caching.
- `KhmerDateExt` extension trait for `jiff` (`ZonedDateTime`, `Timestamp`, `civil::Date`) and `ToKhmerNumerals` for integers and strings.
- Holy day and moon phase helpers on `KhmerLunarDate`: `is_holy_day()`, `is_full_moon()`, `is_new_moon()`, and `days_in_month()`.
- Laravel for Rust (`laravel-rust` 0.1) integration behind the default `laravel` feature: `ChhankitekServiceProvider`, `ChhankitekConfig`, injectable `Chhankitek` service, `chhankitek:today` and `chhankitek:new-year` console commands, and opt-in `minijinja` template filters.
