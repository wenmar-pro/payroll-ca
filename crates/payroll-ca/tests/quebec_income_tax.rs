//! Quebec income tax in `provincial_tax`, by Revenu Québec's TP-1015.F-V (2026-01 and
//! 2027-01), section 2.1.1, regular payments. The 2027 tests are at the end of the file.
//!
//! Base case, Revenu Québec's Appendix 1: gross 4,000.00 every two weeks (P = 26), RPP
//! 200.00 per pay, E = 21,830.
//!
//! Last 4 pay periods of the appendix (QPP and QPP2 at their maximums, so CSA = 0):
//!
//! H = min(0.06 × 4,000, 1,450 / 26 = 55.769...) = 55.77
//! I = 26 × (4,000 − 200 − 55.77 − 0) = 97,349.98 (T = 0.19, K = 2,717)
//! Y = 0.19 × 97,349.98 − 2,717 − 0.14 × 21,830 = 12,723.30
//! A = 12,723.30 / 26 = 489.357... → 489.36
//!
//! First pay periods, without the appendix's labour-fund shares (Q and Q1 are not inputs):
//!
//! C   = 0.063 × (4,000 − 134.61) = 243.5196 → 243.52
//! CSA = 243.52 × (0.01 / 0.063) = 38.654 → 38.65
//! I   = 26 × (4,000 − 200 − 55.77 − 38.65) = 96,345.08
//! Y   = 0.19 × 96,345.08 − 2,717 − 3,056.20 = 12,532.37
//! A   = 12,532.37 / 26 = 482.014... → 482.01

use chrono::NaiveDate;
use payroll_ca::{Deductions, Error, Pay, Province, calculate, calculate_federal};
use rust_decimal::{Decimal, dec};

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn first_pays() -> Pay {
    Pay {
        pay_date: date(2026, 12, 11),
        province: Province::QC,
        periods_per_year: 26,
        gross_taxable: dec!(4000.00),
        pensionable: dec!(4000.00),
        insurable: dec!(4000.00),
        federal_claim: dec!(16452.00),
        provincial_claim: dec!(21830.00),
        ytd_cpp_base_and_first: dec!(0),
        ytd_cpp2: dec!(0),
        ytd_ei: dec!(0),
        ytd_pensionable: dec!(0),
        cpp_exempt: false,
        ei_exempt: false,
        birth_date: None,
        additional_tax: dec!(0),
        rpp_rrsp: dec!(200.00),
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

/// The appendix's last 4 pay periods: QPP and QPP2 are at their 2026 maximums.
fn last_pays() -> Pay {
    Pay {
        ytd_cpp_base_and_first: dec!(4479.30),
        ytd_cpp2: dec!(416.00),
        ytd_pensionable: dec!(88000.00),
        ..first_pays()
    }
}

fn factor(d: &Deductions, name: &str) -> Decimal {
    d.factors
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, v)| *v)
        .unwrap_or_else(|| panic!("factor {name} missing"))
}

#[test]
fn revenu_quebec_appendix_1_last_pay_periods() {
    let d = calculate(&last_pays()).unwrap();
    assert_eq!(d.cpp, dec!(0));
    assert_eq!(d.cpp2, dec!(0));
    assert_eq!(factor(&d, "Q:H"), dec!(55.77));
    assert_eq!(factor(&d, "Q:CSA"), dec!(0));
    assert_eq!(factor(&d, "Q:I"), dec!(97349.98));
    assert_eq!(factor(&d, "Q:T"), dec!(0.19));
    assert_eq!(factor(&d, "Q:K"), dec!(2717));
    assert_eq!(factor(&d, "Q:E"), dec!(21830));
    assert_eq!(factor(&d, "Q:Y"), dec!(12723.30));
    assert_eq!(factor(&d, "Q:A"), dec!(489.36));
    assert_eq!(d.provincial_tax, dec!(489.36));
}

#[test]
fn revenu_quebec_appendix_1_first_pay_periods() {
    let d = calculate(&first_pays()).unwrap();
    assert_eq!(d.cpp, dec!(243.52));
    assert_eq!(factor(&d, "Q:CSA"), dec!(38.65));
    assert_eq!(factor(&d, "Q:I"), dec!(96345.08));
    assert_eq!(factor(&d, "Q:Y"), dec!(12532.37));
    assert_eq!(d.provincial_tax, dec!(482.01));
}

