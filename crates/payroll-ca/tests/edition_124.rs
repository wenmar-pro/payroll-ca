//! The 124th edition (January 1, 2027): one Ontario case worked by hand from the January
//! 2027 text, the 2027 annual maximums in every province, the 2027 BPAF and BPAMB
//! formulas, and the change of edition at the turn of the year.
//!
//! Ontario case: biweekly (P = 26), gross, pensionable and insurable 2,400.00, no
//! year-to-date amounts, no birth date, claim code 1 (TC = BPAF 16,879.00, TCP = Ontario
//! BPA 13,261.00), no additional tax. Pay date 2027-01-15.
//!
//! CPP (Chapter 6): exemption 3,500 / 26 = 134.615 → 134.61 (truncated)
//!   C  = 0.0575 × (2,400.00 − 134.61) = 130.259925 → 130.26
//!   C2 = 0 (pensionable earnings stay below YMPE 76,700)
//! EI (Chapter 7): 0.0164 × 2,400.00 = 39.36
//! F5 = 130.26 × (0.01 / 0.0575) = 22.6539 → 22.65
//! A  = 26 × (2,400.00 − 22.65) = 61,811.10
//!
//! Federal (A ≥ 60,044: R = 0.205, K = 3,903):
//!   K1 = 0.14 × 16,879 = 2,363.06
//!   K2 = 0.14 × (26 × 130.26 × 0.0475/0.0575 = 2,797.758…) + 0.14 × (26 × 39.36 = 1,023.36)
//!      = 391.686… + 143.2704 = 534.96
//!   K4 = min(0.14 × 62,400, 0.14 × 1,540) = 215.60
//!   T3 = 0.205 × 61,811.10 − 3,903 − 2,363.06 − 534.96 − 215.60 = 5,654.6555 → 5,654.66
//!   federal tax per pay = 5,654.66 / 26 = 217.4869 → 217.49
//!
//! Ontario (A ≥ 55,023: V = 0.0915, KP = 2,256):
//!   K1P = 0.0505 × 13,261 = 669.6805 → 669.68
//!   K2P = 0.0505 × (2,797.758… + 1,023.36) = 192.9665 → 192.97
//!   T4  = 0.0915 × 61,811.10 − 2,256 − 669.68 − 192.97 = 2,537.0657 → 2,537.07
//!   V1  = 0 (T4 ≤ 5,940)
//!   V2  = min(600, 450 + 0.25 × (61,811.10 − 48,000)) = 600
//!   S   = max(0, min(2,537.07, 2 × 306 − 2,537.07)) = 0
//!   T2  = 2,537.07 + 600 = 3,137.07; per pay 3,137.07 / 26 = 120.656 → 120.66

use chrono::NaiveDate;
use payroll_ca::rates::{editions, rate_set_for};
use payroll_ca::{Pay, Province, calculate};
use rust_decimal::{Decimal, dec};

const ALL: [Province; 12] = [
    Province::AB,
    Province::BC,
    Province::MB,
    Province::NB,
    Province::NL,
    Province::NS,
    Province::NT,
    Province::NU,
    Province::ON,
    Province::PE,
    Province::SK,
    Province::YT,
];

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn pay_2027(province: Province, gross: Decimal) -> Pay {
    let set = rate_set_for(date(2027, 1, 15)).unwrap();
    Pay {
        pay_date: date(2027, 1, 15),
        province,
        periods_per_year: 26,
        gross_taxable: gross,
        pensionable: gross,
        insurable: gross,
        federal_claim: set.federal.basic_amount,
        provincial_claim: set.province(province).basic_amount,
        ytd_cpp_base_and_first: dec!(0),
        ytd_cpp2: dec!(0),
        ytd_ei: dec!(0),
        ytd_pensionable: dec!(0),
        cpp_exempt: false,
        ei_exempt: false,
        birth_date: None,
        additional_tax: dec!(0),
        rpp_rrsp: dec!(0),
        support: dec!(0),
        union_dues: dec!(0),
        prescribed_zone: dec!(0),
        bonus: dec!(0),
        ytd_bonus: dec!(0),
        ytd_bonus_cpp_additional: dec!(0),
        ytd_qpip: dec!(0),
        ytd_qpip_employer: dec!(0),
        qpip_earnings: None,
        quebec_deductions: dec!(0),
        quebec_additional_tax: dec!(0),
        federal_claim_basic: false,
        provincial_claim_basic: false,
    }
}

