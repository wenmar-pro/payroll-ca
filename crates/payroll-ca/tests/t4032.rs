//! Checks the engine against CRA's T4032 payroll deductions tables (`cases/t4032/`).
//!
//! A table row holds the tax for an income range under claim codes 0 to 10. CRA computes
//! it at the middle of the range and rounds it to the nearest 5 cents; so does this test,
//! within two nickels (see below). The tables effective 2026-01-01 are checked at a July
//! 2026 pay date: the 123rd edition changed only BC, NL and PE, so their federal and
//! Ontario figures are the same.
//!
//! The tables are built on a year of the same pay, so the test models that year to the
//! caps (CPP maximum, CPP2 band, EI maximum) through the year-to-date inputs, and it
//! applies the BPAF phase-out to the federal claim (T4127 Chapter 2). Amounts must then
//! agree within 10 cents a pay: the tables' federal amounts run $0.24-$0.66 a year above
//! the formula method by a cause not in T4127, and annual-versus-per-pay rounding flips
//! some nickels. See `cases/t4032/README.md`.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use chrono::NaiveDate;
use payroll_ca::rates::rate_set_for;
use payroll_ca::{Pay, Province, calculate};
use rust_decimal::{Decimal, RoundingStrategy, dec};

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../cases/t4032")
}

/// Claim amounts by (province, table, claim code).
fn claims() -> HashMap<(String, String, usize), Decimal> {
    let mut claims = HashMap::new();
    for entry in fs::read_dir(dir()).expect("cases/t4032 exists") {
        let path = entry.expect("entry").path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !name.starts_with("claims-") {
            continue;
        }
        for line in fs::read_to_string(&path).expect("readable").lines().skip(1) {
            let f: Vec<&str> = line.split(',').collect();
            claims.insert(
                (
                    f[0].to_string(),
                    f[1].to_string(),
                    f[2].parse().expect("code"),
                ),
                f[3].parse().expect("amount"),
            );
        }
    }
    claims
}

fn nickel(x: Decimal) -> Decimal {
    (x * dec!(20)).round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero) / dec!(20)
}

#[test]
fn every_t4032_row_matches_the_engine() {
    let claims = claims();
    let pay_date = NaiveDate::from_ymd_opt(2026, 7, 15).expect("date");
    let rates = rate_set_for(pay_date).expect("edition");
    let mut checked = 0;
    let mut failures = Vec::new();
    let mut files: Vec<PathBuf> = fs::read_dir(dir())
        .expect("cases/t4032 exists")
        .map(|e| e.expect("entry").path())
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            name.ends_with(".csv") && !name.starts_with("claims-")
        })
        .collect();
    files.sort();
    for path in files {
        let text = fs::read_to_string(&path).expect("readable");
        for (n, line) in text.lines().enumerate().skip(1) {
            let f: Vec<&str> = line.split(',').collect();
            let province = Province::parse(f[0]).expect("province");
            let periods: u32 = f[1].parse().expect("periods");
            let table = f[2];
            let from: Decimal = f[3].parse().expect("from");
            let to: Decimal = f[4].parse().expect("to");
            let pay = (from + to) / dec!(2);
            let p = Decimal::from(periods);
            let annual = pay * p;
            let cpp2_annual = (rates.cpp.second_rate
                * (annual - rates.cpp.ympe).clamp(Decimal::ZERO, rates.cpp.yampe - rates.cpp.ympe))
            .min(rates.cpp.max_second);
            for code in 0..=10usize {
                let expected: Decimal = f[5 + code].parse().expect("amount");
                let claim = |t: &str| claims[&(f[0].to_string(), t.to_string(), code)];
                // A year of the same pay, modelled through the year-to-date inputs:
                // at an annual income at a cap, the year's remaining CPP, CPP2 or EI
                // for this pay is the annual maximum divided by the periods.
                let mut modelled = Pay {
                    pay_date,
                    province,
                    periods_per_year: periods,
                    gross_taxable: pay,
                    pensionable: pay,
                    insurable: pay,
                    federal_claim: claim("federal"),
                    provincial_claim: claim("provincial"),
                    ytd_cpp_base_and_first: if annual >= rates.cpp.ympe {
                        rates.cpp.max_total - rates.cpp.max_total / p
                    } else {
                        Decimal::ZERO
                    },
                    ytd_cpp2: if cpp2_annual > Decimal::ZERO {
                        rates.cpp.max_second - cpp2_annual / p
                    } else {
                        Decimal::ZERO
                    },
                    ytd_ei: if annual >= rates.ei.max_insurable {
                        rates.ei.max_employee - rates.ei.max_employee / p
                    } else {
                        Decimal::ZERO
                    },
                    ytd_pensionable: if cpp2_annual > Decimal::ZERO {
                        rates.cpp.ympe
                    } else {
                        Decimal::ZERO
                    },
                    cpp_exempt: false,
                    ei_exempt: false,
                    birth_date: None,
                    additional_tax: Decimal::ZERO,
                    rpp_rrsp: Decimal::ZERO,
                    support: Decimal::ZERO,
                    union_dues: Decimal::ZERO,
                    prescribed_zone: Decimal::ZERO,
                    bonus: Decimal::ZERO,
                    ytd_bonus: Decimal::ZERO,
                    ytd_bonus_cpp_additional: Decimal::ZERO,
                    ytd_qpip: dec!(0),
                    ytd_qpip_employer: dec!(0),
                    qpip_earnings: None,
                    quebec_deductions: dec!(0),
                    quebec_additional_tax: dec!(0),
                    federal_claim_basic: false,
                    provincial_claim_basic: false,
                };
                let mut d = calculate(&modelled).expect("calculates");
                // The tables apply the BPAF phase-out (T4127 Chapter 2) to the federal
                // claim: at net income A its basic part is BPAF(A), not the claim-code
                // amount. Re-run with the phased-out claim when it applies.
                let a = d
                    .factors
                    .iter()
                    .find(|(k, _)| k == "A")
                    .map(|(_, v)| *v)
                    .expect("factor A");
                let shortfall = rates.bpaf.max - rates.federal_basic_personal_amount(a);
                if shortfall > Decimal::ZERO && modelled.federal_claim > Decimal::ZERO {
                    modelled.federal_claim =
                        (modelled.federal_claim - shortfall).max(Decimal::ZERO);
                    d = calculate(&modelled).expect("calculates");
                }
                let got = nickel(if table == "federal" {
                    d.federal_tax
                } else {
                    d.provincial_tax
                });
                checked += 1;
                if (got - expected).abs() > dec!(0.10) {
                    failures.push(format!(
                        "{}:{}: {table} {periods}pp {from}-{to} CC{code}: got {got}, table {expected}",
                        path.file_name().and_then(|n| n.to_str()).unwrap_or(""),
                        n + 1
                    ));
                }
            }
        }
    }
    assert!(checked > 0, "no T4032 rows found");
    assert!(
        failures.is_empty(),
        "{} of {checked} table amounts differ by over 10 cents:\n{}",
        failures.len(),
        failures
            .iter()
            .take(40)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
