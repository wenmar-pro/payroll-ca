//! Canadian payroll source deductions by CRA T4127 "Payroll Deductions Formulas",
//! Option 1 (the regular method), for pay dates from 2026-07-01 to 2027-12-31: the 123rd
//! edition (2026-07-01 to 2026-12-31) and the 124th edition (2027-01-01 to 2027-12-31).
//! The pay date selects the edition.
//! [`index_claim`] indexes a last-year TD1 claim to this year (T4127 Chapter 2).
//!
//! Quebec: [`calculate`] gives the federal tax, QPP, QPP2, EI at the Quebec rate, QPIP and
//! Quebec income tax (Revenu Québec's TP-1015.F-V, regular payments). The Quebec income tax
//! tables are held for 2026 only: a later Quebec pay is `Error::QuebecTablesUnavailable`
//! from [`calculate`], while [`calculate_federal`] still gives everything but Quebec income
//! tax. Results are computed from the published formulas and are not guaranteed; the
//! employer remains liable to CRA (and, in Quebec, to Revenu Québec).
//! Money is `rust_decimal::Decimal` throughout; the crate does no I/O.

use std::fmt;

use chrono::{Datelike, NaiveDate};
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

mod calc;
pub mod rates;

/// A province or territory of employment. For `QC`, [`calculate`] works only for pay dates
/// whose Quebec income tax tables the crate holds; [`calculate_federal`] works for all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Province {
    AB,
    BC,
    MB,
    NB,
    NL,
    NS,
    NT,
    NU,
    ON,
    PE,
    SK,
    YT,
    QC,
}

impl Province {
    /// Parse a two-letter code (case-insensitive).
    pub fn parse(code: &str) -> Result<Province, Error> {
        let upper = code.trim().to_ascii_uppercase();
        Ok(match upper.as_str() {
            "AB" => Province::AB,
            "BC" => Province::BC,
            "MB" => Province::MB,
            "NB" => Province::NB,
            "NL" => Province::NL,
            "NS" => Province::NS,
            "NT" => Province::NT,
            "NU" => Province::NU,
            "ON" => Province::ON,
            "PE" => Province::PE,
            "SK" => Province::SK,
            "YT" => Province::YT,
            "QC" => Province::QC,
            _ => return Err(Error::UnknownProvince(code.to_string())),
        })
    }
}

