//! Rate tables for one T4127 edition, and the lookup from a pay date to its edition.
//!
//! Values for each edition live in their own module (`rates/ed123.rs`, `rates/ed124.rs`).
//! Nothing falls back to an older table: a date outside every edition's validity is an error.

use std::sync::OnceLock;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal::RoundingStrategy;

use crate::{Error, Province};

pub mod ed123;
pub mod ed124;

/// One bracket of Table 8.1: the lower threshold of A, the rate (R or V) and the
/// constant (K or KP) that makes `rate × A − constant` the tax on the whole of A.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bracket {
    pub threshold: Decimal,
    pub rate: Decimal,
    pub constant: Decimal,
}

/// Ontario surtax (V1) on the basic provincial tax T4.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Surtax {
    pub first_threshold: Decimal,
    pub first_rate: Decimal,
    pub second_threshold: Decimal,
    pub second_rate: Decimal,
}

/// Provincial tax reduction S (T4127 Step 5). `Y` (dependants) is not an input
/// and is treated as zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reduction {
    None,
    /// Ontario: S = lesser of (T4 + V1) and 2 × (S2 + Y) − (T4 + V1), not below zero.
    Ontario {
        s2: Decimal,
    },
    /// British Columbia (July 2026 text): S2 up to `phase_start` of A, then reduced by
    /// `phase_rate` × (A − phase_start), nothing above `phase_end`.
    BritishColumbia {
        s2: Decimal,
        phase_start: Decimal,
        phase_end: Decimal,
        phase_rate: Decimal,
    },
}

/// Alberta supplemental credit K5P: ((K1P + K2P) − threshold) × rate, not below zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Supplemental {
    pub threshold: Decimal,
    pub rate: Decimal,
}

/// One band of the Ontario Health Premium V2: V2 = min(cap, base + rate × (A − lower)),
/// for lower < A ≤ upper (no upper bound on the last band).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OhpBand {
    pub lower: Decimal,
    pub upper: Option<Decimal>,
    pub base: Decimal,
    pub rate: Decimal,
    pub cap: Decimal,
}

/// The tax tables of one jurisdiction (federal, or one province or territory).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Jurisdiction {
    /// Table 8.1 brackets, ascending. The first bracket's rate is the lowest rate.
    pub brackets: Vec<Bracket>,
    /// Basic personal amount (Table 8.2) used when no TD1 is on file. The calculation
    /// uses `Pay::federal_claim` / `provincial_claim`, or this amount when the matching
    /// `*_claim_basic` flag is on.
    pub basic_amount: Decimal,
    /// Table 8.2's "Index rate" of the edition's year: the rate that took last year's
    /// personal amounts to this year's (T4127 Chapter 2, Option 1 indexing). `None` where the
    /// table shows "–" (no indexing).
    pub index_rate: Option<Decimal>,
    /// Canada employment amount (CEA), where the jurisdiction has one (federal, Yukon).
    pub cea: Option<Decimal>,
    pub reduction: Reduction,
    pub surtax: Option<Surtax>,
    pub supplemental: Option<Supplemental>,
}

impl Jurisdiction {
    /// The lowest rate of the jurisdiction (used for K1, K2, K4 and K1P/K2P).
    pub fn lowest_rate(&self) -> Decimal {
        self.brackets[0].rate
    }

    /// The bracket in which the annual taxable income `a` falls.
    pub fn bracket_for(&self, a: Decimal) -> &Bracket {
        self.brackets
            .iter()
            .rev()
            .find(|b| a >= b.threshold)
            .unwrap_or(&self.brackets[0])
    }
}

/// Table 8.3 / 8.4 / 8.5 / 8.6: CPP and the second additional contribution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CppRates {
    /// YMPE: Year's Maximum Pensionable Earnings.
    pub ympe: Decimal,
    /// YAMPE: Year's Additional Maximum Pensionable Earnings.
    pub yampe: Decimal,
    /// Annual basic exemption (3,500.00), divided by the pay periods.
    pub basic_exemption: Decimal,
    /// Base rate (0.0495) and total base + first additional rate (0.0595).
    pub base_rate: Decimal,
    pub total_rate: Decimal,
    /// Maximum base contribution (3,519.45) and maximum total base + first additional
    /// employee contribution (4,230.45), both per full year.
    pub max_base: Decimal,
    pub max_total: Decimal,
    /// Second additional rate (0.04) and its annual maximum (416.00).
    pub second_rate: Decimal,
    pub max_second: Decimal,
}

/// Table 8.7: Employment Insurance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EiRates {
    /// Maximum annual insurable earnings (68,900.00).
    pub max_insurable: Decimal,
    /// Employee rate (0.0163) and maximum annual employee premium (1,123.07).
    pub rate: Decimal,
    pub max_employee: Decimal,
    /// Employer premium = this multiple of the employee premium (1.4).
    pub employer_multiplier: Decimal,
}

/// Table 8.8: Quebec Parental Insurance Plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QpipRates {
    /// Maximum annual insurable earnings.
    pub max_insurable: Decimal,
    /// Employee and employer rates.
    pub rate: Decimal,
    pub employer_rate: Decimal,
    /// Maximum annual employee and employer premiums.
    pub max_employee: Decimal,
    pub max_employer: Decimal,
}

