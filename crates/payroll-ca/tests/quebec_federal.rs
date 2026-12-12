//! Quebec's federal side: QPP, QPP2, EI at the Quebec rate, QPIP and federal tax by
//! `calculate_federal` (T4127; QPIP by Revenu Québec's TP-1015.F-V).
//!
//! Base case, also PDOC's (captured 2026-12-07): weekly (P = 52), pay date 2027-01-15,
//! gross, pensionable and insurable 800.00, federal claim 16,879.00, no year-to-date.
//!
//! C    = 0.063 × (800.00 − 67.30) = 46.161 → 46.16
//! F5Q  = 46.16 × (0.01 / 0.063) = 7.327 → 7.33
//! EI   = 0.0129 × 800.00 = 10.32
//! QPIP = 0.0043 × 800.00 = 3.44; employer 0.00602 × 800.00 = 4.816 → 4.82
//! A    = 52 × (800.00 − 7.33) = 41,218.84 (R = 0.14, K = 0)
//! K1   = 0.14 × 16,879 = 2,363.06
//! K2Q  = 0.14 × (52 × 46.16 × 0.053/0.063) + 0.14 × (52 × 10.32)
//!        + 0.14 × (52 × 800.00 × 0.0043), the annual base rounded and each product rounded,
//!        as PDOC does: 2,019.3168 → 2,019.32; 282.70 + 75.13 + 25.04 = 382.87
//! K4   = min(0.14 × 41,600, 0.14 × 1,540) = 215.60
//! T3   = 0.14 × 41,218.84 − 2,363.06 − 382.87 − 215.60 = 2,809.1076 → 2,809.11
//! T1   = 2,809.11 − 0.165 × 2,809.11 = 2,345.60685 → 2,345.61; per pay 45.108… → 45.11

use chrono::NaiveDate;
use payroll_ca::{Deductions, Error, Pay, Province, calculate, calculate_federal};
use rust_decimal::{Decimal, dec};

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn quebec() -> Pay {
    Pay {
        pay_date: date(2027, 1, 15),
        province: Province::QC,
        periods_per_year: 52,
        gross_taxable: dec!(800.00),
        pensionable: dec!(800.00),
        insurable: dec!(800.00),
        federal_claim: dec!(16879.00),
        provincial_claim: dec!(0),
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

fn factor(d: &Deductions, name: &str) -> Decimal {
    d.factors
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, v)| *v)
        .unwrap_or_else(|| panic!("factor {name} missing"))
}

#[test]
fn the_pdoc_capture_worked_by_hand() {
    let d = calculate_federal(&quebec()).unwrap();
    assert_eq!(d.federal_tax, dec!(45.11));
    assert_eq!(d.provincial_tax, dec!(0));
    assert_eq!(d.total_tax, dec!(45.11));
    assert_eq!(d.cpp, dec!(46.16));
    assert_eq!(d.cpp2, dec!(0));
    assert_eq!(d.ei, dec!(10.32));
    assert_eq!(factor(&d, "F5Q"), dec!(7.33));
    assert_eq!(factor(&d, "A"), dec!(41218.84));
    assert_eq!(factor(&d, "K2Q"), dec!(382.87));
    assert_eq!(factor(&d, "T3"), dec!(2809.11));
    assert_eq!(factor(&d, "T1"), dec!(2345.61));
    assert_eq!(d.qpip, dec!(3.44));
    assert_eq!(d.employer_qpip, dec!(4.82));
    assert_eq!(d.employer_cpp, dec!(46.16));
    assert_eq!(d.employer_ei, dec!(14.45), "1.4 × 10.32 = 14.448");
}

#[test]
fn each_premium_stops_at_its_maximum() {
    let mut pay = quebec();
    pay.ytd_qpip = dec!(454.00);
    assert_eq!(calculate_federal(&pay).unwrap().qpip, dec!(1.80));
    pay.ytd_qpip = dec!(455.80);
    assert_eq!(calculate_federal(&pay).unwrap().qpip, dec!(0));

    let mut pay = quebec();
    pay.ytd_qpip_employer = dec!(638.12);
    assert_eq!(calculate_federal(&pay).unwrap().employer_qpip, dec!(0));

    let mut pay = quebec();
    pay.ytd_cpp_base_and_first = dec!(4611.60);
    assert_eq!(calculate_federal(&pay).unwrap().cpp, dec!(0));

    let mut pay = quebec();
    pay.ytd_ei = dec!(913.32);
    assert_eq!(calculate_federal(&pay).unwrap().ei, dec!(0));
}

#[test]
fn qpip_is_on_its_own_earnings_when_given() {
    let mut pay = quebec();
    pay.qpip_earnings = Some(dec!(1000.00));
    pay.ei_exempt = true;
    let d = calculate_federal(&pay).unwrap();
    assert_eq!(d.ei, dec!(0));
    assert_eq!(d.qpip, dec!(4.30));
    assert_eq!(d.employer_qpip, dec!(6.02));
}