/// One pay, with the year-to-date figures T4127 needs. Year-to-date values exclude
/// this pay. All amounts are dollars and must not be negative.
///
/// JSON uses snake_case field names; decimals are strings (`"2400.00"`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pay {
    /// Pay date; selects the rate set and the calendar year for CPP months.
    pub pay_date: NaiveDate,
    pub province: Province,
    /// Pay periods in the year (P): 52 or 53, 26 or 27, 24, 12, 1, 10, 13, 22, or any
    /// other number from 1 to 366 that T4127 allows.
    pub periods_per_year: u32,
    /// I: gross taxable remuneration for this pay, without the bonus (`bonus` is B).
    pub gross_taxable: Decimal,
    /// PI: pensionable earnings for this pay.
    pub pensionable: Decimal,
    /// IE: insurable earnings for this pay.
    pub insurable: Decimal,
    /// TC: federal total claim amount from Form TD1 (claim code amount or BPAF); see
    /// `federal_claim_basic`.
    pub federal_claim: Decimal,
    /// TCP: provincial or territorial total claim amount from the provincial TD1. In Quebec,
    /// E: the value of personal tax credits on Form TP-1015.3-V, rounded to the dollar
    /// (half up); see `provincial_claim_basic`.
    pub provincial_claim: Decimal,
    /// D: CPP base and first additional contributions withheld earlier this year. In Quebec,
    /// DQ: the QPP base and first additional contributions.
    pub ytd_cpp_base_and_first: Decimal,
    /// D2: second additional CPP contributions withheld earlier this year. In Quebec, D2Q:
    /// the second additional QPP contributions.
    pub ytd_cpp2: Decimal,
    /// D1: EI premiums withheld earlier this year.
    pub ytd_ei: Decimal,
    /// PIYTD: pensionable earnings earlier this year.
    pub ytd_pensionable: Decimal,
    /// Employee is exempt from CPP, or in Quebec from QPP (neither contribution deducted).
    pub cpp_exempt: bool,
    /// Employee is exempt from EI (no EI premium).
    pub ei_exempt: bool,
    /// Date of birth, used for the CPP start (month after age 18) and stop (through the
    /// month of age 70). `None` means CPP applies for the whole year.
    pub birth_date: Option<NaiveDate>,
    /// L: additional tax per pay requested on Form TD1. In Quebec this is the federal one;
    /// Quebec's is `quebec_additional_tax`.
    pub additional_tax: Decimal,
    /// F: RPP, RRSP, PRPP or RCA contributions deducted from this pay. Lowers taxable income
    /// only (not pensionable or insurable earnings).
    #[serde(default)]
    pub rpp_rrsp: Decimal,
    /// F2: alimony or maintenance deducted from this pay under a legal document dated before
    /// May 1, 1997. Federal only in Quebec: see `quebec_deductions`.
    #[serde(default)]
    pub support: Decimal,
    /// U1: union dues deducted from this pay. Federal only in Quebec.
    #[serde(default)]
    pub union_dues: Decimal,
    /// HD: annual deduction for living in a prescribed zone (Form TD1). A yearly amount,
    /// subtracted once from A. Federal only in Quebec: see `quebec_deductions`.
    #[serde(default)]
    pub prescribed_zone: Decimal,
    /// B: bonus, retroactive pay increase or other non-periodic payment in this pay, taxed by
    /// T4127's regular bonus calculation. Not part of `gross_taxable`; include it in
    /// `pensionable` and `insurable` when it is pensionable and insurable.
    #[serde(default)]
    pub bonus: Decimal,
    /// B1: non-periodic payments earlier this year.
    #[serde(default)]
    pub ytd_bonus: Decimal,
    /// F5BYTD: CPP additional contributions deducted from `ytd_bonus` (the `F5B` factor of the
    /// earlier pays).
    #[serde(default)]
    pub ytd_bonus_cpp_additional: Decimal,
    /// A6: employee QPIP premiums withheld earlier this year. Quebec only.
    #[serde(default)]
    pub ytd_qpip: Decimal,
    /// A7: employer QPIP premiums for this employee earlier this year. Quebec only.
    #[serde(default)]
    pub ytd_qpip_employer: Decimal,
    /// S4: earnings eligible for QPIP in this pay; `None` means `insurable`. Quebec only.
    #[serde(default)]
    pub qpip_earnings: Option<Decimal>,
    /// J: annual deductions on line 19 of Form TP-1015.3-V. `support`, `union_dues` and
    /// `prescribed_zone` do not lower Quebec taxable income, so what line 19 claims goes
    /// here. Quebec only.
    #[serde(default)]
    pub quebec_deductions: Decimal,
    /// L (Quebec): additional Quebec income tax per pay requested on Form TP-1015.3-V or
    /// TP-1017-V. Quebec only.
    #[serde(default)]
    pub quebec_additional_tax: Decimal,
    /// No federal TD1 on file: TC is BPAF at net income NI = A + HD (T4127 Chapter 2), and
    /// `federal_claim` is ignored.
    #[serde(default)]
    pub federal_claim_basic: bool,
    /// No provincial or territorial TD1 on file: TCP is the basic personal amount (Table
    /// 8.2), BPAMB at NI in Manitoba, BPAYT at NI in Yukon; in Quebec E is Revenu Québec's
    /// basic personal amount. `provincial_claim` is ignored.
    #[serde(default)]
    pub provincial_claim_basic: bool,
}