/// A basic personal amount that phases out with net income NI (= A + HD), as the BPAF
/// and BPAMB formulas of T4127 Chapter 2 define it:
///
/// - NI ≤ `start`: `max`;
/// - `start` < NI < `end`: `max − (NI − start) × ((max − min) / (end − start))`, the
///   division unrounded and the result rounded to cents;
/// - NI ≥ `end`: `min`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhaseOut {
    pub max: Decimal,
    pub min: Decimal,
    pub start: Decimal,
    pub end: Decimal,
}

impl PhaseOut {
    /// The amount at net income `ni`.
    pub fn at(&self, ni: Decimal) -> Decimal {
        let amount = if ni <= self.start {
            self.max
        } else if ni < self.end {
            self.max - (ni - self.start) * ((self.max - self.min) / (self.end - self.start))
        } else {
            self.min
        };
        to_cents(amount)
    }
}

/// Quebec income tax values (Revenu Québec, TP-1015.F-V section 2.1.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuebecRates {
    /// Rate T and constant K by annual taxable income I, ascending.
    pub brackets: Vec<Bracket>,
    /// Basic personal amount (E when no TP-1015.3-V is on file). The calculation uses
    /// the claim it is given, or this amount when `provincial_claim_basic` is on.
    pub basic_amount: Decimal,
    /// Rate of the deduction for workers, H.
    pub worker_deduction_rate: Decimal,
    /// Yearly maximum of the deduction for workers.
    pub worker_deduction_max: Decimal,
    /// Rate applied to the personal tax credits E.
    pub credit_rate: Decimal,
}

impl QuebecRates {
    /// The bracket of annual taxable income `i`. A threshold itself is in the bracket below
    /// ("not more than $54,345"), where the two do not give quite the same tax.
    pub fn bracket_for(&self, i: Decimal) -> &Bracket {
        self.brackets
            .iter()
            .rev()
            .find(|b| i > b.threshold)
            .unwrap_or(&self.brackets[0])
    }
}

/// A complete rate set for one T4127 edition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateSet {
    pub edition: u32,
    pub effective: NaiveDate,
    pub valid_until: NaiveDate,
    pub federal: Jurisdiction,
    pub provinces: Vec<(Province, Jurisdiction)>,
    pub cpp: CppRates,
    pub ei: EiRates,
    /// Quebec Pension Plan, in the shape of `cpp`.
    pub qpp: CppRates,
    /// EI for employment in Quebec.
    pub ei_quebec: EiRates,
    pub qpip: QpipRates,
    /// Share of the basic federal tax T3 abated for employees in Quebec (0.165).
    pub quebec_abatement: Decimal,
    /// Quebec income tax (Revenu Québec). `None` when Revenu Québec has not published the
    /// tables for the edition's dates.
    pub quebec: Option<QuebecRates>,
    /// Ontario Health Premium bands (V2), ascending by `lower`.
    pub ohp: Vec<OhpBand>,
    /// Federal basic personal amount formula (BPAF). Yukon's BPAYT is the same formula.
    pub bpaf: PhaseOut,
    /// Manitoba basic personal amount formula (BPAMB).
    pub bpamb: PhaseOut,
}

impl RateSet {
    /// The tables for a provincial or territorial jurisdiction. Quebec has none: calling
    /// this with `Province::QC` panics.
    pub fn province(&self, province: Province) -> &Jurisdiction {
        self.provinces
            .iter()
            .find(|(p, _)| *p == province)
            .map(|(_, j)| j)
            .expect("every Province but QC has a jurisdiction in each rate set")
    }

    /// Federal basic personal amount (BPAF) at net income `ni` (A + HD), for TC when no
    /// federal TD1 is on file. Yukon's BPAYT is the same amount.
    pub fn federal_basic_personal_amount(&self, ni: Decimal) -> Decimal {
        self.bpaf.at(ni)
    }

    /// Manitoba basic personal amount (BPAMB) at net income `ni`, for TCP when no TD1MB
    /// is on file.
    pub fn manitoba_basic_personal_amount(&self, ni: Decimal) -> Decimal {
        self.bpamb.at(ni)
    }

    /// `"124 (2027-01-01 to 2027-12-31)"`: the edition number and its validity.
    pub fn describe(&self) -> String {
        format!(
            "{} ({} to {})",
            self.edition, self.effective, self.valid_until
        )
    }
}

/// Every edition the crate holds, oldest first.
pub fn editions() -> &'static [RateSet] {
    static ALL: OnceLock<Vec<RateSet>> = OnceLock::new();
    ALL.get_or_init(|| vec![ed123::rate_set(), ed124::rate_set()])
}

/// The rate set in force on `date`. Errors (never falls back) when no edition covers it.
pub fn rate_set_for(date: NaiveDate) -> Result<&'static RateSet, Error> {
    let all = editions();
    all.iter()
        .find(|set| set.effective <= date && date <= set.valid_until)
        .ok_or(Error::DateOutOfRange {
            date,
            effective: all[0].effective,
            valid_until: all[all.len() - 1].valid_until,
        })
}

fn to_cents(amount: Decimal) -> Decimal {
    amount.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}
