use std::collections::BTreeSet;

use chhankitek::prelude::*;
use chhankitek::{
    SoriyatraLerngSak, find_lunar_date, khmer_new_year, to_khmer_numerals, trim_khmer_number,
};
use jiff::civil::date;
use jiff::{Timestamp, ToSpan};

#[test]
fn resolves_visakha_bochea_2025_and_advances_be_year_next_day() {
    let visakha = date(2025, 5, 11).to_khmer_lunar_date().unwrap();

    assert_eq!(visakha.weekday, KhmerWeekday::Sunday);
    assert_eq!(visakha.day_of_week(), "អាទិត្យ");
    assert_eq!(visakha.lunar_day_khmer(), "១៥ កើត");
    assert_eq!(visakha.lunar_month, LunarMonth::Pisak);
    assert_eq!(visakha.lunar_month_khmer(), "ពិសាខ");
    assert_eq!(visakha.zodiac, Zodiac::Snake);
    assert_eq!(visakha.zodiac_khmer(), "ម្សាញ់");
    assert_eq!(visakha.sak, Sak::Saptasak);
    assert_eq!(visakha.sak_khmer(), "សប្តស័ក");
    assert_eq!(visakha.be_year, 2568);
    assert_eq!(visakha.be_year_khmer(), "២៥៦៨");
    assert_eq!(
        visakha.to_string(),
        "ថ្ងៃអាទិត្យ ១៥ កើត ខែពិសាខ ឆ្នាំម្សាញ់ សប្តស័ក ពុទ្ធសករាជ ២៥៦៨"
    );

    let next_day = date(2025, 5, 12).to_khmer_lunar_date().unwrap();
    assert_eq!(next_day.be_year, 2569);
    assert_eq!(next_day.be_year_khmer(), "២៥៦៩");
}

#[test]
fn converts_utc_timestamp_to_phnom_penh_date() {
    // 2025-05-10 18:00 UTC is 2025-05-11 01:00 in Asia/Phnom_Penh (UTC+7).
    let ts: Timestamp = "2025-05-10T18:00:00Z".parse().unwrap();
    let lunar = ts.to_khmer_lunar_date().unwrap();

    assert_eq!(lunar.lunar_month, LunarMonth::Pisak);
    assert_eq!(lunar.lunar_day_khmer(), "១៥ កើត");
}

#[test]
fn resolves_khmer_new_year_dates() {
    let cases = [
        (2024, "2024-04-13"),
        (2025, "2025-04-14"),
        (2007, "2007-04-14"),
        (2026, "2026-04-14"),
        (1988, "1988-04-13"),
        (2148, "2148-04-16"),
    ];

    for (year, expected) in cases {
        let ny = khmer_new_year(year).unwrap();
        assert_eq!(
            ny.moment.strftime("%Y-%m-%d").to_string(),
            expected,
            "year {year}"
        );
    }
}

#[test]
fn places_lerng_sak_on_the_last_day_of_new_year() {
    for year in [2007, 2024, 2025, 2026, 2027, 2148] {
        let ny = khmer_new_year(year).unwrap();
        let info = SoriyatraLerngSak::new((year as i32 + 544) - 1182).unwrap();
        let last_day = ny
            .moment
            .date()
            .checked_add((ny.days as i64 - 1).days())
            .unwrap();
        let actual = find_lunar_date(last_day).unwrap();

        assert_eq!(actual.day, info.lunar_date_lerng_sak.day, "year {year}");
        assert_eq!(actual.month, info.lunar_date_lerng_sak.month, "year {year}");
    }
}

#[test]
fn reports_moha_songkran_time_in_phnom_penh() {
    let cases = [
        (2028, "2028-04-13 23:12"),
        (2029, "2029-04-14 05:36"),
        (2026, "2026-04-14 10:48"),
    ];

    for (year, expected) in cases {
        let ny = khmer_new_year(year).unwrap();
        assert_eq!(
            ny.moment.strftime("%Y-%m-%d %H:%M").to_string(),
            expected,
            "year {year}"
        );
    }
}

#[test]
fn resolves_years_on_angsar_boundary_libda_zero() {
    let cases = [
        (1974, "1974-04-13 00:00"),
        (2032, "2032-04-13 00:00"),
        (2117, "2117-04-15 00:00"),
        (2175, "2175-04-16 00:00"),
    ];

    for (year, expected) in cases {
        let ny = khmer_new_year(year).unwrap();
        assert_eq!(
            ny.moment.strftime("%Y-%m-%d %H:%M").to_string(),
            expected,
            "year {year}"
        );
    }
}

#[test]
fn resolves_every_year_between_1900_and_2200_with_sidereal_spacing() {
    let known_libda_zero = [
        1916, 1917, 1974, 1975, 2032, 2033, 2059, 2060, 2117, 2118, 2175, 2176,
    ];

    let mut previous: Option<jiff::Timestamp> = None;

    for year in 1900..=2200 {
        let ny = khmer_new_year(year).unwrap();
        let ts = ny.moment.timestamp();

        if let Some(prev) = previous
            && !known_libda_zero.contains(&year)
        {
            let gap_days = (ts.as_second() - prev.as_second()) as f64 / 86_400.0;
            assert!(
                (365.15..=365.35).contains(&gap_days),
                "unexpected sidereal gap in {year}: {gap_days:.2} days"
            );
        }

        previous = Some(ts);
    }
}

