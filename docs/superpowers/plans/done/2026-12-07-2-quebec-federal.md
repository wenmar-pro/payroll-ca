# Quebec: QPP, QPP2, EI at the Quebec rate, QPIP and federal tax (T4127)

**Goal:** a pay in Quebec gets every deduction that CRA's T4127 and Revenu Québec's QPIP
formula define, except Quebec provincial income tax (Plan 3). `Province::parse("QC")`
returns `Province::QC`. A new `calculate_federal(&Pay)` works for every province and
territory and for Quebec: it returns `Deductions` with `provincial_tax = 0` and
`total_tax = federal_tax + L`. `calculate(&Pay)` keeps returning
`Err(Error::QuebecNotSupported)` for Quebec until Plan 3. Every pay outside Quebec
calculates exactly as today: every existing test and `cases/*.csv` row passes unchanged.

**Why:** Wenmar needs Quebec employees. CRA covers the federal side and QPP, EI and QPIP
credits (T4127); Revenu Québec covers Quebec tax (Plan 3).

**Sources** (`reference/` is gitignored; in a worktree it is a link to the main checkout's):
- `reference/t4127-124/t4127-124.txt`: the 2027 T4127 text. Line numbers below are its lines.
- `reference/t4127-123/t4127-jan-123.txt`: the 2026 text (same formulas, 2026 values).
- `reference/tp1015-2026/tp1015-2026.txt`: Revenu Québec TP-1015.F-V (2026-01), section 4.1
  (QPIP), lines 1659 to 1700.

## The formulas (quoted, 2027 values)

QPP, Chapter 6 (lines 1265 to 1279): C is computed as for CPP, but "For employees employed in
Quebec use the QPP max contribution amount of $4,611.60 instead of $4,209.00; use DQ instead
of D; use the QPP contribution rate of 0.0630 instead of 0.0575." C2 (QPP2), lines 1324 to
1330: as for CPP2, "For employees employed in Quebec, use D2Q instead of D2."

EI, Chapter 7 (lines 1463 to 1468):
> Only for employees in Quebec: EI = the lesser of (i) $913.32 – D1; (ii) 0.0129 × IE

F5Q, Chapter 4 (lines 569 to 571), and F5A (line 590): `F5Q = C × (0.0100/0.0630) + C2`;
"When in the province of Quebec, replace F5 with F5Q."

K2Q, Chapter 4 (lines 615 to 619):
> K2Q = [(0.14 × (P × C × (0.0530/0.0630), maximum $3,879.60 × (PM/12))) + (0.14 × (P × EI,
> maximum $913.32)) + (0.14 × (P × IE × 0.0043, maximum $455.80))]

The note at lines 624 to 628 applies to K2Q as to K2: from the pay that reaches the QPP, EI or
QPIP maximum, the term is the maximum itself (as `k2_bases` already does for CPP and EI).

T3 for Quebec (line 603): `(R × A) – K – K1 – K2Q – K3 – K4`.
T1 for Quebec, Step 3 (lines 690 to 692):
> Only for employees in Quebec: T1 = [(T3 – (P × LCF))* – (0.165 × T3)]* (negative → 0)

QPIP employee premium, TP-1015.F-V section 4.1 (2026 values; 2027 from T4127 Table 8.8):
> Ap = the lesser of: $442.90 – A6; 0.00430 × S4 (S4 = eligible salary or wages for the pay)

QPIP employer premium, section 4.2: `Ap1 = the lesser of: $620.06 – A7; 0.00602 × S4`. Round
each to the cent, half up. (RQ also says a premium greater than 0 but under $0.01 is $0.01;
apply that to QPP, QPP2 and QPIP employee amounts for Quebec only.)

## Values (from the CSVs in `reference/t4127-123/` and `reference/t4127-124/`)

| | 2026 (ed123) | 2027 (ed124) |
|---|---|---|
| QPP YMPE / YAMPE | 74,600 / 85,000 | 76,700 / 87,400 |
| QPP base rate / total rate | 0.053 / 0.063 | 0.053 / 0.063 |
| QPP max base / max total | 3,768.30 / 4,479.30 | 3,879.60 / 4,611.60 |
| QPP2 rate / max | 0.04 / 416.00 | 0.04 / 428.00 |
| EI Quebec max insurable / rate / max | 68,900 / 0.013 / 895.70 | 70,800 / 0.0129 / 913.32 |
| QPIP max insurable / employee rate / employer rate | 103,000 / 0.0043 / 0.00602 | 106,000 / 0.0043 / 0.00602 |
| QPIP max employee / max employer | 442.90 / 620.06 | 455.80 / 638.12 |
| Federal abatement (Table 8.2) | 0.165 | 0.165 |

## Decisions

- `Province` gains `QC` (serialized `"QC"`). `Province::parse("QC")` → `Ok(Province::QC)`.
  `Error::QuebecNotSupported` stays; `calculate` returns it for `QC` (message: "Quebec income tax
  is not calculated yet; calculate_federal gives the federal tax, QPP, EI and QPIP").
- For a Quebec pay the existing fields mean the Quebec items: `ytd_cpp_base_and_first` is DQ,
  `ytd_cpp2` is D2Q, `cpp`/`cpp2`/`employer_cpp`/`employer_cpp2` are QPP and QPP2, `ei` and
  `employer_ei` use the Quebec EI rate (employer 1.4 ×). Say so in the field docs.
- New `Pay` fields, all `#[serde(default)]`: `ytd_qpip: Decimal` (A6), `ytd_qpip_employer:
  Decimal` (A7), `qpip_earnings: Option<Decimal>` (S4; `None` means `insurable`). Ignored outside
  Quebec. Negative values are `InvalidPay` like the others.
- New `Deductions` fields, `#[serde(default)]`: `qpip`, `employer_qpip` (zero outside Quebec).
- Not modelled (document in the README limits): employees transferred into or out of Quebec
  during the year (K2R, K2RQ, the DQ/D mixes of Chapter 6); commission formulas. A Quebec pay
  with `bonus > 0` is `Err(Error::InvalidPay("a bonus in Quebec is not supported yet"))`.
- `rates.province(QC)` must never be called: the `RateSet.provinces` list has no Quebec entry.
  In `calc::run`, branch on `pay.province == Province::QC` before looking up `jur_p`, and skip
  the provincial steps (T2 = 0).

## Files

- `crates/payroll-ca/src/lib.rs`: `Province::QC`, `parse`, new `Pay`/`Deductions` fields,
  `calculate_federal`, `calculate` returning `QuebecNotSupported` for QC, crate docs.
- `crates/payroll-ca/src/rates.rs`: `QpipRates { max_insurable, rate, employer_rate,
  max_employee, max_employer }`; `RateSet` gains `qpp: CppRates`, `ei_quebec: EiRates`,
  `qpip: QpipRates`, `quebec_abatement: Decimal`.
- `crates/payroll-ca/src/rates/ed123.rs`, `ed124.rs`: the values above, each cited to its table.
- `crates/payroll-ca/src/calc.rs`: choose `cpp`/`ei` rates by province; QPIP; F5Q; K2Q (a third
  term in `k2_bases`' caller for Quebec, with its own at-maximum flag); T1 abatement; skip
  provincial for QC.
- `crates/payroll-ca/tests/quebec_federal.rs` (new), `tests/properties.rs` (`quebec_is_an_error`
  becomes: `parse("QC")` is `Ok`, `calculate` of a QC pay is `Err(QuebecNotSupported)`),
  `tests/cases.rs` (QC rows are checked with `calculate_federal`; `provincial` must be 0.00).
- `crates/payroll-ca-wasm/src/lib.rs`: `calculate_federal` binding.
- `xtask/src/pdoc.rs`, `xtask/src/main.rs`: import Quebec captures (below).
- `README.md`: Quebec section; limits.

## Tests first: `crates/payroll-ca/tests/quebec_federal.rs`

Write these, see them fail, then implement. Base pay: `Province::QC`, pay date 2027-01-15,
weekly (P = 52), gross = pensionable = insurable = 800.00, federal claim 16,879.00, provincial
claim 0, every other field zero or `None`.

1. **PDOC capture (reference/pdoc/124/QC-c1.pdf, 2026-12-07):** `calculate_federal` gives
   federal 45.11, provincial 0.00, QPP (`cpp`) 46.16, QPP2 0.00, EI 10.32. Hand check:
   - C = 0.063 × (800.00 − 67.30) = 46.161 → 46.16; F5Q = 46.16 × (0.01/0.063) = 7.327 → 7.33
   - EI = 0.0129 × 800.00 = 10.32; QPIP = 0.0043 × 800.00 = 3.44; employer QPIP 0.00602 ×
     800.00 = 4.816 → 4.82
   - A = 52 × (800.00 − 7.33) = 41,218.84 (R = 0.14, K = 0)
   - K1 = 0.14 × 16,879 = 2,363.06
   - K2Q = 0.14 × (52 × 46.16 × 0.053/0.063 = 2,019.31…) + 0.14 × (52 × 10.32 = 536.64)
     + 0.14 × (52 × 800.00 × 0.0043 = 178.88) = 282.70… + 75.13 + 25.04… = 382.88
   - K4 = min(0.14 × 41,600, 0.14 × 1,540) = 215.60
   - T3 = 0.14 × 41,218.84 − 2,363.06 − 382.88 − 215.60 = 2,809.0976 → 2,809.10
   - T1 = 2,809.10 − 0.165 × 2,809.10 = 2,345.5985 → 2,345.60; per pay 45.1077 → 45.11
   Assert factors `F5Q` 7.33, `A` 41218.84, `K2Q` 382.88, `T3` 2809.10, `T1` 2345.60, and
   `qpip` 3.44, `employer_qpip` 4.82, `employer_cpp` 46.16, `employer_ei` 14.45 (1.4 × 10.32 =
   14.448).
2. **Caps:** with `ytd_qpip = 454.00` the QPIP is 1.80 (455.80 − 454.00); with
   `ytd_qpip = 455.80` it is 0.00. With `ytd_cpp_base_and_first = 4611.60` QPP is 0.00. With
   `ytd_ei = 913.32` EI is 0.00.
3. **A full 2027 year**, biweekly 4,000.00 carried forward as in
   `tests/edition_124.rs::a_full_2027_year_reaches_exactly_the_2027_maximums_in_every_province`
   (also carry `ytd_qpip` and `ytd_qpip_employer`): totals QPP 4,611.60, QPP2 428.00,
   EI 913.32, QPIP 447.20 (0.0043 × 104,000; under the 455.80 maximum), employer QPIP 626.08.
4. **2026:** the same pay as test 1 dated 2026-12-11, federal claim 16,452.00: QPP 46.16, EI
   10.40 (0.013 × 800), QPIP 3.44.
5. **Not Quebec:** `calculate_federal` of an Ontario pay equals `calculate` of it, except
   `provincial_tax = 0` and `total_tax = federal_tax + additional_tax`.
6. **Errors:** `calculate` of a QC pay is `Err(Error::QuebecNotSupported)`; a QC pay with
   `bonus = 100` is `Err(InvalidPay(_))` from `calculate_federal`.

## PDOC import for Quebec (`xtask`)

A Quebec PDOC result (see `QC-c1.pdf`) differs from a province's:
`Provincial amount from TD1: N/A` (→ provincial claim 0.00), `Provincial tax deduction 0.00`,
`QPP deductions (1)`, `QPP2 deductions (1)`, year-to-date `QPP contributions` and
`QPP2 contributions`. PDOC shows no QPIP.

- `xtask/src/pdoc.rs`: `province_named` accepts `"Quebec"`; `claim` returns 0.00 for `N/A`; for
  Quebec read `QPP deductions`, `QPP2 deductions`, `QPP contributions`, `QPP2 contributions`
  (the "(1)" after the label is not an amount: `amount()` skips tokens that do not start with a
  digit, so `"(1)"` is skipped already; check it). Remove the "Kept, not imported" skip for
  `QC-` files. Add a parse test with a Quebec page in the style of the `C6` sample.
- `xtask/src/main.rs`: append `Province::QC` to `PROVINCES`. In `pdoc_due`, for QC print
  `Provincial amount from TD1  N/A (PDOC does not calculate Quebec tax)`; the year-to-date
  labels for QC are `QPP contributions` / `QPP2 contributions`, and the "Maximums" case uses
  `rates.qpp` and `rates.ei_quebec`. (Extend `same_tables` so a QC case also compares `qpp`,
  `ei_quebec` and `quebec_abatement`.)
- Then run `bin/pdoc-import`: `QC-c1.pdf` becomes a row in `cases/pdoc-124.csv` and the case
  test passes. If `reference/pdoc/124/QC-c1.pdf` is missing, add the row by hand instead:
  `124,QC,2027-01-15,52,800.00,800.00,800.00,16879.00,0.00,0.00,0.00,0.00,0.00,false,false,,0.00,45.11,0.00,46.16,0.00,10.32,PDOC 2026-12-07,2026-12-07`

## Verification

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build -p payroll-ca-wasm --target wasm32-unknown-unknown --release
```

Never change an existing test's expected value, a `cases/*.csv` row, or a T4127 figure to make a
test pass: if a hand value above disagrees with the code, recheck the quoted formula.

Done when: `cargo test --workspace`