fn factor(d: &payroll_ca::Deductions, name: &str) -> Decimal {
    d.factors
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, v)| *v)
        .unwrap_or_else(|| panic!("factor {name} missing"))
}

#[test]
fn ontario_biweekly_2400_worked_by_hand() {
    let d = calculate(&pay_2027(Province::ON, dec!(2400.00))).unwrap();
    assert_eq!(d.cpp, dec!(130.26));
    assert_eq!(d.cpp2, dec!(0));
    assert_eq!(d.ei, dec!(39.36));
    assert_eq!(factor(&d, "F5"), dec!(22.65));
    assert_eq!(factor(&d, "A"), dec!(61811.10));
    assert_eq!(factor(&d, "K1"), dec!(2363.06));
    assert_eq!(factor(&d, "K2"), dec!(534.96));
    assert_eq!(factor(&d, "K4"), dec!(215.60));
    assert_eq!(factor(&d, "T3"), dec!(5654.66));
    assert_eq!(factor(&d, "K1P"), dec!(669.68));
    assert_eq!(factor(&d, "K2P"), dec!(192.97));
    assert_eq!(factor(&d, "T4"), dec!(2537.07));
    assert_eq!(factor(&d, "V2"), dec!(600));
    assert_eq!(factor(&d, "S"), dec!(0));
    assert_eq!(d.federal_tax, dec!(217.49));
    assert_eq!(d.provincial_tax, dec!(120.66));
    assert_eq!(d.total_tax, dec!(338.15));
    assert_eq!(d.employer_ei, dec!(55.10), "1.4 × 39.36 = 55.104");
}

/// A full year of biweekly pays at 4,000.00 (104,000 a year, above YAMPE), carrying the
/// year-to-date figures forward as payroll software would.
#[test]
fn a_full_2027_year_reaches_exactly_the_2027_maximums_in_every_province() {
    for province in ALL {
        let mut pay = pay_2027(province, dec!(4000.00));
        let (mut cpp, mut cpp2, mut ei) = (dec!(0), dec!(0), dec!(0));
        for n in 0..26u32 {
            pay.pay_date = date(2027, 1, 1) + chrono::Days::new(u64::from(n) * 14);
            pay.ytd_cpp_base_and_first = cpp;
            pay.ytd_cpp2 = cpp2;
            pay.ytd_ei = ei;
            pay.ytd_pensionable = dec!(4000.00) * Decimal::from(n);
            let d = calculate(&pay).unwrap();
            assert!(d.federal_tax > dec!(0) && d.provincial_tax >= dec!(0));
            assert_eq!(d.federal_tax + d.provincial_tax, d.total_tax);
            cpp += d.cpp;
            cpp2 += d.cpp2;
            ei += d.ei;
        }
        assert_eq!(cpp, dec!(4209.00), "{province:?} CPP");
        assert_eq!(cpp2, dec!(428.00), "{province:?} CPP2");
        assert_eq!(ei, dec!(1161.12), "{province:?} EI");
    }
}

#[test]
fn the_edition_changes_at_the_turn_of_the_year() {
    let mut pay = pay_2027(Province::ON, dec!(2400.00));
    pay.pay_date = date(2026, 12, 31);
    pay.federal_claim = dec!(16452.00);
    pay.provincial_claim = dec!(12989.00);
    let d2026 = calculate(&pay).unwrap();
    assert_eq!(d2026.cpp, dec!(134.79), "0.0595 × 2,265.39");
    assert_eq!(d2026.ei, dec!(39.12), "0.0163 × 2,400.00");

    pay.pay_date = date(2027, 1, 1);
    let d2027 = calculate(&pay).unwrap();
    assert_eq!(d2027.cpp, dec!(130.26), "0.0575 × 2,265.39");
    assert_eq!(d2027.ei, dec!(39.36), "0.0164 × 2,400.00");

    assert_eq!(rate_set_for(date(2026, 12, 31)).unwrap().edition, 123);
    assert_eq!(rate_set_for(date(2027, 1, 1)).unwrap().edition, 124);
}