#[test]
fn resolves_new_year_spot_values_2051_to_2090() {
    let mut month_days = BTreeSet::new();

    for year in 2051..=2090 {
        let ny = khmer_new_year(year).unwrap();
        let md = ny.moment.strftime("%m-%d").to_string();
        month_days.insert(md);
    }

    assert_eq!(
        month_days.into_iter().collect::<Vec<_>>(),
        vec!["04-14".to_owned(), "04-15".to_owned()]
    );

    assert_eq!(
        khmer_new_year(2051)
            .unwrap()
            .moment
            .strftime("%Y-%m-%d")
            .to_string(),
        "2051-04-14"
    );
    assert_eq!(
        khmer_new_year(2059)
            .unwrap()
            .moment
            .strftime("%Y-%m-%d")
            .to_string(),
        "2059-04-14"
    );
    assert_eq!(
        khmer_new_year(2063)
            .unwrap()
            .moment
            .strftime("%Y-%m-%d")
            .to_string(),
        "2063-04-15"
    );
    assert_eq!(
        khmer_new_year(2074)
            .unwrap()
            .moment
            .strftime("%Y-%m-%d")
            .to_string(),
        "2074-04-14"
    );
    assert_eq!(
        khmer_new_year(2090)
            .unwrap()
            .moment
            .strftime("%Y-%m-%d")
            .to_string(),
        "2090-04-15"
    );
}

#[test]
fn converts_khmer_numerals_and_trims_zero_width_chars() {
    assert_eq!(1_234_567_890_u64.to_khmer_numerals(), "១២៣៤៥៦៧៨៩០");
    assert_eq!("2026".to_khmer_numerals(), "២០២៦");
    assert_eq!(0.to_khmer_numerals(), "០");
    assert_eq!(5.to_khmer_numerals(), "៥");
    assert_eq!(to_khmer_numerals("\u{200B} 12 \u{FEFF}"), "១២");
    assert_eq!(
        trim_khmer_number("\u{FEFF} \u{200B}០១២\u{200B} \u{FEFF}"),
        "០១២"
    );
    assert_eq!(trim_khmer_number(" ០១ ២ "), "០១ ២");
}

#[cfg(feature = "serde")]
#[test]
fn serializes_khmer_lunar_date_to_json() {
    let lunar = date(2025, 5, 11).to_khmer_lunar_date().unwrap();
    let json = serde_json::to_value(lunar).unwrap();

    assert_eq!(json["be_year"], 2568);
    assert_eq!(json["lunar_month"], "Pisak");
    assert_eq!(json["zodiac"], "Snake");
}

#[test]
fn range_calculation_matches_single_day_across_year_and_leap_boundaries() {
    let range = chhankitek::to_khmer_lunar_dates(date(2025, 1, 1), 420).unwrap();
    assert_eq!(range.len(), 420);

    for (d, fast_lunar) in range {
        let single = chhankitek::to_khmer_lunar_date(d).unwrap();
        assert_eq!(fast_lunar, single, "mismatch on {d}");
    }
}

#[test]
fn handles_dates_before_1900_epoch_without_underflow() {
    let dec31 = chhankitek::to_khmer_lunar_date(date(1899, 12, 31)).unwrap();
    let jan01 = chhankitek::to_khmer_lunar_date(date(1900, 1, 1)).unwrap();

    assert!(dec31.lunar_day.count >= 1 && dec31.lunar_day.count <= 15);
    assert_eq!(jan01.lunar_month, LunarMonth::Puss);
    assert_eq!(jan01.lunar_day.count, 1);
    assert_eq!(jan01.lunar_day.phase, MoonPhase::Waxing);
}

#[test]
fn resolves_holy_days_solar_months_and_lunar_festivals() {
    let visakha = date(2025, 5, 11).to_khmer_lunar_date().unwrap();
    assert!(visakha.is_full_moon());
    assert!(visakha.is_holy_day());
    assert!(!visakha.is_new_moon());

    assert_eq!(SolarMonth::from_number(4), Some(SolarMonth::April));
    assert_eq!(SolarMonth::April.as_khmer(), "មេសា");
    assert_eq!(SolarMonth::April.as_english(), "April");

    let meak = chhankitek::meak_bochea(2025).unwrap();
    let meak_lunar = meak.to_khmer_lunar_date().unwrap();
    assert_eq!(meak_lunar.lunar_month, LunarMonth::Meak);
    assert!(meak_lunar.is_full_moon());

    let pchum = chhankitek::pchum_ben(2025).unwrap();
    let pchum_lunar = pchum.to_khmer_lunar_date().unwrap();
    assert_eq!(pchum_lunar.lunar_month, LunarMonth::Phatrabot);
    assert!(pchum_lunar.is_new_moon());

    let water = chhankitek::water_festival(2025).unwrap();
    assert_eq!(
        water[0].to_khmer_lunar_date().unwrap().lunar_month,
        LunarMonth::Kadeuk
    );
    assert!(water[1].to_khmer_lunar_date().unwrap().is_full_moon());
}
