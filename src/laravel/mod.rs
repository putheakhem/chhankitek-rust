pub mod commands;
#[cfg(feature = "minijinja")]
pub mod minijinja;

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan, ZonedDateTime};
use laravel::cache;
use laravel::config::{Config, Env, Section};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::calendar::{self, KhmerNewYear, PHNOM_PENH_TZ};
use crate::error::Result;
use crate::types::KhmerLunarDate;

/// Configuration section for the Chhankitek Laravel package.
///
/// Environment variables:
/// - `CHHANKITEK_TIMEZONE` — IANA timezone used when converting instants (default: `"Asia/Phnom_Penh"`)
/// - `CHHANKITEK_CACHE_ENABLED` — whether to also cache lookups in `laravel::cache` (default: `false`;
///   in-process year-anchor caching is always active and avoids database/network round-trips)
/// - `CHHANKITEK_CACHE_TTL_DAYS` — cache TTL in days when external caching is enabled (default: `365`)
/// - `CHHANKITEK_CACHE_STORE` — optional named cache store (uses the app's default store when unset)
#[derive(Debug, Clone, Section)]
pub struct ChhankitekConfig {
    #[env("CHHANKITEK_TIMEZONE", default = PHNOM_PENH_TZ.to_string())]
    pub timezone: String,
    #[env("CHHANKITEK_CACHE_ENABLED", default = false)]
    pub cache_enabled: bool,
    #[env("CHHANKITEK_CACHE_TTL_DAYS", default = 365)]
    pub cache_ttl_days: i64,
    #[env("CHHANKITEK_CACHE_STORE")]
    pub cache_store: Option<String>,
}

/// Laravel for Rust service provider for Chhankitek.
///
/// Register it in your application's `src/app.rs`:
///
/// ```rust,ignore
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(chhankitek::ChhankitekServiceProvider);
///     })
/// ```
pub struct ChhankitekServiceProvider;

impl ServiceProvider for ChhankitekServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(async |app| {
            let config = app.config().section::<ChhankitekConfig>().clone();

            Ok(Chhankitek::new(config))
        });

        app.discover(env!("CARGO_CRATE_NAME"));

        #[cfg(feature = "minijinja")]
        {
            let timezone = app.config().section::<ChhankitekConfig>().timezone.clone();
            app.views().minijinja(move |env| {
                minijinja::register_filters(env, timezone.clone());
            });
        }
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let config = app.config().section::<ChhankitekConfig>();
        calendar::load_tz(&config.timezone)?;

        Ok(())
    }
}

/// Injectable Laravel service for Khmer Lunar Calendar conversions.
#[derive(Debug, Clone)]
pub struct Chhankitek {
    config: ChhankitekConfig,
    tz: Option<TimeZone>,
}

impl Chhankitek {
    /// Create a new service instance from a [`ChhankitekConfig`].
    #[must_use]
    pub fn new(config: ChhankitekConfig) -> Self {
        let tz = calendar::load_tz(&config.timezone).ok();
        Self { config, tz }
    }

    /// Return the active configuration.
    #[must_use]
    pub fn config(&self) -> &ChhankitekConfig {
        &self.config
    }

    /// Convert the current application time (`laravel::now()`) into a [`KhmerLunarDate`].
    ///
    /// Respects `app.travel(...)` in tests and uses the configured timezone.
    pub async fn today(&self) -> laravel::Result<KhmerLunarDate> {
        self.from_zoned(&laravel::now()).await
    }

    /// Convert a [`ZonedDateTime`] into a [`KhmerLunarDate`] in the configured timezone.
    pub async fn from_zoned(&self, target: &ZonedDateTime) -> laravel::Result<KhmerLunarDate> {
        let tz = self.resolve_tz()?;
        let date = target.with_time_zone(tz).date();

        self.from_date(date).await
    }

    /// Convert a [`Timestamp`] into a [`KhmerLunarDate`] in the configured timezone.
    pub async fn from_timestamp(&self, target: Timestamp) -> laravel::Result<KhmerLunarDate> {
        let tz = self.resolve_tz()?;
        let date = ZonedDateTime::new(target, tz).date();

        self.from_date(date).await
    }

    /// Convert a Gregorian civil [`Date`] into a [`KhmerLunarDate`], optionally caching
    /// via `laravel::cache` when `CHHANKITEK_CACHE_ENABLED=true`.
    pub async fn from_date(&self, date: Date) -> laravel::Result<KhmerLunarDate> {
        self.remember(&format!("chhankitek:lunar:{date}"), || {
            calendar::to_khmer_lunar_date(date)
        })
        .await
    }

    /// Compute the Khmer New Year (Moha Songkran) for a Gregorian year.
    pub async fn new_year(&self, gregorian_year: i16) -> laravel::Result<KhmerNewYear> {
        self.remember(&format!("chhankitek:new_year:{gregorian_year}"), || {
            calendar::khmer_new_year(gregorian_year)
        })
        .await
    }

    /// Find Visakha Bochea day for a Gregorian year.
    pub async fn visakha_bochea(&self, gregorian_year: i16) -> laravel::Result<Date> {
        self.remember(&format!("chhankitek:visakha:{gregorian_year}"), || {
            calendar::visakha_bochea(gregorian_year)
        })
        .await
    }

    /// Convert `count` consecutive Gregorian civil dates starting at `start` in O(1) per day.
    ///
    /// Computed directly in memory using the in-process year anchor cache, avoiding per-day
    /// cache store round-trips for monthly and yearly calendar grids.
    pub fn from_date_range(
        &self,
        start: Date,
        count: usize,
    ) -> Result<Vec<(Date, KhmerLunarDate)>> {
        calendar::to_khmer_lunar_dates(start, count)
    }

    /// Synchronous conversion helper without external cache.
    pub fn convert_sync(date: Date) -> Result<KhmerLunarDate> {
        calendar::to_khmer_lunar_date(date)
    }

    fn resolve_tz(&self) -> Result<TimeZone> {
        match &self.tz {
            Some(tz) => Ok(tz.clone()),
            None => calendar::load_tz(&self.config.timezone),
        }
    }

    async fn remember<T, F>(&self, key: &str, compute: F) -> laravel::Result<T>
    where
        T: Serialize + DeserializeOwned + Send + Sync + 'static,
        F: FnOnce() -> Result<T>,
    {
        if !self.config.cache_enabled {
            return Ok(compute()?);
        }

        let ttl = self.config.cache_ttl_days.max(1).days();

        if let Some(store_name) = self.config.cache_store.as_deref() {
            let store = cache::store(store_name)?;
            store.remember(key, ttl, async || Ok(compute()?)).await
        } else {
            cache::remember(key, ttl, async || Ok(compute()?)).await
        }
    }
}