#[test]
fn the_personal_credits_round_to_the_dollar() {
    let expected = calculate(&last_pays()).unwrap();
    let mut pay = last_pays();
    pay.provincial_claim = dec!(21830.49);
    assert_eq!(calculate(&pay).unwrap(), expected);

    pay.provincial_claim = dec!(21830.50);
    let d = calculate(&pay).unwrap();
    assert_eq!(factor(&d, "Q:E"), dec!(21831));
    assert_eq!(factor(&d, "Q:Y"), dec!(12723.16));
}

/// One pay a year with nothing deducted but H = 1,450, so I = gross − 1,450.
fn annual(gross: Decimal) -> Deductions {
    let mut pay = first_pays();
    pay.periods_per_year = 1;
    pay.gross_taxable = gross;
    pay.rpp_rrsp = dec!(0);
    pay.cpp_exempt = true;
    calculate(&pay).unwrap()
}

#[test]
fn each_bracket_has_its_rate_and_constant() {
    // A threshold is in the bracket below it ("not more than").
    for (i, rate, constant) in [
        (dec!(40000), dec!(0.14), dec!(0)),
        (dec!(54345), dec!(0.14), dec!(0)),
        (dec!(54345.01), dec!(0.19), dec!(2717)),
        (dec!(108680.01), dec!(0.24), dec!(8151)),
        (dec!(132245), dec!(0.24), dec!(8151)),
        (dec!(132245.01), dec!(0.2575), dec!(10465)),
    ] {
        let d = annual(i + dec!(1450));
        assert_eq!(factor(&d, "Q:I"), i);
        assert_eq!(factor(&d, "Q:T"), rate, "I = {i}");
        assert_eq!(factor(&d, "Q:K"), constant, "I = {i}");
    }
}

#[test]
fn low_pay_is_never_negative() {
    let d = annual(dec!(1000.00));
    assert_eq!(factor(&d, "Q:H"), dec!(60.00), "0.06 × 1,000");
    assert_eq!(factor(&d, "Q:Y"), dec!(0));
    assert_eq!(d.provincial_tax, dec!(0));

    let mut pay = first_pays();
    pay.quebec_deductions = dec!(200000);
    let d = calculate(&pay).unwrap();
    assert_eq!(factor(&d, "Q:I"), dec!(0));
    assert_eq!(d.provincial_tax, dec!(0));
}

#[test]
fn quebec_deductions_and_additional_tax() {
    let mut pay = last_pays();
    pay.quebec_deductions = dec!(2600.00);
    let d = calculate(&pay).unwrap();
    assert_eq!(factor(&d, "Q:I"), dec!(94749.98));
    assert_eq!(d.federal_tax, calculate(&last_pays()).unwrap().federal_tax);

    let mut pay = last_pays();
    pay.quebec_additional_tax = dec!(25.00);
    let d = calculate(&pay).unwrap();
    assert_eq!(d.provincial_tax, dec!(514.36));
    assert_eq!(d.total_tax, d.federal_tax + d.provincial_tax);

    for field in [
        |p: &mut Pay| p.quebec_deductions = dec!(-1),
        |p: &mut Pay| p.quebec_additional_tax = dec!(-1),
    ] {
        let mut pay = last_pays();
        field(&mut pay);
        assert!(matches!(calculate(&pay), Err(Error::InvalidPay(_))));
    }
}

#[test]
fn the_federal_only_deductions_do_not_lower_quebec_income() {
    let mut pay = last_pays();
    pay.support = dec!(100);
    pay.union_dues = dec!(20);
    pay.prescribed_zone = dec!(1000);
    let d = calculate(&pay).unwrap();
    assert_eq!(factor(&d, "Q:I"), dec!(97349.98));
    assert_eq!(d.provincial_tax, dec!(489.36));
}

#[test]
fn the_totals_add_up_and_the_federal_side_is_unchanged() {
    for pay in [first_pays(), last_pays()] {
        let d = calculate(&pay).unwrap();
        let federal = calculate_federal(&pay).unwrap();
        assert_eq!(d.federal_tax + d.provincial_tax, d.total_tax);
        assert_eq!(d.federal_tax, federal.federal_tax);
        assert_eq!(federal.provincial_tax, dec!(0));
    }

    // The federal additional tax is in the total only, as outside Quebec.
    let mut pay = last_pays();
    pay.additional_tax = dec!(10.00);
    let d = calculate(&pay).unwrap();
    assert_eq!(d.provincial_tax, dec!(489.36));
    assert_eq!(d.total_tax, d.federal_tax + d.provincial_tax + dec!(10.00));
}