#[test]
fn editions_are_contiguous_and_in_order() {
    let all = editions();
    for pair in all.windows(2) {
        assert_eq!(pair[0].edition + 1, pair[1].edition);
        assert_eq!(pair[0].valid_until.succ_opt(), Some(pair[1].effective));
    }
}

#[test]
fn every_jurisdiction_is_in_both_editions_with_ascending_brackets() {
    for set in editions() {
        for province in ALL {
            let j = set.province(province);
            assert_eq!(
                j.brackets[0].threshold,
                dec!(0),
                "{} {province:?}",
                set.edition
            );
            assert!(
                j.brackets
                    .windows(2)
                    .all(|b| b[0].threshold < b[1].threshold && b[0].rate < b[1].rate),
                "{} {province:?}",
                set.edition
            );
        }
    }
}

#[test]
fn bpaf_2027() {
    let set = rate_set_for(date(2027, 6, 1)).unwrap();
    assert_eq!(
        set.federal_basic_personal_amount(dec!(50000)),
        dec!(16879.00)
    );
    assert_eq!(
        set.federal_basic_personal_amount(dec!(186157)),
        dec!(16879.00)
    );
    // 16,879 − (200,000 − 186,157) × (1,665 / 79,046) = 16,587.4154…
    assert_eq!(
        set.federal_basic_personal_amount(dec!(200000)),
        dec!(16587.42)
    );
    assert_eq!(
        set.federal_basic_personal_amount(dec!(225680)),
        dec!(16046.50)
    );
    assert_eq!(
        set.federal_basic_personal_amount(dec!(265203)),
        dec!(15214.00)
    );
    assert_eq!(
        set.federal_basic_personal_amount(dec!(900000)),
        dec!(15214.00)
    );
}

#[test]
fn bpaf_2026_is_unchanged() {
    let set = rate_set_for(date(2026, 8, 1)).unwrap();
    assert_eq!(
        set.federal_basic_personal_amount(dec!(181440)),
        dec!(16452.00)
    );
    assert_eq!(
        set.federal_basic_personal_amount(dec!(258482)),
        dec!(14829.00)
    );
}

#[test]
fn bpamb_2027() {
    let set = rate_set_for(date(2027, 6, 1)).unwrap();
    assert_eq!(
        set.manitoba_basic_personal_amount(dec!(200000)),
        dec!(15780.00)
    );
    assert_eq!(
        set.manitoba_basic_personal_amount(dec!(300000)),
        dec!(7890.00)
    );
    assert_eq!(set.manitoba_basic_personal_amount(dec!(400000)), dec!(0.00));
}

#[test]
fn claim_code_1_credits_match_table_8_9_onwards() {
    // Column "Option 1, K1" of claim code 1 in each 2027 claim-code CSV equals the lowest
    // rate × the basic amount, which checks every lowest rate and basic amount together.
    let set = rate_set_for(date(2027, 1, 1)).unwrap();
    let k1 = |j: &payroll_ca::rates::Jurisdiction| {
        // Half up, as T4127 rounds (NL: 0.087 × 15,495 = 1,348.065 → 1,348.07).
        (j.lowest_rate() * j.basic_amount)
            .round_dp_with_strategy(2, rust_decimal::RoundingStrategy::MidpointAwayFromZero)
    };
    assert_eq!(k1(&set.federal), dec!(2363.06));
    let expected = [
        (Province::AB, dec!(1858.00)),
        (Province::BC, dec!(740.10)),
        (Province::MB, dec!(1704.24)),
        (Province::NB, dec!(1317.79)),
        (Province::NL, dec!(1348.07)),
        (Province::NS, dec!(1085.57)),
        (Province::NT, dec!(1101.65)),
        (Province::NU, dec!(806.80)),
        (Province::ON, dec!(669.68)),
        (Province::PE, dec!(1425.00)),
        (Province::SK, dec!(2248.16)),
        (Province::YT, dec!(1080.26)),
    ];
    for (province, want) in expected {
        assert_eq!(k1(set.province(province)), want, "{province:?}");
    }
}