impl Pay {
    /// A pay with every amount zero, no exemption and no birth date: set the fields the pay
    /// has. A field added to `Pay` later starts at zero here, so callers built on `new` keep
    /// compiling.
    pub fn new(pay_date: NaiveDate, province: Province, periods_per_year: u32) -> Pay {
        Pay {
            pay_date,
            province,
            periods_per_year,
            gross_taxable: Decimal::ZERO,
            pensionable: Decimal::ZERO,
            insurable: Decimal::ZERO,
            federal_claim: Decimal::ZERO,
            provincial_claim: Decimal::ZERO,
            ytd_cpp_base_and_first: Decimal::ZERO,
            ytd_cpp2: Decimal::ZERO,
            ytd_ei: Decimal::ZERO,
            ytd_pensionable: Decimal::ZERO,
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
            ytd_qpip: Decimal::ZERO,
            ytd_qpip_employer: Decimal::ZERO,
            qpip_earnings: None,
            quebec_deductions: Decimal::ZERO,
            quebec_additional_tax: Decimal::ZERO,
            federal_claim_basic: false,
            provincial_claim_basic: false,
        }
    }
}

/// The deductions for one pay. `cpp` is the employee's base plus first additional CPP
/// (C in T4127); `cpp2` is the second additional (C2). `total_tax` is `federal_tax` plus
/// `provincial_tax` plus `Pay::additional_tax`.
///
/// For a Quebec pay, `cpp`, `cpp2`, `employer_cpp` and `employer_cpp2` are QPP and QPP2,
/// `ei` and `employer_ei` are EI at the Quebec rate, and `provincial_tax` is Quebec income
/// tax, including `Pay::quebec_additional_tax`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Deductions {
    pub federal_tax: Decimal,
    pub provincial_tax: Decimal,
    pub total_tax: Decimal,
    pub cpp: Decimal,
    pub cpp2: Decimal,
    pub ei: Decimal,
    pub employer_cpp: Decimal,
    pub employer_cpp2: Decimal,
    pub employer_ei: Decimal,
    /// The tax on `Pay::bonus` (TB), federal and provincial parts. Already included in
    /// `federal_tax`, `provincial_tax` and `total_tax`; zero without a bonus.
    #[serde(default)]
    pub bonus_federal_tax: Decimal,
    #[serde(default)]
    pub bonus_provincial_tax: Decimal,
    /// Employee and employer Quebec Parental Insurance Plan premiums; zero outside Quebec.
    #[serde(default)]
    pub qpip: Decimal,
    #[serde(default)]
    pub employer_qpip: Decimal,
    /// Every named T4127 factor used, with the value used (after rounding), in order.
    pub factors: Vec<(String, Decimal)>,
}

/// Errors from parsing a province or calculating a pay.
/// New variants may be added; match with a wildcard arm.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// No longer returned: Quebec income tax is calculated. Kept so that code matching on it
    /// still compiles.
    QuebecNotSupported,
    /// The crate has no Quebec income tax tables for this pay date: Revenu Québec has not
    /// published them. [`calculate_federal`] still works.
    QuebecTablesUnavailable {
        date: NaiveDate,
    },
    UnknownProvince(String),
    /// No edition the crate holds covers the pay date. `effective` and `valid_until` are the
    /// first and last dates the crate covers.
    DateOutOfRange {
        date: NaiveDate,
        effective: NaiveDate,
        valid_until: NaiveDate,
    },
    InvalidPay(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::QuebecNotSupported => {
                write!(
                    f,
                    "Quebec income tax is not calculated yet; calculate_federal gives the federal tax, QPP, EI and QPIP"
                )
            }
            Error::QuebecTablesUnavailable { date } => write!(
                f,
                "Quebec income tax tables for {date} are not in this crate yet (Revenu Québec has not published them)"
            ),
            Error::UnknownProvince(code) => write!(f, "unknown province or territory: {code:?}"),
            Error::DateOutOfRange {
                date,
                effective,
                valid_until,
            } => write!(
                f,
                "no T4127 edition covers {date} (this crate covers {effective} to {valid_until})"
            ),
            Error::InvalidPay(reason) => write!(f, "invalid pay: {reason}"),
        }
    }
}

