#![cfg(feature = "laravel")]

use chhankitek::{Chhankitek, ChhankitekConfig, ChhankitekServiceProvider};
use jiff::civil::date;
use laravel::cache;
use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::testing::prelude::*;

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(ChhankitekServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/lunar", async |chhankitek: Inject<Chhankitek>| -> laravel::Result<Json<chhankitek::KhmerLunarDate>> {
                    let lunar = chhankitek.from_date(date(2025, 5, 11)).await?;
                    Ok(Json(lunar))
                });
                route.get("/today", async |chhankitek: Inject<Chhankitek>| -> laravel::Result<String> {
                    Ok(chhankitek.today().await?.to_string())
                });
            });
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn injects_service_and_skips_external_cache_by_default(
    app: Application,
) -> laravel::Result<()> {
    let response = app.get("/lunar").await;

    response.assert_ok();
    let body: serde_json::Value = response.json();
    assert_eq!(body["be_year"], 2568);
    assert_eq!(body["lunar_month"], "Pisak");

    assert!(!cache::has("chhankitek:lunar:2025-05-11").await?);

    Ok(())
}

#[laravel::test]
async fn enabling_cache_via_env_stores_in_laravel_cache() -> laravel::Result<()> {
    let app = configure()
        .with_envs([("CHHANKITEK_CACHE_ENABLED", "true")])
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/is-cached", async || -> laravel::Result<String> {
                    Ok(cache::has("chhankitek:lunar:2025-05-11").await?.to_string())
                });
            });
        })
        .create();

    app.get("/lunar").await.assert_ok();
    let response = app.get("/is-cached").await;
    response.assert_ok();
    assert_eq!(response.text(), "true");

    Ok(())
}

#[laravel::test(app = create)]
async fn respects_laravel_time_travel_for_today(app: Application) -> laravel::Result<()> {
    let visakha_utc: jiff::Timestamp = "2025-05-11T05:00:00Z".parse().unwrap();
    app.travel_to(visakha_utc);

    let response = app.get("/today").await;
    response.assert_ok();
    assert_eq!(
        response.text(),
        "ថ្ងៃអាទិត្យ ១៥ កើត ខែពិសាខ ឆ្នាំម្សាញ់ សប្តស័ក ពុទ្ធសករាជ ២៥៦៨"
    );

    Ok(())
}

#[laravel::test]
async fn invalid_timezone_fails_application_boot() {
    let error = configure()
        .with_config(|config, _| {
            config.section_mut::<ChhankitekConfig>().timezone = "Invalid/Zone".to_owned();
        })
        .create()
        .boot()
        .await
        .expect_err("booting with an invalid timezone should fail")
        .to_string();

    assert!(error.contains("Invalid/Zone"));
}

#[laravel::test(app = create)]
async fn console_commands_output_lunar_date_and_new_year(app: Application) {
    app.command("chhankitek:today 2025-05-11")
        .await
        .assert_successful()
        .assert_output_contains("ថ្ងៃអាទិត្យ ១៥ កើត ខែពិសាខ ឆ្នាំម្សាញ់ សប្តស័ក ពុទ្ធសករាជ ២៥៦៨");

    app.command("chhankitek:new-year 2026")
        .await
        .assert_successful()
        .assert_output_contains("2026-04-14 10:48");
}

#[cfg(feature = "minijinja")]
#[laravel::test]
async fn minijinja_filters_render_lunar_dates_and_khmer_numerals() -> laravel::Result<()> {
    let app = configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/template", async || -> laravel::Result<String> {
                    let mut env = laravel::view::minijinja::Environment::new();
                    chhankitek::laravel::minijinja::register_filters(
                        &mut env,
                        chhankitek::PHNOM_PENH_TZ.to_owned(),
                    );
                    env.add_template("demo", "{{ dt|chhankitek }} | {{ num|khmer_number }}")?;
                    let rendered =
                        env.get_template("demo")?
                            .render(laravel::view::minijinja::context! {
                                dt => "2025-05-11",
                                num => 2569,
                            })?;
                    Ok(rendered)
                });
            });
        })
        .create();

    let response = app.get("/template").await;
    response.assert_ok();
    assert_eq!(
        response.text(),
        "ថ្ងៃអាទិត្យ ១៥ កើត ខែពិសាខ ឆ្នាំម្សាញ់ សប្តស័ក ពុទ្ធសករាជ ២៥៦៨ | ២៥៦៩"
    );

    Ok(())
}