/// 2027, the guide's Appendix 1: gross 4,100.00 every two weeks (P = 26), RPP
/// 200.00 per pay, E = 21,830, dated 2027-01-15.
///
/// Last 4 pay periods (QPP and QPP2 at their 2027 maximums, so CSA = 0):
///
/// H = min(0.06 × 4,100, 1,495 / 26 = 57.50) = 57.50
/// I = 26 × (4,100 − 200 − 57.50 − 0) = 99,905.00 (T = 0.19, K = 2,802)
/// Y = 0.19 × 99,905 − 2,802 − 0.14 × 21,830 = 13,123.75
/// A = 13,123.75 / 26 = 504.759... → 504.76
///
/// First pay periods, without the appendix's labour-fund shares (Q and Q1 are not inputs;
/// the appendix subtracts a further 390 + 585 from Y):
///
/// C   = 0.063 × (4,100 − 134.61) = 249.819... → 249.82
/// CSA = 249.82 × (0.01 / 0.063) = 39.654... → 39.65
/// I   = 26 × (4,100 − 200 − 57.50 − 39.65) = 98,874.10
/// Y   = 0.19 × 98,874.10 − 2,802 − 3,056.20 = 12,927.88
/// A   = 12,927.88 / 26 = 497.226... → 497.23
fn first_pays_2027() -> Pay {
    let mut pay = Pay::new(date(2027, 1, 15), Province::QC, 26);
    pay.gross_taxable = dec!(4100.00);
    pay.pensionable = dec!(4100.00);
    pay.insurable = dec!(4100.00);
    pay.federal_claim = dec!(16879.00);
    pay.provincial_claim = dec!(21830.00);
    pay.rpp_rrsp = dec!(200.00);
    pay
}

/// The 2027 appendix's last 4 pay periods: QPP and QPP2 are at their 2027 maximums.
fn last_pays_2027() -> Pay {
    let mut pay = first_pays_2027();
    pay.ytd_cpp_base_and_first = dec!(4611.60);
    pay.ytd_cpp2 = dec!(428.00);
    pay.ytd_pensionable = dec!(88000.00);
    pay
}

#[test]
fn revenu_quebec_2027_appendix_1_last_pay_periods() {
    let d = calculate(&last_pays_2027()).unwrap();
    assert_eq!(d.cpp, dec!(0));
    assert_eq!(d.cpp2, dec!(0));
    assert_eq!(factor(&d, "Q:H"), dec!(57.50));
    assert_eq!(factor(&d, "Q:CSA"), dec!(0));
    assert_eq!(factor(&d, "Q:I"), dec!(99905.00));
    assert_eq!(factor(&d, "Q:T"), dec!(0.19));
    assert_eq!(factor(&d, "Q:K"), dec!(2802));
    assert_eq!(factor(&d, "Q:E"), dec!(21830));
    assert_eq!(factor(&d, "Q:Y"), dec!(13123.75));
    assert_eq!(factor(&d, "Q:A"), dec!(504.76));
    assert_eq!(d.provincial_tax, dec!(504.76));
}

#[test]
fn revenu_quebec_2027_appendix_1_first_pay_periods() {
    let d = calculate(&first_pays_2027()).unwrap();
    assert_eq!(d.cpp, dec!(249.82));
    assert_eq!(factor(&d, "Q:CSA"), dec!(39.65));
    assert_eq!(factor(&d, "Q:I"), dec!(98874.10));
    assert_eq!(factor(&d, "Q:Y"), dec!(12927.88));
    assert_eq!(d.provincial_tax, dec!(497.23));
}

#[test]
fn after_the_124th_edition_a_quebec_pay_is_out_of_range() {
    let mut pay = last_pays_2027();
    pay.pay_date = date(2028, 1, 1);
    assert_eq!(
        calculate(&pay),
        Err(Error::DateOutOfRange {
            date: date(2028, 1, 1),
            effective: date(2026, 7, 1),
            valid_until: date(2027, 12, 31),
        })
    );
}
