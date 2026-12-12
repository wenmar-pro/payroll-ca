//! The T4127 Option 1 formulas. Each named factor is rounded to cents where the text
//! and its worked examples round it (CPP, EI, K's, F5, A, T3, T4, V1, V2, S, T2);
//! rate ratios and products inside a formula stay unrounded.
//!
//! A Quebec pay uses the QPP and Quebec EI tables, adds QPIP, takes K2Q for K2 and the
//! abatement off T3, and has no T4127 provincial steps: its income tax is Revenu Québec's
//! (TP-1015.F-V section 2.1.1), with factors recorded as `Q:` names.

use chrono::Datelike;
use rust_decimal::{Decimal, RoundingStrategy, dec};

use crate::rates::{CppRates, Jurisdiction, OhpBand, QuebecRates, RateSet, Reduction};
use crate::{Deductions, Error, Pay, Province};

/// Round half up to cents (T4127 Chapter 1).
fn cents(x: Decimal) -> Decimal {
    x.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

/// Drop digits past the cent (the CPP basic exemption per pay period).
fn truncate_cents(x: Decimal) -> Decimal {
    x.round_dp_with_strategy(2, RoundingStrategy::ToZero)
}

/// PM: months in the pay's calendar year during which CPP is deducted, and whether the
/// pay's own month is one of them. Without a birth date CPP applies all year.
///
/// Starts with the first pay dated in the month after the 18th birthday; stops after the
/// last pay dated in the month of the 70th birthday (T4127 Chapter 6, "Special CPP
/// situations"). Only months matter, so the day of the birth date does not.
fn contribution_months(pay: &Pay) -> (u32, bool) {
    let index = |year: i32, month0: u32| year * 12 + month0 as i32;
    match pay.birth_date {
        None => (12, true),
        Some(birth) => {
            let start = index(birth.year() + 18, birth.month0()) + 1;
            let end = index(birth.year() + 70, birth.month0());
            let year = pay.pay_date.year();
            let pm = (0..12u32)
                .filter(|m| {
                    let i = index(year, *m);
                    i >= start && i <= end
                })
                .count() as u32;
            let pay_index = index(year, pay.pay_date.month0());
            (pm, pay_index >= start && pay_index <= end)
        }
    }
}

fn validate(pay: &Pay) -> Result<(), Error> {
    if !(1..=366).contains(&pay.periods_per_year) {
        return Err(Error::InvalidPay(
            "periods_per_year must be from 1 to 366".into(),
        ));
    }
    let amounts = [
        ("gross_taxable", pay.gross_taxable),
        ("pensionable", pay.pensionable),
        ("insurable", pay.insurable),
        ("federal_claim", pay.federal_claim),
        ("provincial_claim", pay.provincial_claim),
        ("ytd_cpp_base_and_first", pay.ytd_cpp_base_and_first),
        ("ytd_cpp2", pay.ytd_cpp2),
        ("ytd_ei", pay.ytd_ei),
        ("ytd_pensionable", pay.ytd_pensionable),
        ("additional_tax", pay.additional_tax),
        ("rpp_rrsp", pay.rpp_rrsp),
        ("support", pay.support),
        ("union_dues", pay.union_dues),
        ("prescribed_zone", pay.prescribed_zone),
        ("bonus", pay.bonus),
        ("ytd_bonus", pay.ytd_bonus),
        ("ytd_bonus_cpp_additional", pay.ytd_bonus_cpp_additional),
        ("ytd_qpip", pay.ytd_qpip),
        ("ytd_qpip_employer", pay.ytd_qpip_employer),
        ("qpip_earnings", pay.qpip_earnings.unwrap_or(Decimal::ZERO)),
        ("quebec_deductions", pay.quebec_deductions),
        ("quebec_additional_tax", pay.quebec_additional_tax),
    ];
    for (name, value) in amounts {
        if value < Decimal::ZERO {
            return Err(Error::InvalidPay(format!("{name} must not be negative")));
        }
    }
    if pay.province == Province::QC && pay.bonus > Decimal::ZERO {
        return Err(Error::InvalidPay(
            "a bonus in Quebec is not supported yet".into(),
        ));
    }
    Ok(())
}

/// Ontario Health Premium V2 on annual taxable income `a`.
fn ontario_health_premium(bands: &[OhpBand], a: Decimal) -> Decimal {
    for band in bands {
        let above = a > band.lower;
        let within = band.upper.is_none_or(|upper| a <= upper);
        if above && within {
            return (band.base + band.rate * (a - band.lower)).min(band.cap);
        }
    }
    Decimal::ZERO
}

/// Named factors, in the order they are computed.
#[derive(Default)]
struct Factors(Vec<(String, Decimal)>);

impl Factors {
    fn put(&mut self, name: &str, value: Decimal) -> Decimal {
        self.0.push((name.to_string(), value));
        value
    }

    /// `put` under `name` + `tag` (`""` for the pay, `" with B"` / `" without B"` for TB).
    fn tagged(&mut self, name: &str, tag: &str, value: Decimal) -> Decimal {
        self.put(&format!("{name}{tag}"), value)
    }
}

/// Quebec income tax for one pay, A (TP-1015.F-V section 2.1.1, regular payments), including
/// L. `csa` is the deduction for additional QPP contributions: with no lump sum, F5Q. J1, K1,
/// Q and Q1 are not inputs and are zero.
fn quebec_tax(q: &QuebecRates, pay: &Pay, p: Decimal, csa: Decimal, f: &mut Factors) -> Decimal {
    // Step 1: I = P × (G − F − H − CSA) − J.
    let h = f.put(
        "Q:H",
        cents((q.worker_deduction_rate * pay.gross_taxable).min(q.worker_deduction_max / p)),
    );
    f.put("Q:CSA", csa);
    let per_pay = pay.gross_taxable - pay.rpp_rrsp - h - csa;
    let income = f.put(
        "Q:I",
        cents((p * per_pay - pay.quebec_deductions).max(Decimal::ZERO)),
    );

    // Step 2: Y = (T × I) − K − (0.14 × E), with E to the dollar.
    let bracket = q.bracket_for(income);
    f.put("Q:T", bracket.rate);
    f.put("Q:K", bracket.constant);
    let claim = if pay.provincial_claim_basic {
        q.basic_amount
    } else {
        pay.provincial_claim
    };
    let e = f.put(
        "Q:E",
        claim.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero),
    );
    let y = f.put(
        "Q:Y",
        cents((bracket.rate * income - bracket.constant - q.credit_rate * e).max(Decimal::ZERO)),
    );

    // Step 3: A = (Y ÷ P) + L.
    f.put("Q:A", cents(y / p + pay.quebec_additional_tax))
}

