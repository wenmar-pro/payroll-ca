//! No TD1 on file (T4127 Chapter 2): `federal_claim_basic` makes TC the BPAF at NI,
//! `provincial_claim_basic` makes TCP the basic personal amount (BPAMB/BPAYT at NI in
//! Manitoba and Yukon; Revenu Québec's basic amount for E in Quebec).

use chrono::NaiveDate;
use payroll_ca::rates::rate_set_for;
use payroll_ca::{Deductions, Pay, Province, calculate, calculate_federal};
use rust_decimal::{Decimal, dec};

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

/// A 2027 pay with gross = pensionable = insurable and everything else zero.
fn pay(province: Province, periods: u32, gross: Decimal) -> Pay {
    let mut p = Pay::new(date(2027, 1, 15), province, periods);
    p.gross_taxable = gross;
    p.pensionable = gross;
    p.insurable = gross;
    p
}

fn with_claims(pay: &Pay, tc: Decimal, tcp: Decimal) -> Pay {
    let mut p = pay.clone();
    p.federal_claim_basic = false;
    p.provincial_claim_basic = false;
    p.federal_claim = tc;
    p.provincial_claim = tcp;
    p
}

fn factor(d: &Deductions, name: &str) -> Decimal {
    d.factors
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, v)| *v)
        .unwrap_or_else(|| panic!("factor {name} missing"))
}

fn assert_same_tax(a: &Deductions, b: &Deductions) {
    assert_eq!(a.federal_tax, b.federal_tax, "federal tax");
    assert_eq!(a.provincial_tax, b.provincial_tax, "provincial tax");
    assert_eq!(a.total_tax, b.total_tax, "total tax");
}

#[test]
fn pdoc_normal_income() {
    // ON, P 52, 800.00 (cases/pdoc-124.csv first data row).
    let mut on = pay(Province::ON, 52, dec!(800.00));
    on.federal_claim_basic = true;
    on.provincial_claim_basic = true;
    let d = calculate(&on).unwrap();
    assert_eq!(d.federal_tax, dec!(54.68));
    assert_eq!(d.provincial_tax, dec!(33.39));
    assert_same_tax(
        &d,
        &calculate(&with_claims(&on, dec!(16879), dec!(13261))).unwrap(),
    );

    // YT, P 52, 800.00: provincial claim is BPAYT = BPAF.
    let mut yt = pay(Province::YT, 52, dec!(800.00));
    yt.federal_claim_basic = true;
    yt.provincial_claim_basic = true;
    let d = calculate(&yt).unwrap();
    assert_eq!(d.federal_tax, dec!(54.68));
    assert_eq!(d.provincial_tax, dec!(24.99));
    assert_same_tax(
        &d,
        &calculate(&with_claims(&yt, dec!(16879), dec!(16879))).unwrap(),
    );

    // MB, P 12, 12,000.00 with year-to-date figures (NI ≈ 140,141 is below both
    // phase-out starts, so the claims are the maximums).
    let mut mb = pay(Province::MB, 12, dec!(12000.00));
    mb.ytd_cpp_base_and_first = dec!(4039.00);
    mb.ytd_ei = dec!(1161.12);
    mb.ytd_pensionable = dec!(72000.00);
    mb.federal_claim_basic = true;
    mb.provincial_claim_basic = true;
    let d = calculate(&mb).unwrap();
    assert_eq!(d.federal_tax, dec!(1891.73));
    assert_eq!(d.provincial_tax, dec!(1384.37));
    assert_same_tax(
        &d,
        &calculate(&with_claims(&mb, dec!(16879), dec!(15780))).unwrap(),
    );

    // ON, 2026 (cases/pdoc-123.csv first data row).
    let mut on26 = pay(Province::ON, 52, dec!(800.00));
    on26.pay_date = date(2026, 7, 15);
    on26.federal_claim_basic = true;
    on26.provincial_claim_basic = true;
    let d = calculate(&on26).unwrap();
    assert_eq!(d.federal_tax, dec!(55.74));
    assert_eq!(d.provincial_tax, dec!(33.58));
    assert_same_tax(
        &d,
        &calculate(&with_claims(&on26, dec!(16452), dec!(12989))).unwrap(),
    );
}

