# Quebec income tax (Revenu Québec TP-1015.F-V), 2026 values

<!-- dangle: depends=2 -->

**Goal:** `calculate(&Pay)` for `Province::QC` returns the full deductions: the federal side from
Plan 2 plus Quebec income tax in `provincial_tax`, by Revenu Québec's regular-payment formulas
(TP-1015.F-V section 2.1.1). Quebec tables are held per CRA edition as
`RateSet.quebec: Option<QuebecRates>`: the 123rd edition (2026-07-01 to 2026-12-31) gets the
2026 values; the 124th (2027) gets `None` until Revenu Québec publishes its 2027 guide (Plan 4).
A Quebec pay dated when `quebec` is `None` is `Err(Error::QuebecTablesUnavailable { date })`.
Nothing outside Quebec changes: every existing test and `cases/*.csv` row passes unchanged.

**Source:** `reference/tp1015-2026/tp1015-2026.txt` (`pdftotext -layout` of
`TP-1015.F-V(2026-01).pdf`, sha256
bb013c8d2c4f3f27d5e2f031699e835ad7819bcea65365ebda19f406f4442853, from
https://www.revenuquebec.ca/documents/en/formulaires/tp/TP-1015.F-V%282026-01%29.pdf). Line
numbers below are its lines. Revenu Québec published no mid-2026 version, so these values hold
for all of 2026. `reference/` is gitignored; in a worktree it is a link to the main checkout's.

## The formulas (quoted, section 2.1.1, lines 390 to 575)

Step 1 (line 393):
> I = Annual taxable income = P × (G – F – H – CSA) – J – J1 › If the result is negative, enter 0.

- G: gross remuneration subject to income tax for the pay (no lump sums) → `gross_taxable`.
- F: RPP, RRSP, VRSP/PRPP, FHSA contributions and the other listed deductions for the pay →
  `rpp_rrsp`.
- H (line 428): "Deduction for workers for the pay period = (0.06 × D), up to a maximum of
  $1,450 ÷ P", D = gross salary or wages for the pay (no lump sums) → `gross_taxable`.
- CSA (line 436): `CS × [(S3 – B2) ÷ S3]`, `CS = C × (0.01 ÷ 0.0630) + C2`, C and C2 the QPP and
  QPP2 for the pay, S3 the pensionable salary for the pay, B2 the lump sums in it. With no lump
  sum (B2 = 0) CSA = CS: it is Plan 2's F5Q.
- J (line 449): deductions on line 19 of form TP-1015.3-V, annual → new `quebec_deductions`.
- J1: deductions authorized by Revenu Québec (TP-1016-V) → not an input, zero.

Step 2 (line 475):
> Y = (T × I) – K – K1 – (0.14 × E) – (0.15 × P × Q) – (0.15 × P × Q1) › negative → 0

2026 table (lines 480 to 486):

| I | T | K |
|---|---|---|
| not more than 54,345 | 0.14 | 0 |
| 54,345 to 108,680 | 0.19 | 2,717 |
| 108,680 to 132,245 | 0.24 | 8,151 |
| more than 132,245 | 0.2575 | 10,465 |

- E (line 499): value of personal tax credits on form TP-1015.3-V → `provincial_claim`,
  "rounded to the nearest multiple of 1; halfway rounds up". The 2026 basic personal amount is
  18,952 (`basic_amount` of the Quebec rates, informational like the other provinces').
- K1 (authorized credits), Q and Q1 (labour-fund shares): not inputs, zero.

Step 3 (line 559):
> A = (Y ÷ P) + L › negative → 0; L = additional Quebec tax requested on TP-1015.3-V or TP-1017-V

→ new `quebec_additional_tax` (per pay). Round Y and A to the cent, half up, as Appendix 1 does.

Note (line 580): "If the total of the annual salary or wages and the lump-sum payment is not more
than $18,952 for the year, simply withhold 7%". Lump sums in Quebec stay unsupported (Plan 2 makes
a Quebec `bonus` an error); keep that.

## Decisions

- `rates.rs`: `QuebecRates { brackets: Vec<Bracket>, basic_amount: Decimal,
  worker_deduction_rate: Decimal, worker_deduction_max: Decimal, credit_rate: Decimal }`
  (2026: the table above, 18,952, 0.06, 1,450, 0.14). `RateSet.quebec: Option<QuebecRates>`:
  `Some` in `ed123.rs` (cite the source and lines), `None` in `ed124.rs` with a comment
  "Revenu Québec's 2027 TP-1015.F-V is not published yet (2026-12-07); see plan 4".
- `Error::QuebecTablesUnavailable { date: NaiveDate }`, Display: "Quebec income tax tables for
  {date} are not in this crate yet (Revenu Québec has not published them)". `calculate` for QC
  no longer returns `QuebecNotSupported`; keep the variant (unused) and say so in its doc.
  `calculate_federal` (Plan 2) is unchanged and still works in 2027.
- New `Pay` fields, `#[serde(default)]`: `quebec_deductions: Decimal` (J, annual),
  `quebec_additional_tax: Decimal` (L for Quebec, per pay). Negative is `InvalidPay`.
  `additional_tax` stays the federal L (federal TD1) in Quebec.
- In Quebec, `support`, `union_dues` and `prescribed_zone` do not enter Quebec's Step 1 (they are
  federal F2, U1 and HD); callers put the TP-1015.3-V line 19 total in `quebec_deductions`.
  Document this in the field docs and the README.
