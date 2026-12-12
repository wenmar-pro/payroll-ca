//! F, F2, U1, HD and the regular bonus calculation (T4127 Chapter 4, Step 1 and "Tax
//! calculation formulas for bonuses"). Hand computations in the comments.

use chrono::NaiveDate;
use payroll_ca::{Pay, Province, calculate};
use rust_decimal::{Decimal, dec};

fn pay(periods: u32, gross: Decimal, pensionable: Decimal) -> Pay {
    Pay {
        pay_date: NaiveDate::from_ymd_opt(2026, 8, 14).unwrap(),
        province: Province::ON,
        periods_per_year: periods,
        gross_taxable: gross,
        pensionable,
        insurable: pensionable,
        federal_claim: dec!(16452.00),
        provincial_claim: dec!(12989.00),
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
        .unwrap_or_else(|| panic!("factor {name} missing"))
        .1
}

/// Ontario biweekly 2,400.00 with RPP 100.00 and union dues 20.00 (F5A = 22.65 as in
/// tests/ontario_case.rs):
///   A  = 26 × (2,400.00 − 100.00 − 0 − 22.65 − 20.00) − 0 = 26 × 2,257.35 = 58,691.10
///   T3 = 0.205 × 58,691.10 − 3,804 − 2,303.28 − 550.58 − 210.14 = 5,163.6755 → 5,163.68
///   federal = 5,163.68 / 26 = 198.603… → 198.60
///   T4 = 0.0915 × 58,691.10 − 2,210 − 655.94 − 198.59 = 2,305.70565 → 2,305.71
///   V1 = 0; V2 = min(600, 450 + 0.25 × 10,691.10) = 600.00; S = 0 (2 × 300 < T4)
///   T2 = 2,905.71; provincial = 2,905.71 / 26 = 111.758… → 111.76
/// CPP and EI do not change (F and U1 lower taxable income only).
#[test]
fn rpp_and_union_dues_lower_annual_taxable_income() {
    let mut p = pay(26, dec!(2400.00), dec!(2400.00));
    p.rpp_rrsp = dec!(100.00);
    p.union_dues = dec!(20.00);
    let d = calculate(&p).unwrap();
    assert_eq!(factor(&d, "A"), dec!(58691.10));
    assert_eq!(factor(&d, "T3"), dec!(5163.68));
    assert_eq!(factor(&d, "T4"), dec!(2305.71));
    assert_eq!(d.federal_tax, dec!(198.60));
    assert_eq!(d.provincial_tax, dec!(111.76));
    assert_eq!(d.cpp, dec!(134.79));
    assert_eq!(d.ei, dec!(39.12));
    assert_eq!(d.bonus_federal_tax, dec!(0));
}

/// F2 (support) is subtracted like F: 100.00 of support and 20.00 of union dues give the same A.
#[test]
fn support_is_subtracted_like_rpp() {
    let mut p = pay(26, dec!(2400.00), dec!(2400.00));
    p.support = dec!(100.00);
    p.union_dues = dec!(20.00);
    let d = calculate(&p).unwrap();
    assert_eq!(factor(&d, "A"), dec!(58691.10));
    assert_eq!(d.federal_tax, dec!(198.60));
}

/// HD is annual: A = 58,691.10 − 2,000.00 = 56,691.10, now in the 14% federal bracket:
///   T3 = 0.14 × 56,691.10 − 2,303.28 − 550.58 − 210.14 = 4,872.754 → 4,872.75; / 26 → 187.41
///   T4 = 0.0915 × 56,691.10 − 3,064.53 = 2,122.70565 → 2,122.71; T2 = 2,722.71; / 26 → 104.72
#[test]
fn the_prescribed_zone_deduction_is_annual() {
    let mut p = pay(26, dec!(2400.00), dec!(2400.00));
    p.rpp_rrsp = dec!(100.00);
    p.union_dues = dec!(20.00);
    p.prescribed_zone = dec!(2000.00);
    let d = calculate(&p).unwrap();
    assert_eq!(factor(&d, "A"), dec!(56691.10));
    assert_eq!(d.federal_tax, dec!(187.41));
    assert_eq!(d.provincial_tax, dec!(104.72));
}

/// T4127 "Example for regular bonus calculation method": weekly 1,000.00, bonus 2,500.00,
/// B1 1,500.00, F5BYTD 14.60. PI = IE = 3,500.00 (salary and bonus).
///   C = 0.0595 × (3,500 − 67.30) = 204.25; C without B = 0.0595 × (1,000 − 67.30) = 55.50
///   F5 = 34.33; F5A = 9.81; F5B = 24.52
///   Step 1 A = 55,450.76; Step 2 A = 52,975.28 (T4127's figures)
///   K2 rounds each base-CPP product per pay, as T4127 and PDOC do on the bonus path:
///   K2 with B = 491.63, without B = 468.60; T1 = 4,758.06 and 4,434.52; TB (federal) = 323.54,
///   all as T4127.
/// The regular pay rounds the annual base-CPP amount instead (PDOC):
///   A = 52 × (1,000 − 9.81) = 51,489.88; 52 × 55.50 × 0.0495/0.0595 = 2,400.958 → 2,400.96;
///   K2 = 0.14 × 2,400.96 = 336.1344 → 336.13, + 0.14 × 52 × 16.30 = 118.664 → 118.66; = 454.79
///   T3 = 0.14 × 51,489.88 − 2,303.28 − 454.79 − 210.14 = 4,240.3732 → 4,240.37
///     / 52 = 81.545… → 81.55. Federal tax for the pay = 81.55 + 323.54 = 405.09.
#[test]
fn t4127_regular_bonus_example() {
    let mut p = pay(52, dec!(1000.00), dec!(3500.00));
    p.bonus = dec!(2500.00);
    p.ytd_bonus = dec!(1500.00);
    p.ytd_bonus_cpp_additional = dec!(14.60);
    let d = calculate(&p).unwrap();
    assert_eq!(d.cpp, dec!(204.25), "C");
    assert_eq!(factor(&d, "C without B"), dec!(55.50));
    assert_eq!(factor(&d, "EI without B"), dec!(16.30));
    assert_eq!(factor(&d, "F5"), dec!(34.33));
    assert_eq!(factor(&d, "F5A"), dec!(9.81));
    assert_eq!(factor(&d, "F5B"), dec!(24.52));
    assert_eq!(factor(&d, "A"), dec!(51489.88));
    assert_eq!(factor(&d, "A with B"), dec!(55450.76));
    assert_eq!(factor(&d, "A without B"), dec!(52975.28));
    assert_eq!(factor(&d, "K2 with B"), dec!(491.63));
    assert_eq!(factor(&d, "K2 without B"), dec!(468.60));
    assert_eq!(factor(&d, "T1 with B"), dec!(4758.06));
    assert_eq!(factor(&d, "T1 without B"), dec!(4434.52));
    assert_eq!(d.bonus_federal_tax, dec!(323.54), "TB, federal");
    assert_eq!(d.federal_tax, dec!(405.09), "regular 81.55 + TB 323.54");
    assert!(d.bonus_provincial_tax > dec!(0));
    assert_eq!(
        d.total_tax,
        d.federal_tax + d.provincial_tax + p.additional_tax
    );
}

/// Step 1's A at most 5,000.00: 15% of the bonus. Weekly 50.00 and a 1,000.00 bonus:
///   C = 0.0595 × (1,050 − 67.30) = 58.47; F5 = 9.83; F5A = 0.47; F5B = 9.36
///   A with B = 52 × 49.53 + 990.64 = 3,566.20 ≤ 5,000 → TB = 0.15 × 1,000 = 150.00
///   The regular tax on A = 2,575.56 is zero (credits exceed it; no OHP below 20,000).
#[test]
fn a_small_annual_income_takes_fifteen_percent_of_the_bonus() {
    let mut p = pay(52, dec!(50.00), dec!(1050.00));
    p.bonus = dec!(1000.00);
    let d = calculate(&p).unwrap();
    assert_eq!(factor(&d, "A with B"), dec!(3566.20));
    assert_eq!(d.bonus_federal_tax, dec!(150.00));
    assert_eq!(d.bonus_provincial_tax, dec!(0));
    assert_eq!(d.federal_tax, dec!(150.00));
    assert_eq!(d.provincial_tax, dec!(0));
}

/// No bonus: the factors and amounts are those of a pay before this change.
#[test]
fn without_a_bonus_there_are_no_bonus_factors() {
    let d = calculate(&pay(26, dec!(2400.00), dec!(2400.00))).unwrap();
    assert!(d.factors.iter().all(|(n, _)| !n.contains("with")));
    assert_eq!(d.total_tax, dec!(345.94));
}

#[test]
fn negative_new_inputs_are_errors() {
    let setters: [fn(&mut Pay); 7] = [
        |p: &mut Pay| p.rpp_rrsp = dec!(-1),
        |p: &mut Pay| p.support = dec!(-1),
        |p: &mut Pay| p.union_dues = dec!(-1),
        |p: &mut Pay| p.prescribed_zone = dec!(-1),
        |p: &mut Pay| p.bonus = dec!(-1),
        |p: &mut Pay| p.ytd_bonus = dec!(-1),
        |p: &mut Pay| p.ytd_bonus_cpp_additional = dec!(-1),
    ];
    for set in setters {
        let mut p = pay(26, dec!(2400.00), dec!(2400.00));
        set(&mut p);
        assert!(calculate(&p).is_err());
    }
}

/// T4127's 2027 bonus example (weekly 1,000.00, bonus 2,500.00, B1 1,500.00, F5BYTD 14.60) in
/// Ontario with claim code 1, run in PDOC on 2026-12-07: regular federal 80.54, provincial 45.60;
/// on the bonus federal 324.21 (T4127: 4,706.77 − 4,382.56), provincial 134.42; CPP 197.38,
/// EI 57.40. K2 with B = 477.68 and without B = 455.32, as T4127 prints.
#[test]
fn t4127_2027_bonus_example_matches_pdoc() {
    let mut p = pay(52, dec!(1000.00), dec!(3500.00));
    p.pay_date = NaiveDate::from_ymd_opt(2027, 1, 15).unwrap();
    p.federal_claim = dec!(16879.00);
    p.provincial_claim = dec!(13261.00);
    p.bonus = dec!(2500.00);
    p.ytd_bonus = dec!(1500.00);
    p.ytd_bonus_cpp_additional = dec!(14.60);
    let d = calculate(&p).unwrap();
    assert_eq!(factor(&d, "K2 with B"), dec!(477.68));
    assert_eq!(factor(&d, "K2 without B"), dec!(455.32));
    assert_eq!(factor(&d, "T1 with B"), dec!(4706.77));
    assert_eq!(factor(&d, "T1 without B"), dec!(4382.56));
    assert_eq!(d.bonus_federal_tax, dec!(324.21));
    assert_eq!(d.bonus_provincial_tax, dec!(134.42));
    assert_eq!(d.federal_tax - d.bonus_federal_tax, dec!(80.54));
    assert_eq!(d.provincial_tax - d.bonus_provincial_tax, dec!(45.60));
    assert_eq!(d.cpp, dec!(197.38));
    assert_eq!(d.ei, dec!(57.40));
}