#[test]
fn federal_phase_out() {
    // ON, 2027, P 26, 10,000.00. By hand: C = 0.0575 × (10,000 − 134.61) = 567.26;
    // F5 = 567.26 × (0.01/0.0575) = 98.65; A = 26 × (10,000 − 98.65) = 257,435.10;
    // BPAF = 16,879 − (257,435.10 − 186,157) × (1,665/79,046) = 15,377.62.
    let base = with_claims(
        &pay(Province::ON, 26, dec!(10000.00)),
        dec!(16879),
        dec!(13261),
    );
    let mut flagged = base.clone();
    flagged.federal_claim_basic = true;
    let d = calculate(&flagged).unwrap();
    assert_eq!(factor(&d, "A"), dec!(257435.10));
    assert_eq!(factor(&d, "BPAF"), dec!(15377.62));
    assert_same_tax(
        &d,
        &calculate(&with_claims(&flagged, dec!(15377.62), dec!(13261))).unwrap(),
    );
    let off = calculate(&base).unwrap();
    let rise = d.federal_tax - off.federal_tax;
    assert!(
        rise == dec!(8.08) || rise == dec!(8.09),
        "federal tax rise {rise}"
    );
    assert_eq!(d.provincial_tax, off.provincial_tax);
}

#[test]
fn ni_includes_hd() {
    // The same pay with prescribed_zone 1,000.00: A drops by 1,000 but NI = A + HD
    // does not, so BPAF is unchanged.
    let mut flagged = with_claims(
        &pay(Province::ON, 26, dec!(10000.00)),
        dec!(16879),
        dec!(13261),
    );
    flagged.federal_claim_basic = true;
    flagged.prescribed_zone = dec!(1000.00);
    let d = calculate(&flagged).unwrap();
    assert_eq!(factor(&d, "A"), dec!(256435.10));
    assert_eq!(factor(&d, "BPAF"), dec!(15377.62));
}

#[test]
fn above_the_federal_phase_out() {
    let mut flagged = with_claims(
        &pay(Province::ON, 26, dec!(12000.00)),
        dec!(16879),
        dec!(13261),
    );
    flagged.federal_claim_basic = true;
    let d = calculate(&flagged).unwrap();
    assert_eq!(factor(&d, "BPAF"), dec!(15214.00));
}

#[test]
fn manitoba_phase_out() {
    // MB, 2027, P 12, 25,000.00. By hand: C = 0.0575 × (25,000 − 291.66) = 1,420.73;
    // F5 = 247.08; A = 12 × (25,000 − 247.08) = 297,035.04;
    // BPAMB = 15,780 − (297,035.04 − 200,000) × (15,780/200,000) = 8,123.94.
    let base = with_claims(
        &pay(Province::MB, 12, dec!(25000.00)),
        dec!(16879),
        dec!(15780),
    );
    let mut flagged = base.clone();
    flagged.provincial_claim_basic = true;
    let d = calculate(&flagged).unwrap();
    assert_eq!(factor(&d, "BPAMB"), dec!(8123.94));
    assert_same_tax(
        &d,
        &calculate(&with_claims(&flagged, dec!(16879), dec!(8123.94))).unwrap(),
    );
    let off = calculate(&base).unwrap();
    let rise = d.provincial_tax - off.provincial_tax;
    assert!(
        rise == dec!(68.90) || rise == dec!(68.91),
        "provincial tax rise {rise}"
    );
    assert_eq!(d.federal_tax, off.federal_tax);
}

#[test]
fn yukon_phase_out() {
    // YT, P 26, 10,000.00: BPAYT is the BPAF of the federal phase-out test (same A).
    let mut flagged = with_claims(
        &pay(Province::YT, 26, dec!(10000.00)),
        dec!(16879),
        dec!(16879),
    );
    flagged.provincial_claim_basic = true;
    let d = calculate(&flagged).unwrap();
    assert_eq!(factor(&d, "BPAYT"), dec!(15377.62));
    assert_same_tax(
        &d,
        &calculate(&with_claims(&flagged, dec!(16879), dec!(15377.62))).unwrap(),
    );
}