- Factors are recorded with a `Q:` prefix so they never clash with T4127 names: `Q:I`, `Q:H`,
  `Q:CSA`, `Q:T`, `Q:K`, `Q:E`, `Q:Y`, `Q:A`.
- `provincial_tax` = A (Quebec tax per pay, including `quebec_additional_tax`); `total_tax` =
  `federal_tax + additional_tax + provincial_tax`, so federal + provincial still add up to total
  as the `Deductions` doc promises (check how `total_tax` is built in `calc::run` and keep the
  invariant `federal_tax + provincial_tax == total_tax`).
- `tests/cases.rs`: QC rows from PDOC keep being checked with `calculate_federal` (PDOC does not
  calculate Quebec tax).

## Files

- `crates/payroll-ca/src/rates.rs`, `rates/ed123.rs`, `rates/ed124.rs`: `QuebecRates`, values.
- `crates/payroll-ca/src/lib.rs`: fields, error, `calculate` for QC, docs.
- `crates/payroll-ca/src/calc.rs`: `fn quebec_tax(q: &QuebecRates, pay: &Pay, p, csa, f) ->
  Decimal` called from `run` for QC.
- `crates/payroll-ca/tests/quebec_income_tax.rs` (new), `tests/properties.rs`
  (QC in 2027 → `QuebecTablesUnavailable`), wasm docs, `README.md`.

## Tests first: `crates/payroll-ca/tests/quebec_income_tax.rs`

Revenu Québec's Appendix 1 (lines 1805 to 2005): gross 4,000.00 every two weeks (P = 26), RPP
200.00 per pay, E = 21,830. Use pay date 2026-12-11 (123rd edition), `Province::QC`,
`gross_taxable = pensionable = insurable = 4000.00`, `rpp_rrsp = 200.00`,
`provincial_claim = 21830.00`, `federal_claim = 16452.00`.

1. **"For the last 4 pay periods" (QPP already at its maximum, Q = Q1 = 0):** with
   `ytd_cpp_base_and_first = 4479.30`, `ytd_cpp2 = 416.00`, `ytd_pensionable = 88000.00`, QPP and
   QPP2 are 0, so CSA = 0.
   - H = min(0.06 × 4,000, 1,450 ÷ 26 = 55.769…) = 55.77
   - I = 26 × (4,000 − 200 − 55.77 − 0) = 97,349.98 → assert `Q:I`
   - Y = 0.19 × 97,349.98 − 2,717 − 0.14 × 21,830 = 18,496.50 − 2,717 − 3,056.20 = 12,723.30
   - A = 12,723.30 ÷ 26 = 489.357… → 489.36 = `provincial_tax` (RQ's own result)
2. **The first pay periods, without the labour-fund shares** (the appendix's Q and Q1 are not
   inputs, so the expected value is the appendix's Step 2 without its two Q terms):
   `ytd_*` zero. C = 0.063 × (4,000 − 134.61) = 243.5196 → 243.52; CSA = 243.52 × (0.01 ÷ 0.063)
   = 38.654 → 38.65 (the appendix's 38.65); I = 26 × (4,000 − 200 − 55.77 − 38.65) = 96,345.08
   (the appendix's); Y = 0.19 × 96,345.08 − 2,717 − 3,056.20 = 18,305.57 − 5,773.20 = 12,532.37;
   A = 12,532.37 ÷ 26 = 482.014… → 482.01.
3. **E rounds to the dollar:** `provincial_claim = 21830.49` gives the same result as test 1;
   `21830.50` uses E = 21,831 (Y lower by 0.14).
4. **Brackets:** an annual I just above 132,245 uses T = 0.2575, K = 10,465; I ≤ 54,345 uses 0.14,
   K = 0 (pick gross amounts that land there and assert `Q:T`, `Q:K`).
5. **J and L:** `quebec_deductions = 2600.00` lowers I by 2,600.00 (test 1: I = 94,749.98);
   `quebec_additional_tax = 25.00` adds 25.00 to `provincial_tax`.
6. **Totals:** for tests 1 and 2, `federal_tax + provincial_tax == total_tax`, and `federal_tax`
   equals `calculate_federal(&pay).federal_tax`.
7. **2027:** the test-1 pay dated 2027-01-15 is `Err(QuebecTablesUnavailable { .. })` from
   `calculate`, and `Ok` from `calculate_federal`.

## Verification

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build -p payroll-ca-wasm --target wasm32-unknown-unknown --release
```

Never change an existing expected value or case row to make a test pass. If a hand value above
disagrees with the code, reread the quoted lines of the source.

Done when: `cargo test --workspace`