/// `provincial` asks for the provincial or territorial tax: T4127 Steps 4 and 5, or Quebec's
/// own formulas.
pub(crate) fn run(rates: &RateSet, pay: &Pay, provincial: bool) -> Result<Deductions, Error> {
    validate(pay)?;
    let quebec = pay.province == Province::QC;
    let jur_p: Option<&Jurisdiction> =
        (provincial && !quebec).then(|| rates.province(pay.province));
    let quebec_rates: Option<&QuebecRates> = if provincial && quebec {
        Some(
            rates
                .quebec
                .as_ref()
                .ok_or(Error::QuebecTablesUnavailable { date: pay.pay_date })?,
        )
    } else {
        None
    };
    // Round an employee QPP, QPP2 or QPIP amount: in Quebec, one above zero but under a
    // cent is a cent (Revenu Québec, TP-1015.F-V).
    let premium = |x: Decimal| -> Decimal {
        if quebec && x > Decimal::ZERO && x < dec!(0.01) {
            dec!(0.01)
        } else {
            cents(x.max(Decimal::ZERO))
        }
    };
    let mut f = Factors::default();

    let p = Decimal::from(pay.periods_per_year);
    let (pm, in_window) = contribution_months(pay);
    f.put("P", p);
    f.put("PM", Decimal::from(pm));
    let pm_ratio = Decimal::from(pm) / dec!(12);

    // Prorated annual CPP (or QPP) maxima for this year's PM.
    let (cpp, ei_rates) = if quebec {
        (&rates.qpp, &rates.ei_quebec)
    } else {
        (&rates.cpp, &rates.ei)
    };
    let max_total = cpp.max_total * pm_ratio;
    let max_base = cpp.max_base * pm_ratio;
    let max_second = cpp.max_second * pm_ratio;
    let ympe_prorated = cpp.ympe * pm_ratio;
    let ei_max = ei_rates.max_employee;

    // C: CPP base and first additional for the pay (T4127 Chapter 6). C and EI are
    // functions of the earnings they are on, so the bonus's parts can be taken off them.
    let cpp_on = |pensionable: Decimal| -> Decimal {
        if pay.cpp_exempt || !in_window {
            return Decimal::ZERO;
        }
        let exemption = truncate_cents(cpp.basic_exemption / p);
        let limit_by_max = max_total - pay.ytd_cpp_base_and_first;
        let limit_by_pay = cpp.total_rate * (pensionable - exemption);
        premium(limit_by_max.min(limit_by_pay))
    };
    let c = f.put("C", cpp_on(pay.pensionable));

    // C2: second additional CPP (YMPE to YAMPE band, capped at 416 per year).
    let c2 = if pay.cpp_exempt || !in_window {
        Decimal::ZERO
    } else {
        let w = pay.ytd_pensionable.max(ympe_prorated);
        let limit_by_max = max_second - pay.ytd_cpp2;
        let limit_by_pay = (pay.ytd_pensionable + pay.pensionable - w) * cpp.second_rate;
        premium(limit_by_max.min(limit_by_pay))
    };
    f.put("C2", c2);

    // EI premium (Chapter 7).
    let ei_on = |insurable: Decimal| -> Decimal {
        if pay.ei_exempt {
            return Decimal::ZERO;
        }
        let by_max = ei_max - pay.ytd_ei;
        let by_pay = ei_rates.rate * insurable;
        cents(by_max.min(by_pay).max(Decimal::ZERO))
    };
    let ei = f.put("EI", ei_on(pay.insurable));
    let employer_ei = cents(ei * ei_rates.employer_multiplier);

    // QPIP (TP-1015.F-V sections 4.1 and 4.2), on S4.
    let qpip_earnings = pay.qpip_earnings.unwrap_or(pay.insurable);
    let (qpip, employer_qpip) = if quebec {
        let q = &rates.qpip;
        let employee = premium((q.max_employee - pay.ytd_qpip).min(q.rate * qpip_earnings));
        let employer = cents(
            (q.max_employer - pay.ytd_qpip_employer)
                .min(q.employer_rate * qpip_earnings)
                .max(Decimal::ZERO),
        );
        (f.put("QPIP", employee), f.put("employer QPIP", employer))
    } else {
        (Decimal::ZERO, Decimal::ZERO)
    };

    // B' : the pensionable part of the bonus (T4127: exclude non-pensionable income from B).
    let b_pens = pay.bonus.min(pay.pensionable);
    // C and EI without the bonus: the regular pay's parts of C and EI, for K2.
    let (c_reg, ei_reg) = if pay.bonus > Decimal::ZERO {
        (
            f.put("C without B", cpp_on(pay.pensionable - b_pens)),
            f.put(
                "EI without B",
                ei_on(pay.insurable - pay.bonus.min(pay.insurable)),
            ),
        )
    } else {
        (c, ei)
    };

    // F5 (F5Q in Quebec): CPP additional contributions deductible from taxable income. The first
    // additional rate (0.01) is the total rate less the base rate.
    let f5 = cents(c * ((cpp.total_rate - cpp.base_rate) / cpp.total_rate) + c2);
    f.put(if quebec { "F5Q" } else { "F5" }, f5);
    // F5A = F5 × ((PI − B)/PI); F5B = F5 × (B/PI) (T4127 Chapter 4).
    let (f5a, f5b) = if pay.pensionable > Decimal::ZERO {
        (
            cents(f5 * (pay.pensionable - b_pens) / pay.pensionable),
            cents(f5 * b_pens / pay.pensionable),
        )
    } else {
        (Decimal::ZERO, Decimal::ZERO)
    };
    f.put("F5A", f5a);
    if pay.bonus > Decimal::ZERO {
        f.put("F5B", f5b);
    }

    // Step 1: A = [P × (I − F − F2 − F5A − U1)] − HD − F1 (F1 is not an input). HD is
    // annual and is subtracted once, not multiplied by P.
    f.put("F", pay.rpp_rrsp);
    f.put("F2", pay.support);
    f.put("U1", pay.union_dues);
    f.put("HD", pay.prescribed_zone);
    let per_pay = pay.gross_taxable - pay.rpp_rrsp - pay.support - f5a - pay.union_dues;
    let a = cents(p * per_pay - pay.prescribed_zone);
    f.put("A", a);
    let at_max = (
        c + pay.ytd_cpp_base_and_first >= max_total,
        ei + pay.ytd_ei >= ei_max,
    );

    // The regular tax of the pay (Steps 2 to 5) on A, with K2 from the pay's own C and EI.
    let (federal_tax, provincial_tax_t2) = if a < Decimal::ZERO {
        // T4127: if A is negative, T = L.
        (Decimal::ZERO, Decimal::ZERO)
    } else {
        let (base_cpp_annual, ei_annual) = k2_bases(
            cpp,
            ei_max,
            p,
            c_reg,
            ei_reg,
            &[],
            Decimal::ZERO,
            max_base,
            at_max,
            false,
        );
        let gross_annual = p * pay.gross_taxable;
        // K2Q's third term: P × IE × the QPIP rate, the maximum itself from the pay that
        // reaches it (T4127 Chapter 4). IE here is the QPIP earnings S4.
        let qpip_annual = if !quebec {
            Decimal::ZERO
        } else if qpip + pay.ytd_qpip >= rates.qpip.max_employee {
            rates.qpip.max_employee
        } else {
            (p * qpip_earnings * rates.qpip.rate).min(rates.qpip.max_employee)
        };
        federal_and_provincial(
            rates,
            pay,
            jur_p,
            &mut f,
            "",
            RunValues {
                a,
                base_cpp_annual,
                ei_annual,
                qpip_annual,
                gross_annual,
            },
        )
    };

    // TB: the tax on the bonus (T4127 Chapter 4, regular bonus calculation).
    let (bonus_federal, bonus_provincial) = if pay.bonus > Decimal::ZERO {
        f.put("B", pay.bonus);
        f.put("B1", pay.ytd_bonus);
        f.put("F5BYTD", pay.ytd_bonus_cpp_additional);
        let regular = (p * per_pay - pay.prescribed_zone).max(Decimal::ZERO);
        let b = (pay.bonus - f5b).max(Decimal::ZERO); // F3 is not an input
        let b1 = (pay.ytd_bonus - pay.ytd_bonus_cpp_additional).max(Decimal::ZERO); // nor F4
        let a_with = f.put("A with B", cents(regular + b + b1));
        let a_without = f.put("A without B", cents(regular + b1));
        if a_with <= dec!(5000) {
            // "If the result above is less than or equal to $5,000, deduct 15% tax."
            (cents(dec!(0.15) * pay.bonus), Decimal::ZERO)
        } else {
            // B1's CPP and EI at the rates (T4127's example: 0.0595 × 1,500, 0.0163 × 1,500).
            let b1_cpp = cpp.total_rate * pay.ytd_bonus;
            let b1_ei = ei_rates.rate * pay.ytd_bonus;
            let (base_w, ei_w) = k2_bases(
                cpp,
                ei_max,
                p,
                c_reg,
                ei_reg,
                &[c - c_reg, b1_cpp],
                (ei - ei_reg) + b1_ei,
                max_base,
                at_max,
                true,
            );
            let (base_o, ei_o) = k2_bases(
                cpp,
                ei_max,
                p,
                c_reg,
                ei_reg,
                &[b1_cpp],
                b1_ei,
                max_base,
                at_max,
                true,
            );
            let gross = p * pay.gross_taxable;
            let (t1w, t2w) = federal_and_provincial(
                rates,
                pay,
                jur_p,
                &mut f,
                " with B",
                RunValues {
                    a: a_with,
                    base_cpp_annual: base_w,
                    ei_annual: ei_w,
                    qpip_annual: Decimal::ZERO, // no bonus in Quebec
                    gross_annual: gross + pay.bonus + pay.ytd_bonus,
                },
            );
            let (t1o, t2o) = federal_and_provincial(
                rates,
                pay,
                jur_p,
                &mut f,
                " without B",
                RunValues {
                    a: a_without,
                    base_cpp_annual: base_o,
                    ei_annual: ei_o,
                    qpip_annual: Decimal::ZERO,
                    gross_annual: gross + pay.ytd_bonus,
                },
            );
            (
                cents((t1w - t1o).max(Decimal::ZERO)),
                cents((t2w - t2o).max(Decimal::ZERO)),
            )
        }
    } else {
        (Decimal::ZERO, Decimal::ZERO)
    };
    if pay.bonus > Decimal::ZERO {
        f.put("TB", bonus_federal + bonus_provincial);
    }

    // Step 6: T = (T1 + T2) / P + L. Federal and provincial are each rounded to cents
    // and T is their sum, as PDOC shows them (rounding the total once can differ by a cent).
    let federal_per_pay = cents(federal_tax / p) + bonus_federal;
    // In Quebec there is no T2: the provincial tax is Revenu Québec's A, where CSA is F5Q
    // (a Quebec bonus is an error, so there is no lump sum to take out of it).
    let provincial_per_pay = match quebec_rates {
        Some(q) => quebec_tax(q, pay, p, f5, &mut f),
        None => cents(provincial_tax_t2 / p) + bonus_provincial,
    };
    let total_tax = federal_per_pay + provincial_per_pay + pay.additional_tax;
    f.put("L", pay.additional_tax);
    f.put("T", total_tax);

    Ok(Deductions {
        federal_tax: federal_per_pay,
        provincial_tax: provincial_per_pay,
        total_tax,
        cpp: c,
        cpp2: c2,
        ei,
        employer_cpp: c,
        employer_cpp2: c2,
        employer_ei,
        bonus_federal_tax: bonus_federal,
        bonus_provincial_tax: bonus_provincial,
        qpip,
        employer_qpip,
        factors: f.0,
    })
}

