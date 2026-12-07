# Pre-tax deductions (F, F2, U1, HD) and the bonus method

**Goal:** `Pay` gains the T4127 inputs that lower taxable income — `rpp_rrsp` (F), `support`
(F2), `union_dues` (U1), `prescribed_zone` (HD, annual) — and a non-periodic payment,
`bonus` (B), taxed by T4127's regular bonus calculation with `ytd_bonus` (B1) and
`ytd_bonus_cpp_additional` (F5BYTD). `Deductions` gains `bonus_federal_tax` and
`bonus_provincial_tax`. Every new field defaults to zero in JSON, and a pay with all of them
zero calculates exactly as today (every existing test and `cases/*.csv` row passes unchanged).

**Why:** Wenmar (the first user, which pins this repository by git rev) needs RPP/RRSP and
union-dues deductions to lower taxable income, and bonuses taxed by the bonus method instead of
being annualized as if paid every period.

**Sources.** The formulas are in the January 2026 text (122nd edition),
`reference/t4127-123/t4127-jan-123.txt`; the July 2026 text (`t4127-123.txt`, the 123rd edition
this crate implements) says at its line 329: "As the Option 1 – Tax formulas have not changed,
they have not been reproduced." `reference/` is gitignored; in a worktree it is a link to the
main checkout's (`.dangle/copy`). The lines this plan implements are quoted below with their
section and the line of `t4127-jan-123.txt`; read them there if anything here is unclear.

## The formulas (quoted)

Chapter 3, Table 3.1 Glossary (lines 393–437, 445–449, 524):

> B — Gross bonus, retroactive pay increase, vacation pay when vacation is not taken,
> accumulated overtime payment or other non-periodic payment
> B1 — Gross bonuses, retroactive pay increases, … or other non-periodic payments year-to-date
> (before the pay period)
> F — Payroll deductions for the pay period for employee contributions to a registered pension
> plan (RPP) for current and past services, a registered retirement savings plan (RRSP), to a
> pooled registered pension plan (PRPP), or a retirement compensation arrangement (RCA)
> F2 — Alimony or maintenance payments required by a legal document dated before May 1, 1997,
> to be payroll-deducted
> F3 / F4 — Employee RPP or RRSP contributions deducted from the current / year-to-date
> non-periodic payment
> F5B — Deductions for Canada Pension Plan additional contributions for the pay period deducted
> from the non-periodic payment
> HD — Annual deduction for living in a prescribed zone, as shown on Form TD1
> I — Gross remuneration for the pay period … but does not include bonuses, retroactive pay
> increases, or other non-periodic payments
> IE — Insurable earnings for the pay period, including insurable taxable benefits, bonuses, and
> retroactive pay increases
> PI — Pensionable earnings for the pay period, … including bonuses and retroactive pay
> increases where applicable
> U1 — Union dues for the pay period paid to a trade union, …

Chapter 4, Step 1 (line 575):

> A = [P × (I – F – F2 – F5A – U1 )] – HD – F1. If the result is negative, T = L.

Chapter 4, F5A and F5B (lines 627–635):

> F5A = F5 × ((PI – B)/PI)
> F5B = F5 × (B/PI)
> Note: Exclude non-pensionable income from Factor B

Chapter 4, "Tax calculation formulas for bonuses, retroactive pay increases, and other
non-periodic payments" (lines 746–779):

> Generally, the tax on a bonus (or retroactive pay increase) is calculated by finding the tax
> on the total of regular annual income plus any previous bonuses plus the current bonus and
> subtracting the tax on the total of regular annual income plus any previous bonuses.
>
> TB = The difference between: (i) the annual tax amount (T1 + T2) based on the instructions in
> Step 1 below; (ii) the annual tax amount (T1 + T2) based on the instructions in Step 2 below
>
> (1) Regular bonus calculation — Step 1:
> A = ([P × (I – F – F2 – F5A – U1)] – HD – F1)* + (B – F3 – F5B)** + (B1 – F4 – F5BYTD)**
> \* If the result is negative, enter $0.
> \*\* Result cannot be negative, and the result cannot be negative after deducting CPP and EI.
> Note: If the result above is less than or equal to $5,000, deduct 15% tax (10% in Quebec)
> from the bonus or retroactive pay increase.
>
> Step 2: A = ([P × (I – F – F2 – F5A – U1)] – HD – F1)* + (B1 – F4 – F5BYTD)**
> If I = 0, use the most recent I.