#[test]
fn other_provinces_use_the_basic_amount() {
    let rates = rate_set_for(date(2027, 1, 15)).unwrap();
    for province in [
        Province::AB,
        Province::BC,
        Province::NB,
        Province::NL,
        Province::NS,
        Province::NT,
        Province::NU,
        Province::ON,
        Province::PE,
        Province::SK,
    ] {
        let mut flagged = pay(province, 26, dec!(2400.00));
        flagged.federal_claim = dec!(16879);
        flagged.provincial_claim_basic = true;
        let basic = rates.province(province).basic_amount;
        assert_same_tax(
            &calculate(&flagged).unwrap(),
            &calculate(&with_claims(&flagged, dec!(16879), basic)).unwrap(),
        );
    }
}

#[test]
fn quebec_uses_revenu_quebecs_basic_amount() {
    // tests/quebec_income_tax.rs first_pays(): QC, 2026-12-11, P 26, 4,000.00, RPP 200.00.
    let mut flagged = Pay::new(date(2026, 12, 11), Province::QC, 26);
    flagged.gross_taxable = dec!(4000.00);
    flagged.pensionable = dec!(4000.00);
    flagged.insurable = dec!(4000.00);
    flagged.rpp_rrsp = dec!(200.00);
    flagged.federal_claim = dec!(16452.00);
    flagged.provincial_claim_basic = true;
    let d = calculate(&flagged).unwrap();
    assert_eq!(factor(&d, "Q:E"), dec!(18952));
    assert_same_tax(
        &d,
        &calculate(&with_claims(&flagged, dec!(16452), dec!(18952))).unwrap(),
    );

    // A 2027 QC pay with federal_claim_basic works in calculate_federal.
    let mut qc27 = pay(Province::QC, 26, dec!(4000.00));
    qc27.federal_claim_basic = true;
    let flagged_federal = calculate_federal(&qc27).unwrap();
    let claimed_federal = calculate_federal(&with_claims(&qc27, dec!(16879), dec!(0))).unwrap();
    assert_eq!(flagged_federal.federal_tax, claimed_federal.federal_tax);
}

#[test]
fn a_bonus_at_normal_income() {
    let mut flagged = pay(Province::ON, 26, dec!(2400.00));
    flagged.bonus = dec!(1000.00);
    flagged.pensionable = dec!(3400.00);
    flagged.insurable = dec!(3400.00);
    flagged.federal_claim_basic = true;
    flagged.provincial_claim_basic = true;
    let d = calculate(&flagged).unwrap();
    let claimed = calculate(&with_claims(&flagged, dec!(16879), dec!(13261))).unwrap();
    assert_same_tax(&d, &claimed);
    assert_eq!(d.bonus_federal_tax, claimed.bonus_federal_tax);
    assert_eq!(d.bonus_provincial_tax, claimed.bonus_provincial_tax);
}

#[test]
fn the_flags_are_read() {
    let off = pay(Province::ON, 26, dec!(2400.00));
    let mut on = off.clone();
    on.federal_claim_basic = true;
    on.provincial_claim_basic = true;
    let d_on = calculate(&on).unwrap();
    let d_off = calculate(&off).unwrap();
    assert!(
        d_on.federal_tax < d_off.federal_tax,
        "flagged {} vs unflagged {}",
        d_on.federal_tax,
        d_off.federal_tax
    );
}

#[test]
fn the_json_default_is_false() {
    let pay = Pay::new(date(2027, 1, 15), Province::ON, 26);
    let mut value = serde_json::to_value(&pay).unwrap();
    assert_eq!(value["federal_claim_basic"], serde_json::Value::Bool(false));
    assert_eq!(
        value["provincial_claim_basic"],
        serde_json::Value::Bool(false)
    );
    let object = value.as_object_mut().unwrap();
    object.remove("federal_claim_basic");
    object.remove("provincial_claim_basic");
    let back: Pay = serde_json::from_value(value).unwrap();
    assert!(!back.federal_claim_basic);
    assert!(!back.provincial_claim_basic);
}
