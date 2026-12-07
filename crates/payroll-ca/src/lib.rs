//! Canadian payroll source deductions by CRA T4127 "Payroll Deductions Formulas",
//! Option 1 (the regular method), for pay dates from 2026-07-01 to 2027-12-31: the 123rd
//! edition (2026-07-01 to 2026-12-31) and the 124th edition (2027-01-01 to 2027-12-31).
//! The pay date selects the edition.
//!
//! Quebec: [`calculate_federal`] gives the federal tax, QPP, QPP2, EI at the Quebec rate and
//! QPIP. Quebec income tax is not calculated yet, so [`calculate`] of a Quebec pay is
//! `Error::QuebecNotSupported`. Results are computed from
//! the published formulas and are not guaranteed; the employer remains liable to CRA.
//! Money is `rust_decimal::Decimal` throughout; the crate does no I/O.

use std::fmt;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

mod calc;
pub mod rates;

/// A province or territory of employment. For `QC` only [`calculate_federal`] works: Quebec
/// income tax is not calculated yet.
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
    /// TC: federal total claim amount from Form TD1 (claim code amount or BPAF).
    pub federal_claim: Decimal,
    /// TCP: provincial or territorial total claim amount from the provincial TD1. Not used
    /// for Quebec.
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
    /// L: additional tax per pay requested on Form TD1.
    pub additional_tax: Decimal,
    /// F: RPP, RRSP, PRPP or RCA contributions deducted from this pay. Lowers taxable income
    /// only (not pensionable or insurable earnings).
    #[serde(default)]
    pub rpp_rrsp: Decimal,
    /// F2: alimony or maintenance deducted from this pay under a legal document dated before
    /// May 1, 1997.
    #[serde(default)]
    pub support: Decimal,
    /// U1: union dues deducted from this pay.
    #[serde(default)]
    pub union_dues: Decimal,
    /// HD: annual deduction for living in a prescribed zone (Form TD1). A yearly amount,
    /// subtracted once from A.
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
}

/// The deductions for one pay. `cpp` is the employee's base plus first additional CPP
/// (C in T4127); `cpp2` is the second additional (C2). `provincial_tax` is the remainder
/// of `total_tax` after `federal_tax`, so the two always add up to `total_tax`.
///
/// For a Quebec pay, `cpp`, `cpp2`, `employer_cpp` and `employer_cpp2` are QPP and QPP2,
/// and `ei` and `employer_ei` are EI at the Quebec rate.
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Quebec has its own income tax, which is not calculated yet; T4127 Step 5 does not
    /// cover it.
    QuebecNotSupported,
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
/// A Quebec pay is `Err(Error::QuebecNotSupported)`: see [`calculate_federal`].
pub fn calculate(pay: &Pay) -> Result<Deductions, Error> {
    if pay.province == Province::QC {
        return Err(Error::QuebecNotSupported);
    }
    let rates = rates::rate_set_for(pay.pay_date)?;
    calc::run(rates, pay, true)
}

/// Calculate one pay's CPP or QPP, EI, QPIP and federal income tax, for any province or
/// territory including Quebec. `provincial_tax` and `bonus_provincial_tax` are zero and
/// `total_tax` is `federal_tax` plus `additional_tax`.
pub fn calculate_federal(pay: &Pay) -> Result<Deductions, Error> {
    let rates = rates::rate_set_for(pay.pay_date)?;
    calc::run(rates, pay, false)
}