The worked example "Example for regular bonus calculation method" (lines 781–851): weekly
salary 1,000.00, bonus 2,500.00 now, an earlier bonus of 1,500.00 this year with F5BYTD 14.60:

> C = 0.0595 × ($3,500 – ($3,500/52)) = $204.25; F5 = $34.33; F5A = $9.81; F5B = $24.52
> Step 1: A = (52 × ($1,000 – $9.81)) + ($2,500 – $24.52) + ($1,500 – $14.60) = $55,450.76
> K2 = [(0.14 × ((52 × ($55.50 × (0.0495/0.0595))) + ($148.75 × 0.0495/0.0595) + ($89.25 ×
> 0.0495/0.0595), maximum $3,519.45 × (PM/12))) + (0.14 × ((52 × $16.30) + ($40.75 + $24.45),
> maximum $1,123.07))] = $491.63 … T1 = $4,758.06
> Step 2: A = $52,975.28; K2 = $468.60; T1 = $4,434.52
> TB = $4,758.06 – $4,434.52 = $323.54

## How the crate reads them (decisions)

1. **`gross_taxable` stays I and excludes the bonus; `pensionable` and `insurable` include it**,
   exactly as the glossary defines I, PI and IE. C, C2 and EI are computed on the whole PI and IE
   as today. The README and the field docs say so.