#[test]
fn a_premium_under_a_cent_is_a_cent() {
    // QPIP 0.0043 × 1.00 = 0.0043; QPP 0.063 × (67.31 − 67.30) = 0.00063. The employer
    // QPIP (0.00602) is only rounded.
    let mut pay = quebec();
    pay.pensionable = dec!(67.31);
    pay.qpip_earnings = Some(dec!(0.50));
    let d = calculate_federal(&pay).unwrap();
    assert_eq!(d.cpp, dec!(0.01));
    assert_eq!(d.employer_cpp, dec!(0.01));
    assert_eq!(d.qpip, dec!(0.01));
    assert_eq!(d.employer_qpip, dec!(0));

    // QPP2: 0.04 × 0.01 over the YMPE.
    let mut pay = quebec();
    pay.ytd_pensionable = dec!(76700.00);
    pay.pensionable = dec!(0.01);
    assert_eq!(calculate_federal(&pay).unwrap().cpp2, dec!(0.01));

    // Outside Quebec the same amounts only round.
    pay.province = Province::ON;
    assert_eq!(calculate_federal(&pay).unwrap().cpp2, dec!(0));
}

/// Biweekly 4,000.00 (104,000 a year), carrying the year-to-date figures forward.
#[test]
fn a_full_2027_year_reaches_the_quebec_totals() {
    let mut pay = quebec();
    pay.periods_per_year = 26;
    pay.gross_taxable = dec!(4000.00);
    pay.pensionable = dec!(4000.00);
    pay.insurable = dec!(4000.00);
    let zero = dec!(0);
    let (mut qpp, mut qpp2, mut ei, mut qpip, mut employer_qpip) = (zero, zero, zero, zero, zero);
    for n in 0..26u32 {
        pay.pay_date = date(2027, 1, 1) + chrono::Days::new(u64::from(n) * 14);
        pay.ytd_cpp_base_and_first = qpp;
        pay.ytd_cpp2 = qpp2;
        pay.ytd_ei = ei;
        pay.ytd_qpip = qpip;
        pay.ytd_qpip_employer = employer_qpip;
        pay.ytd_pensionable = dec!(4000.00) * Decimal::from(n);
        let d = calculate_federal(&pay).unwrap();
        assert!(d.federal_tax > zero);
        qpp += d.cpp;
        qpp2 += d.cpp2;
        ei += d.ei;
        qpip += d.qpip;
        employer_qpip += d.employer_qpip;
    }
    assert_eq!(qpp, dec!(4611.60));
    assert_eq!(qpp2, dec!(428.00));
    assert_eq!(ei, dec!(913.32));
    assert_eq!(qpip, dec!(447.20), "0.0043 × 104,000, under 455.80");
    assert_eq!(employer_qpip, dec!(626.08));
}

#[test]
fn the_2026_values() {
    let mut pay = quebec();
    pay.pay_date = date(2026, 12, 11);
    pay.federal_claim = dec!(16452.00);
    let d = calculate_federal(&pay).unwrap();
    assert_eq!(d.cpp, dec!(46.16));
    assert_eq!(d.ei, dec!(10.40), "0.013 × 800");
    assert_eq!(d.qpip, dec!(3.44));
}

#[test]
fn outside_quebec_only_the_provincial_tax_is_left_out() {
    let mut pay = quebec();
    pay.province = Province::ON;
    pay.provincial_claim = dec!(13261.00);
    pay.additional_tax = dec!(10.00);
    for bonus in [dec!(0), dec!(500.00)] {
        pay.bonus = bonus;
        let all = calculate(&pay).unwrap();
        let federal = calculate_federal(&pay).unwrap();
        assert!(all.provincial_tax > dec!(0));
        let expected = Deductions {
            provincial_tax: dec!(0),
            total_tax: all.federal_tax + pay.additional_tax,
            bonus_provincial_tax: dec!(0),
            factors: federal.factors.clone(),
            ..all
        };
        assert_eq!(federal, expected);
        assert_eq!(federal.qpip, dec!(0));
        assert_eq!(federal.employer_qpip, dec!(0));
    }
}

#[test]
fn what_quebec_does_not_do_yet_is_an_error() {
    // A pay date after the 124th edition is out of range (2027 Quebec tables are held).
    let mut pay = quebec();
    pay.pay_date = date(2028, 1, 1);
    assert_eq!(
        calculate(&pay),
        Err(Error::DateOutOfRange {
            date: date(2028, 1, 1),
            effective: date(2026, 7, 1),
            valid_until: date(2027, 12, 31),
        })
    );

    let mut pay = quebec();
    pay.bonus = dec!(100);
    assert!(matches!(calculate_federal(&pay), Err(Error::InvalidPay(_))));

    let mut pay = quebec();
    pay.qpip_earnings = Some(dec!(-1));
    assert!(matches!(calculate_federal(&pay), Err(Error::InvalidPay(_))));
}