/// Values shared by the federal and provincial steps.
struct RunValues {
    a: Decimal,
    /// The K2 base-CPP amount for the year (before the lowest rate), already capped.
    base_cpp_annual: Decimal,
    /// The K2 EI amount for the year, already capped.
    ei_annual: Decimal,
    /// K2Q's QPIP amount for the year, already capped; zero outside Quebec.
    qpip_annual: Decimal,
    /// Annual gross employment income for K4 and K4P (T4127 Step 2, K4 footnote).
    gross_annual: Decimal,
}

/// K2's base-CPP and EI amounts for the year: `p × c × (base/total)` plus each extra CPP amount
/// `× (base/total)`, and `p × ei` plus the extra EI, each capped at the year's maximum; from the
/// pay that reaches a maximum on, the maximum itself (T4127 Chapter 4 note after K2, and PDOC).
///
/// Rounding follows PDOC, which rounds differently on the two paths (probed 2026-12-07):
/// - a regular pay rounds the annual base-CPP amount to cents (`cents(p × c × base/total)`);
/// - the bonus method rounds per pay, as T4127's bonus example does:
///   `p × cents(c × base/total) + Σ cents(extra × base/total)`.
#[allow(clippy::too_many_arguments)]
fn k2_bases(
    cpp: &CppRates,
    ei_max: Decimal,
    p: Decimal,
    c: Decimal,
    ei: Decimal,
    extra_cpp: &[Decimal],
    extra_ei: Decimal,
    max_base: Decimal,
    at_max: (bool, bool),
    bonus_rounding: bool,
) -> (Decimal, Decimal) {
    let ratio = cpp.base_rate / cpp.total_rate;
    let base = if at_max.0 {
        max_base
    } else if bonus_rounding {
        let extra: Decimal = extra_cpp.iter().map(|x| cents(x * ratio)).sum();
        (p * cents(c * ratio) + extra).min(max_base)
    } else {
        let extra: Decimal = extra_cpp.iter().map(|x| x * ratio).sum();
        cents((p * c * ratio + extra).min(max_base))
    };
    let ei_annual = if at_max.1 {
        ei_max
    } else {
        (p * ei + extra_ei).min(ei_max)
    };
    (base, ei_annual)
}