2. **The bonus part of C and EI.** `C without B` = C computed on `PI − B'` and `EI without B` =
   EI on `IE − min(B, IE)`, where `B' = min(B, PI)` (T4127: "Exclude non-pensionable income from
   Factor B"). The bonus part is `C − C without B` (the example's 148.75 = 204.25 − 55.50) and
   `EI − EI without B` (40.75). With `bonus = 0`, `C without B = C`.
3. **The regular tax of the pay** (Steps 1 to 6 as today) uses A from Step 1 with F, F2, U1, HD,
   and K2 from `C without B` and `EI without B` (the example's `52 × $55.50` and `52 × $16.30`).
   So a pay with a bonus withholds the regular tax plus TB.
4. **B1's CPP and EI in K2** are `0.0595 × B1` and `0.0163 × B1` (the example's 89.25 and 24.45),
   under the same annual maxima and the same "at the maximum" rule as today.
5. **K2 is not rounded inside.** The example rounds each base-CPP product to cents before
   summing (its K2 491.63 and 468.60); the crate keeps K2's terms unrounded, as it does for
   regular pays (commit ae08aa3 matched PDOC that way). Its K2 values are 491.65 and 468.62,
   T1 4,758.04 and 4,434.50, and **TB is the same, 323.54**. The test asserts TB and A to the
   cent and T1 to the crate's values, with this note.
6. **TB is split** into `bonus_federal_tax = round(T1 step 1 − T1 step 2)` and
   `bonus_provincial_tax = round(T2 step 1 − T2 step 2)`, each not below zero; both are added to
   `federal_tax` and `provincial_tax` (so `total_tax` is still their sum plus L). When Step 1's A
   is at most 5,000.00, `bonus_federal_tax = round(0.15 × B)` and `bonus_provincial_tax = 0`
   (T4127 gives one 15% figure; it is reported as federal).
7. **Not inputs (zero):** F1, F3, F4 (RRSP from the bonus itself), the year-to-date bonus method
   (2), and "If I = 0, use the most recent I" (a bonus paid alone annualizes I = 0; the README
   says to pay a bonus with a regular pay, or accept that). LCF, LCP, K3, Y stay zero as today.
8. **HD is annual** and is subtracted once from A (it is not multiplied by P).

## Compatibility

`Pay` derives neither `Default` nor `#[non_exhaustive]`; callers build it with a struct literal.
Every new field has `#[serde(default)]`, so JSON callers (`payroll-ca-wasm`, `tests/json.rs`,
the npm package) keep working without them. A Rust struct literal must name the new fields:
this plan updates every literal in this repository (`tests/json.rs`, `tests/ontario_case.rs`,
`tests/properties.rs`, `tests/cases.rs`, `tests/t4032.rs`, README). Wenmar pins this
repository by `rev` (`f08bbb9…` today), so it keeps compiling until it moves the rev; Wenmar's
plan 1838 moves the rev and adds the seven fields to its one literal
(`crates/operations/src/payroll/engine.rs`, `compute`). The new `Deductions` fields carry
`#[serde(default)]` too, so a stored `Deductions` JSON still reads.

## Files

- `crates/payroll-ca/src/lib.rs` — `Pay` and `Deductions` fields.
- `crates/payroll-ca/src/calc.rs` — validation, F5A/F5B, Step 1, the bonus steps.
- `crates/payroll-ca/tests/pre_tax_and_bonus.rs` — new.
- `crates/payroll-ca/tests/{json,ontario_case,properties,cases,t4032}.rs` — literals.
- `README.md` — inputs, scope, the JS and Rust examples.

## Task 1: the fields

In `crates/payroll-ca/src/lib.rs`, in `pub struct Pay`, after `additional_tax`:

```rust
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
```

Change the doc of `gross_taxable` to: `/// I: gross taxable remuneration for this pay, without
the bonus (\`bonus\` is B).`

In `pub struct Deductions`, after `employer_ei`:

```rust
    /// The tax on `Pay::bonus` (TB), federal and provincial parts. Already included in
    /// `federal_tax`, `provincial_tax` and `total_tax`; zero without a bonus.
    #[serde(default)]
    pub bonus_federal_tax: Decimal,
    #[serde(default)]
    pub bonus_provincial_tax: Decimal,
```

Add the seven fields with `dec!(0)` (or `Decimal::ZERO` where the file uses it) to every `Pay {`
literal: `tests/json.rs` (`ontario_pay`), `tests/ontario_case.rs` (`ontario_biweekly`),
`tests/properties.rs` (`base`), `tests/cases.rs` (`parse_row`), `tests/t4032.rs` (the
`calculate(&Pay {` call), `tests/edition_124.rs` (`pay_2027`). `cargo build --all-targets` fails until `calc.rs` sets the two new
`Deductions` fields: do Task 2's last step (`bonus_federal_tax: Decimal::ZERO,
bonus_provincial_tax: Decimal::ZERO` in the `Ok(Deductions { … })`) now, then
`cargo test` passes unchanged.

## Task 2: the calculation (`crates/payroll-ca/src/calc.rs`)

### Tests first: `crates/payroll-ca/tests/pre_tax_and_bonus.rs`

The pre-tax figures are worked by hand from the Ontario case of `tests/ontario_case.rs` (same
pay, K1, K2, K4, K1P, K2P; only A changes). The bonus figures are T4127's example.

```rust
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
///   T3 = 0.205 × 58,691.10 − 3,804 − 2,303.28 − 550.57 − 210.14 = 5,163.6855 → 5,163.69
///   federal = 5,163.69 / 26 = 198.603… → 198.60
///   T4 = 0.0915 × 58,691.10 − 2,210 − 655.94 − 198.60 = 2,305.69565 → 2,305.70
///   V1 = 0; V2 = min(600, 450 + 0.25 × 10,691.10) = 600.00; S = 0 (2 × 300 < T4)
///   T2 = 2,905.70; provincial = 2,905.70 / 26 = 111.757… → 111.76
/// CPP and EI do not change (F and U1 lower taxable income only).
#[test]
fn rpp_and_union_dues_lower_annual_taxable_income() {
    let mut p = pay(26, dec!(2400.00), dec!(2400.00));
    p.rpp_rrsp = dec!(100.00);
    p.union_dues = dec!(20.00);
    let d = calculate(&p).unwrap();
    assert_eq!(factor(&d, "A"), dec!(58691.10));
    assert_eq!(factor(&d, "T3"), dec!(5163.69));
    assert_eq!(factor(&d, "T4"), dec!(2305.70));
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
///   T3 = 0.14 × 56,691.10 − 2,303.28 − 550.57 − 210.14 = 4,872.764 → 4,872.76; / 26 → 187.41
///   T4 = 0.0915 × 56,691.10 − 3,064.54 = 2,122.69565 → 2,122.70; T2 = 2,722.70; / 26 → 104.72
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
///   The crate's K2 keeps its terms unrounded: 491.65 and 468.62 (T4127: 491.63, 468.60, after
///   rounding each base-CPP product), so T1 = 4,758.04 and 4,434.50 (T4127: 4,758.06, 4,434.52)
///   TB (federal) = 323.54, as T4127.
/// The regular pay: A = 52 × (1,000 − 9.81) = 51,489.88; K2 = 0.14 × (52 × 55.50 × 0.0495/0.0595)
///   + 0.14 × 52 × 16.30 = 454.80; T3 = 0.14 × 51,489.88 − 2,303.28 − 454.80 − 210.14 = 4,240.36;
///   / 52 = 81.545… → 81.55. Federal tax for the pay = 81.55 + 323.54 = 405.09.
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
    assert_eq!(factor(&d, "K2 with B"), dec!(491.65));
    assert_eq!(factor(&d, "K2 without B"), dec!(468.62));
    assert_eq!(factor(&d, "T1 with B"), dec!(4758.04));
    assert_eq!(factor(&d, "T1 without B"), dec!(4434.50));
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
```

`cargo test --test pre_tax_and_bonus` fails (the inputs are ignored). If a hand figure in a
comment disagrees with the crate after the change, recheck the arithmetic against the quoted
formulas before touching the code; never change a T4127 figure (A, F5A, F5B, TB) to match.

### Validation

In `validate`, add to `amounts`: `("rpp_rrsp", pay.rpp_rrsp)`, `("support", pay.support)`,
`("union_dues", pay.union_dues)`, `("prescribed_zone", pay.prescribed_zone)`,
`("bonus", pay.bonus)`, `("ytd_bonus", pay.ytd_bonus)`,
`("ytd_bonus_cpp_additional", pay.ytd_bonus_cpp_additional)`.

### Factors with a tag

```rust
impl Factors {
    fn put(&mut self, name: &str, value: Decimal) -> Decimal { /* as today */ }

    /// `put` under `name` + `tag` (`""` for the pay, `" with B"` / `" without B"` for TB).
    fn tagged(&mut self, name: &str, tag: &str, value: Decimal) -> Decimal {
        self.put(&format!("{name}{tag}"), value)
    }
}
```

### `RunValues` and `federal_and_provincial`

Replace `RunValues` with the annual K2 and K4 bases, computed by the caller:

```rust
/// Values shared by the federal and provincial steps.
struct RunValues {
    p: Decimal,
    a: Decimal,
    /// The K2 base-CPP amount for the year (before the lowest rate), already capped.
    base_cpp_annual: Decimal,
    /// The K2 EI amount for the year, already capped.
    ei_annual: Decimal,
    /// Annual gross employment income for K4 and K4P (T4127 Step 2, K4 footnote).
    gross_annual: Decimal,
}
```

Change the signature to
`fn federal_and_provincial(rates: &RateSet, pay: &Pay, jur_p: &Jurisdiction, f: &mut Factors,
tag: &str, v: RunValues) -> (Decimal, Decimal)`. Delete its first block (the computation of
`base_cpp_annual`, `ei_annual` and `gross_annual` from `c`, `ei`, `cpp_at_max`, `ei_at_max`) and
destructure the three from `v` instead. Replace every `f.put("X", …)` in it with
`f.tagged("X", tag, …)`. Nothing else in the function changes; remove any local that becomes
unused (`cpp`, `ei_max`), as clippy asks.

Add the K2 bases helper above it (today's rule, with extra non-periodic amounts):

```rust
/// K2's base-CPP and EI amounts for the year: `p × c × (base/total)` plus `extra_cpp ×
/// (base/total)`, and `p × ei` plus `extra_ei`, each capped at the year's maximum; from the pay
/// that reaches a maximum on, the maximum itself (T4127 Chapter 4 note after K2, and PDOC).
#[allow(clippy::too_many_arguments)]
fn k2_bases(
    rates: &RateSet,
    p: Decimal,
    c: Decimal,
    ei: Decimal,
    extra_cpp: Decimal,
    extra_ei: Decimal,
    max_base: Decimal,
    at_max: (bool, bool),
) -> (Decimal, Decimal) {
    let ratio = rates.cpp.base_rate / rates.cpp.total_rate;
    let ei_max = rates.ei.max_employee;
    let base = if at_max.0 {
        max_base
    } else {
        (p * c * ratio + extra_cpp * ratio).min(max_base)
    };
    let ei_annual = if at_max.1 {
        ei_max
    } else {
        (p * ei + extra_ei).min(ei_max)
    };
    (base, ei_annual)
}
```

With `extra_* = 0` this is today's `(p * c * (cpp.base_rate / cpp.total_rate)).min(max_base)`
and `(p * ei).min(ei_max)`.

### `run`

1. Make C and EI functions of the earnings they are on, keeping today's bodies:

```rust
    let cpp_on = |pensionable: Decimal| -> Decimal {
        if pay.cpp_exempt || !in_window {
            return Decimal::ZERO;
        }
        let exemption = truncate_cents(cpp.basic_exemption / p);
        let limit_by_max = max_total - pay.ytd_cpp_base_and_first;
        let limit_by_pay = cpp.total_rate * (pensionable - exemption);
        cents(limit_by_max.min(limit_by_pay).max(Decimal::ZERO))
    };
    let ei_on = |insurable: Decimal| -> Decimal {
        if pay.ei_exempt {
            return Decimal::ZERO;
        }
        let by_max = ei_max - pay.ytd_ei;
        let by_pay = rates.ei.rate * insurable;
        cents(by_max.min(by_pay).max(Decimal::ZERO))
    };
    let c = f.put("C", cpp_on(pay.pensionable));
```

   in place of today's C block and its `f.put("C", c)`, and `let ei = f.put("EI",
   ei_on(pay.insurable));` in place of today's EI block and its `f.put("EI", ei)`. C2 and
   `employer_ei` are unchanged.

2. The bonus parts (decision 2), after EI:

```rust
    // B' : the pensionable part of the bonus (T4127: exclude non-pensionable income from B).
    let b_pens = pay.bonus.min(pay.pensionable);
    let (c_reg, ei_reg) = if pay.bonus > Decimal::ZERO {
        (
            f.put("C without B", cpp_on(pay.pensionable - b_pens)),
            f.put("EI without B", ei_on(pay.insurable - pay.bonus.min(pay.insurable))),
        )
    } else {
        (c, ei)
    };
```

3. F5A and F5B replace today's F5A block:

```rust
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
```

4. Step 1 replaces today's `let a = …`:

```rust
    // Step 1: A = [P × (I − F − F2 − F5A − U1)] − HD − F1 (F1 is not an input).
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
```

5. The regular tax: in the `else` branch, build the values with `k2_bases(rates, p, c_reg,
   ei_reg, Decimal::ZERO, Decimal::ZERO, max_base, at_max)`, `gross_annual: p *
   pay.gross_taxable`, and call `federal_and_provincial(rates, pay, jur_p, &mut f, "", …)`.

6. TB, after the regular tax and before Step 6:

```rust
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
            let b1_ei = rates.ei.rate * pay.ytd_bonus;
            let (base_w, ei_w) = k2_bases(
                rates, p, c_reg, ei_reg, (c - c_reg) + b1_cpp, (ei - ei_reg) + b1_ei,
                max_base, at_max,
            );
            let (base_o, ei_o) =
                k2_bases(rates, p, c_reg, ei_reg, b1_cpp, b1_ei, max_base, at_max);
            let gross = p * pay.gross_taxable;
            let (t1w, t2w) = federal_and_provincial(rates, pay, jur_p, &mut f, " with B",
                RunValues { p, a: a_with, base_cpp_annual: base_w, ei_annual: ei_w,
                    gross_annual: gross + pay.bonus + pay.ytd_bonus });
            let (t1o, t2o) = federal_and_provincial(rates, pay, jur_p, &mut f, " without B",
                RunValues { p, a: a_without, base_cpp_annual: base_o, ei_annual: ei_o,
                    gross_annual: gross + pay.ytd_bonus });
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
```

   (`cargo fmt` lays the calls out.) `federal_and_provincial` records `K2 with B`,
   `T1 with B` and the rest under the tags, which is what the tests read.

7. Step 6 adds TB: `let federal_per_pay = cents(federal_tax / p) + bonus_federal;` and
   `let provincial_per_pay = cents(provincial_tax_t2 / p) + bonus_provincial;`; `total_tax`
   stays their sum plus L. In `Ok(Deductions { … })` set `bonus_federal_tax: bonus_federal,
   bonus_provincial_tax: bonus_provincial`.

8. Update the module's comments that say F, F2, U1, HD, B are not inputs (the F5A comment and
   Step 1's comment).

Run `cargo test --test pre_tax_and_bonus`: 7 passed. Run `cargo test`: every existing test and
`cases/pdoc-123.csv` row still passes (with the new inputs zero, F5A = F5, A is today's A, and
no bonus factor is recorded; the new `F`, `F2`, `U1`, `HD` factors are zero).

## Task 3: JSON, wasm and the README

1. `tests/json.rs`: add to `a_pay_is_snake_case_with_string_decimals_and_codes`:
   `assert_eq!(value["rpp_rrsp"], "0");` and `assert_eq!(value["ytd_bonus_cpp_additional"],
   "0");`. `a_json_pay_calculates_the_same_deductions` already sends a pay without the new
   fields and must still equal `ontario_pay()`: that is the default-field check. Add one
   assertion there: `assert_eq!(out["bonus_federal_tax"], "0");`.
2. `crates/payroll-ca-wasm/src/lib.rs`: in the doc of `calculate`, add `bonus_federal_tax` and
   `bonus_provincial_tax` to the list of result fields. No code change.
3. `README.md`:
   - The opening list: add "the tax on a bonus or other non-periodic payment, by T4127's regular
     bonus calculation" and "RPP/RRSP (F), support (F2), union dues (U1) and the prescribed-zone
     deduction (HD) lowering taxable income".
   - JS example: after `additional_tax`, add the seven fields with comments
     (`rpp_rrsp: "0.00",  // F: RPP/RRSP/PRPP deducted from this pay`, …; `bonus: "0.00", //
     B: non-periodic payment in this pay, taxed by the bonus method; not in gross_taxable,
     included in pensionable and insurable`), and say "Fields after `additional_tax` may be
     left out (zero)". Add `bonus_federal_tax`, `bonus_provincial_tax` to the output field list.
   - Rust usage example: the seven fields with `dec!(0)`.
   - "Scope and limits": replace "the commission and bonus (non-periodic payment) methods are not
     implemented" with "the commission method and the optional year-to-date bonus method are
     not implemented; a bonus is taxed by the regular bonus calculation". Replace the "Inputs not
     modelled" item with: "F1, F3, F4, K3, LCF, LCP and Y are treated as zero. A bonus paid with
     no regular pay annualizes I = 0 (T4127 says to use the most recent I; pass the bonus with a
     regular pay). Claim code E is not represented; pass the claim amounts instead of codes."
   - "Rounding": add "K2's terms are not rounded before they are summed; T4127's bonus example
     rounds them, which moves its T1 by two cents and leaves TB (323.54) the same."
4. Bump `version` to `0.2.0` in `crates/payroll-ca/Cargo.toml` and
   `crates/payroll-ca-wasm/Cargo.toml` (new public fields). Publishing is the maintainers'
   (README "Releasing"); this plan does not publish.

## Verification

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build -p payroll-ca-wasm --target wasm32-unknown-unknown --release
```

Done when: `cargo test --test pre_tax_and_bonus` passes, and `cargo test --workspace` passes
with every existing test and case row unchanged.