impl std::error::Error for Error {}

/// Calculate the CPP, CPP2, EI and income tax deductions for one pay (T4127 Option 1).
///
/// For a Quebec pay the income tax in `provincial_tax` is Revenu Québec's
/// (TP-1015.F-V section 2.1.1). A Quebec pay whose Quebec tables the crate does not hold is
/// `Err(Error::QuebecTablesUnavailable)`: see [`calculate_federal`].
pub fn calculate(pay: &Pay) -> Result<Deductions, Error> {
    let rates = rates::rate_set_for(pay.pay_date)?;
    calc::run(rates, pay, true)
}

/// Calculate one pay's CPP or QPP, EI, QPIP and federal income tax, for any province or
/// territory including Quebec, whatever the pay date's Quebec tables. `provincial_tax` and `bonus_provincial_tax` are zero and
/// `total_tax` is `federal_tax` plus `additional_tax`.
pub fn calculate_federal(pay: &Pay) -> Result<Deductions, Error> {
    let rates = rates::rate_set_for(pay.pay_date)?;
    calc::run(rates, pay, false)
}

/// Index a TD1 claim of year `year - 1` to year `year` (T4127 Chapter 2, Option 1: the
/// indexing worksheet). `province: None` indexes the federal claim TC; `Some(p)` the
/// provincial or territorial claim TCP. `non_indexed` is line 2 of the worksheet (pension
/// income amount, tuition, education amounts): it is kept as it is.
///
/// Result: `round((claim − non_indexed) × (1 + rate)) + non_indexed`, rounded to the dollar
/// half up, with the index rate of Table 8.2 of the edition whose year is `year`.
/// - No indexing in the jurisdiction that year (Table 8.2 "–"): `claim` unchanged.
/// - Ontario: all credits are indexed, so `non_indexed` is ignored (footnote * of line 2).
/// - Quebec: TCP is Revenu Québec's TP-1015.3-V amount, which T4127 does not index: `claim`
///   unchanged.
/// - `year` without an edition: `Error::DateOutOfRange`; `non_indexed > claim` or a negative
///   amount: `Error::InvalidPay`.
pub fn index_claim(
    claim: Decimal,
    non_indexed: Decimal,
    province: Option<Province>,
    year: i32,
) -> Result<Decimal, Error> {
    if claim < Decimal::ZERO || non_indexed < Decimal::ZERO {
        return Err(Error::InvalidPay(
            "a claim and its non-indexed part must not be negative".to_string(),
        ));
    }
    if non_indexed > claim {
        return Err(Error::InvalidPay(format!(
            "the non-indexed amount {non_indexed} is more than the claim {claim}"
        )));
    }
    let all = rates::editions();
    let Some(set) = all.iter().find(|s| s.effective.year() == year) else {
        return Err(Error::DateOutOfRange {
            date: NaiveDate::from_ymd_opt(year, 1, 1).unwrap_or(all[0].effective),
            effective: all[0].effective,
            valid_until: all[all.len() - 1].valid_until,
        });
    };
    let (rate, non_indexed) = match province {
        None => (set.federal.index_rate, non_indexed),
        Some(Province::QC) => return Ok(claim),
        Some(Province::ON) => (set.province(Province::ON).index_rate, Decimal::ZERO),
        Some(p) => (set.province(p).index_rate, non_indexed),
    };
    let Some(rate) = rate else {
        return Ok(claim);
    };
    let indexed = ((claim - non_indexed) * (Decimal::ONE + rate))
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero);
    Ok(indexed + non_indexed)
}