/// Steps 2 to 5: returns (T1, T2), the annual federal and provincial tax deductions. Without
/// `jur_p` (Quebec, or federal only) Steps 4 and 5 are skipped and T2 is zero.
fn federal_and_provincial(
    rates: &RateSet,
    pay: &Pay,
    jur_p: Option<&Jurisdiction>,
    f: &mut Factors,
    tag: &str,
    v: RunValues,
) -> (Decimal, Decimal) {
    let RunValues {
        a,
        base_cpp_annual,
        ei_annual,
        qpip_annual,
        gross_annual,
    } = v;
    let quebec = pay.province == Province::QC;
    // NI = A + HD: the net income at which BPAF/BPAMB/BPAYT phase out.
    let ni = a + pay.prescribed_zone;

    // Step 2: federal T3.
    let fed = &rates.federal;
    let low_f = fed.lowest_rate();
    let fb = fed.bracket_for(a);
    f.tagged("R", tag, fb.rate);
    f.tagged("K", tag, fb.constant);
    let tc = if pay.federal_claim_basic {
        f.tagged("BPAF", tag, rates.federal_basic_personal_amount(ni))
    } else {
        pay.federal_claim
    };
    let k1 = f.tagged("K1", tag, cents(low_f * tc));
    let k2 = f.tagged(
        if quebec { "K2Q" } else { "K2" },
        tag,
        cents(low_f * base_cpp_annual) + cents(low_f * ei_annual) + cents(low_f * qpip_annual),
    );
    let k3 = Decimal::ZERO;
    let cea_f = fed.cea.unwrap_or(Decimal::ZERO);
    let k4 = f.tagged("K4", tag, cents((low_f * gross_annual).min(low_f * cea_f)));
    let t3 = f.tagged(
        "T3",
        tag,
        cents((fb.rate * a - fb.constant - k1 - k2 - k3 - k4).max(Decimal::ZERO)),
    );
    // LCF is not an input, so T1 = T3, less the Quebec abatement in Quebec.
    let t1 = if quebec {
        cents((t3 - rates.quebec_abatement * t3).max(Decimal::ZERO))
    } else {
        t3
    };
    let t1 = f.tagged("T1", tag, t1);

    let Some(jur_p) = jur_p else {
        return (t1, Decimal::ZERO);
    };

    // Steps 4 and 5: provincial T4, V1, V2, S, T2.
    let low_p = jur_p.lowest_rate();
    let pb = jur_p.bracket_for(a);
    f.tagged("V", tag, pb.rate);
    f.tagged("KP", tag, pb.constant);
    let tcp = if pay.provincial_claim_basic {
        match pay.province {
            Province::MB => f.tagged("BPAMB", tag, rates.manitoba_basic_personal_amount(ni)),
            Province::YT => f.tagged("BPAYT", tag, rates.federal_basic_personal_amount(ni)),
            _ => f.tagged("TCP", tag, jur_p.basic_amount),
        }
    } else {
        pay.provincial_claim
    };
    let k1p = f.tagged("K1P", tag, cents(low_p * tcp));
    let k2p = f.tagged(
        "K2P",
        tag,
        cents(low_p * base_cpp_annual) + cents(low_p * ei_annual),
    );
    let k4p = match jur_p.cea {
        Some(cea) => f.tagged("K4P", tag, cents((low_p * gross_annual).min(low_p * cea))),
        None => Decimal::ZERO,
    };
    let k5p = match &jur_p.supplemental {
        Some(s) => f.tagged(
            "K5P",
            tag,
            cents(((k1p + k2p - s.threshold) * s.rate).max(Decimal::ZERO)),
        ),
        None => Decimal::ZERO,
    };
    let t4 = f.tagged(
        "T4",
        tag,
        cents((pb.rate * a - pb.constant - k1p - k2p - k4p - k5p).max(Decimal::ZERO)),
    );

    let v1 = match &jur_p.surtax {
        Some(s) if t4 > s.first_threshold => {
            let mut v1 = s.first_rate * (t4 - s.first_threshold);
            if t4 > s.second_threshold {
                v1 += s.second_rate * (t4 - s.second_threshold);
            }
            f.tagged("V1", tag, cents(v1))
        }
        Some(_) => f.tagged("V1", tag, Decimal::ZERO),
        None => Decimal::ZERO,
    };

    // V2 is the Ontario Health Premium; it is the only province with that item.
    let v2 = if pay.province == Province::ON {
        f.tagged("V2", tag, cents(ontario_health_premium(&rates.ohp, a)))
    } else {
        Decimal::ZERO
    };

    let s = match &jur_p.reduction {
        Reduction::None => Decimal::ZERO,
        Reduction::Ontario { s2 } => {
            // Y (dependants) is not an input and is zero.
            let x = t4 + v1;
            f.tagged("S", tag, cents(x.min(dec!(2) * *s2 - x).max(Decimal::ZERO)))
        }
        Reduction::BritishColumbia {
            s2,
            phase_start,
            phase_end,
            phase_rate,
        } => {
            let raw = if a <= *phase_start {
                t4.min(*s2)
            } else if a <= *phase_end {
                t4.min(*s2 - (a - *phase_start) * *phase_rate)
            } else {
                Decimal::ZERO
            };
            f.tagged("S", tag, cents(raw.max(Decimal::ZERO)))
        }
    };

    // LCP (labour-sponsored credit) is not an input, so it is zero.
    let t2 = f.tagged("T2", tag, cents((t4 + v1 + v2 - s).max(Decimal::ZERO)));
    (t1, t2)
}
