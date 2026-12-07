# payroll-ca

Canadian payroll source deductions, calculated by the formulas in the CRA publication
T4127, *Payroll Deductions Formulas*, **Option 1 (the regular method)**, for pay dates
from 2026-07-01 to 2027-12-31:

| Edition | Pay dates | Notes |
|---|---|---|
| 123rd | 2026-07-01 to 2026-12-31 | July 2026 prorated BC, NL and PE amounts |
| 124th | 2027-01-01 to 2027-12-31 | CPP base rate 4.75% (total 5.75%), EI 1.64%, 2027 indexed amounts |

The pay date selects the edition, so a payroll run dated in 2027 uses the 2027 tables
without any change on the caller's side.

Quebec has its own income tax, held for 2026 only: see [Quebec](#quebec).

The crate is a Rust library. It does no I/O. It computes, for one pay:

- federal income tax and provincial or territorial income tax (every province and
  territory, including Ontario surtax and Health Premium, the Ontario and British Columbia
  tax reductions, and Quebec income tax for 2026), including the tax on a bonus or other
  non-periodic payment (not in Quebec), by T4127's regular bonus calculation;
- employee CPP (base and first additional), CPP2 (second additional) and EI premiums,
  with RPP/RRSP (F), support (F2), union dues (U1) and the prescribed-zone deduction
  (HD) lowering taxable income;
- the employer's matching CPP, CPP2 and 1.4 times the employee EI premium.

Every named T4127 factor used in a calculation is returned, so a result can be explained.

## Quebec

`calculate(&pay)` gives every deduction on a Quebec pay:

- QPP and QPP2 (in `cpp`, `cpp2`, `employer_cpp`, `employer_cpp2`);
- EI at the Quebec rate (`ei`, `employer_ei`);
- QPIP, employee and employer (`qpip`, `employer_qpip`), by Revenu Québec's TP-1015.F-V;
- federal income tax, with the QPP, EI and QPIP credits (K2Q) and the 16.5% abatement;
- Quebec income tax (in `provincial_tax`), by the regular-payment formulas of
  [TP-1015.F-V](https://www.revenuquebec.ca/documents/en/formulaires/tp/TP-1015.F-V%282026-01%29.pdf)
  section 2.1.1. Its factors are returned with a `Q:` prefix (`Q:I`, `Q:H`, `Q:CSA`, `Q:T`,
  `Q:K`, `Q:E`, `Q:Y`, `Q:A`).

**Quebec income tax tables are held for 2026 only** (pay dates 2026-07-01 to 2026-12-31).
Revenu Québec has not published its 2027 guide, so `calculate` of a Quebec pay dated in 2027
is `Error::QuebecTablesUnavailable`. `calculate_federal(&pay)` gives everything except Quebec
income tax for every date the crate covers.

For a Quebec pay, `ytd_cpp_base_and_first` is the QPP contributed earlier this year (DQ),
`ytd_cpp2` the QPP2 (D2Q), and `cpp_exempt` means exempt from QPP. `provincial_claim` is E,
the value of personal tax credits on Form TP-1015.3-V (18,952 is the 2026 basic amount).
`additional_tax` stays the federal one, from the federal TD1.

`support`, `union_dues` and `prescribed_zone` lower federal taxable income only. For Quebec
income tax, put the total of line 19 of Form TP-1015.3-V in `quebec_deductions`.

Five fields are Quebec's own; they may be left out and are ignored elsewhere:

- `ytd_qpip` (A6): employee QPIP premiums earlier this year;
- `ytd_qpip_employer` (A7): employer QPIP premiums earlier this year;
- `qpip_earnings` (S4): earnings eligible for QPIP in this pay, when not `insurable`;
- `quebec_deductions` (J): annual deductions on line 19 of Form TP-1015.3-V;
- `quebec_additional_tax` (L): additional Quebec tax per pay, from TP-1015.3-V or TP-1017-V.

`calculate_federal` also works for every other province and
territory: the same result as `calculate` without the provincial or territorial tax.

## JavaScript / npm

The `payroll-ca-wasm` crate builds the same calculation to WebAssembly for browsers and
Node bundlers. The npm package is `@wenmar/payroll-ca`.

```js
import { calculate, calculate_federal, edition, edition_for } from "@wenmar/payroll-ca";

const deductions = calculate({
  pay_date: "2027-01-15",          // YYYY-MM-DD; selects the edition
  province: "ON",                  // two-letter code; "QC" income tax is 2026 only
  periods_per_year: 26,            // P
  gross_taxable: "2400.00",        // I; decimals are strings
  pensionable: "2400.00",          // PI
  insurable: "2400.00",            // IE
  federal_claim: "16879.00",       // TC from TD1 (or the claim code amount)
  provincial_claim: "13261.00",    // TCP from the provincial TD1
  ytd_cpp_base_and_first: "0.00",  // D: CPP base and first additional earlier this year
  ytd_cpp2: "0.00",                // D2: second additional CPP earlier this year
  ytd_ei: "0.00",                  // D1: EI earlier this year
  ytd_pensionable: "0.00",         // PIYTD: pensionable earnings earlier this year
  cpp_exempt: false,
  ei_exempt: false,
  birth_date: null,                // "YYYY-MM-DD" or null (CPP applies all year)
  additional_tax: "0.00",          // L: additional tax per pay from TD1
  rpp_rrsp: "0.00",                // F: RPP/RRSP/PRPP/RCA deducted from this pay
  support: "0.00",                 // F2: alimony or maintenance (pre-1997 document)
  union_dues: "0.00",              // U1: union dues
  prescribed_zone: "0.00",         // HD: annual prescribed-zone deduction (Form TD1)
  bonus: "0.00",                   // B: non-periodic payment in this pay, taxed by the
                                   //     bonus method; not in gross_taxable, included in
                                   //     pensionable and insurable
  ytd_bonus: "0.00",               // B1: non-periodic payments earlier this year
  ytd_bonus_cpp_additional: "0.00", // F5BYTD: CPP additional deducted from ytd_bonus
  ytd_qpip: "0.00",                // A6: Quebec only, QPIP earlier this year
  ytd_qpip_employer: "0.00",       // A7: Quebec only, employer QPIP earlier this year
  qpip_earnings: null,             // S4: Quebec only; null means insurable
  quebec_deductions: "0.00",       // J: Quebec only, annual TP-1015.3-V line 19
  quebec_additional_tax: "0.00"    // L: Quebec only, additional Quebec tax per pay
});

deductions.federal_tax;   // decimal string
deductions.cpp;           // employee CPP (base and first additional), decimal string
deductions.factors;       // [[name, value], ...]: every named T4127 factor used

edition();                // newest edition held: "124 (2027-01-01 to 2027-12-31)"
edition_for("2026-12-31"); // edition used for that pay date: "123 (2026-07-01 to 2026-12-31)"
```

Fields after `additional_tax` may be left out (zero).

`calculate_federal(pay)` takes the same object (see [Quebec](#quebec)).

Both throw an `Error` whose message says why: an unknown province, invalid input, a
pay date that no edition covers, or (`calculate` only) a Quebec pay dated when the Quebec
tables are not held. Input field names are exactly the snake_case names
above. Output fields are `federal_tax`, `provincial_tax`, `total_tax`, `cpp`, `cpp2`, `ei`,
`employer_cpp`, `employer_cpp2`, `employer_ei`, `bonus_federal_tax`, `bonus_provincial_tax`,
`qpip` and `employer_qpip` (all decimal strings) and `factors`.

The same JSON shape is what the Rust `Pay` and `Deductions` types serialize to.

## Scope and limits

- **Option 1 only.** Option 2 (cumulative averaging) is not implemented, and neither are
  the commission method and the optional year-to-date bonus method; a bonus is taxed by
  the regular bonus calculation.
- **Quebec.** Quebec income tax is 2026 only (see [Quebec](#quebec)). Not modelled:
  employees transferred into or out of Quebec during the year (K2R, K2RQ and the mixes of D
  and DQ), commission formulas, a bonus or other lump sum on a Quebec pay (an error), and
  TP-1015.F-V's J1, K1, Q and Q1 (authorized deductions and credits, and labour-fund shares),
  which are zero. J is used as given: when line 19 changes during the year, annualize it
  yourself ((P × J3) ÷ PR).
- **QPP and age.** `birth_date` applies the CPP age window (the month after 18 through the
  month of 70) to QPP too. Quebec's own age rules are not modelled: for an older Quebec
  employee leave `birth_date` empty, and set `cpp_exempt` if no QPP is due.
- **Rate sets.** The 123rd (2026-07-01 to 2026-12-31) and 124th (2027-01-01 to 2027-12-31)
  editions are built in. A pay date outside them is an error; the crate never falls back to
  older tables. A mid-year 2027 edition, if CRA issues one, needs a crate update.
- **Proposed changes.** CRA publishes some changes "if enacted as proposed". The crate follows
  T4127 as published; if legislation differs, CRA issues a new edition and the crate follows it.
- **Inputs not modelled.** F1, F3, F4, K3, LCF, LCP and Y are treated as zero. A bonus paid
  with no regular pay annualizes I = 0 (T4127 says to use the most recent I; pass the bonus
  with a regular pay). Claim code E is not represented; pass the claim amounts instead of
  codes.
- **Indexing claims at the new year.** A TD1 claim from an earlier year is the caller's to
  index (T4127 Chapter 2, Option 1 indexing) or to replace with a new TD1; the crate uses the
  claim amounts it is given.
- **Results are not guaranteed.** The formulas are approved by CRA, but the calculation is
  this crate's implementation of them. The employer remains liable to CRA for the amounts it
  deducts and remits. Check results against CRA's Payroll Deductions Online Calculator
  before relying on them (see [Check a result yourself](#check-a-result-yourself)).

## Check a result yourself

CRA's own [Payroll Deductions Online Calculator (PDOC)](https://www.canada.ca/en/revenue-agency/services/e-services/digital-services-businesses/payroll-deductions-online-calculator.html)
gives the same figures for the same pay. To compare one result:

1. Open PDOC, accept the terms and choose **Salary**.
2. Enter the province, the pay period frequency, the date paid and the gross salary for the
   period, with nothing else in the income fields.
3. Enter the claim amounts you passed as `federal_claim` and `provincial_claim` (claim code 1 is
   the basic personal amount), and any year-to-date CPP, CPP2, EI and pensionable earnings.
   Leave a zero year-to-date field blank: PDOC refuses 0.
4. Compare PDOC's federal tax, provincial tax, CPP, CPP2 and EI with `Deductions`. They agree to
   the cent.

The cases already compared are in `cases/pdoc-<edition>.csv` ([`cases/pdoc-123.csv`](cases/pdoc-123.csv)
for 2026; the 2027 file is written as captures are made): each row is the inputs typed into
PDOC and the deductions it returned, with the date captured. The crate's tests
check every row (`cargo test --test cases`). How they were captured: [`cases/README.md`](cases/README.md).
CRA's formulas themselves are the T4127 publication,
[Payroll Deductions Formulas](https://www.canada.ca/en/revenue-agency/services/forms-publications/payroll/t4127-payroll-deductions-formulas.html).

## Usage

```rust
use chrono::NaiveDate;
use payroll_ca::{Pay, Province, calculate};
use rust_decimal::dec;

let pay = Pay {
    pay_date: NaiveDate::from_ymd_opt(2027, 1, 15).unwrap(),
    province: Province::parse("ON")?,
    periods_per_year: 26,
    gross_taxable: dec!(2400.00),
    pensionable: dec!(2400.00),
    insurable: dec!(2400.00),
    federal_claim: dec!(16879.00),   // TC from TD1, or the claim code amount
    provincial_claim: dec!(13261.00), // TCP from the provincial TD1
    ytd_cpp_base_and_first: dec!(0),
    ytd_cpp2: dec!(0),
    ytd_ei: dec!(0),
    ytd_pensionable: dec!(0),
    cpp_exempt: false,
    ei_exempt: false,
    birth_date: None,
    additional_tax: dec!(0),
    rpp_rrsp: dec!(0),             // F: RPP/RRSP/PRPP/RCA deducted from this pay
    support: dec!(0),              // F2: alimony or maintenance (pre-1997 document)
    union_dues: dec!(0),           // U1: union dues
    prescribed_zone: dec!(0),      // HD: annual prescribed-zone deduction (Form TD1)
    bonus: dec!(0),                // B: non-periodic payment in this pay, taxed by the
                                   // bonus method; not in gross_taxable, included in
                                   // pensionable and insurable
    ytd_bonus: dec!(0),            // B1: non-periodic payments earlier this year
    ytd_bonus_cpp_additional: dec!(0), // F5BYTD: CPP additional deducted from ytd_bonus
    ytd_qpip: dec!(0),             // A6: Quebec only, QPIP earlier this year
    ytd_qpip_employer: dec!(0),    // A7: Quebec only, employer QPIP earlier this year
    qpip_earnings: None,           // S4: Quebec only; None means insurable
    quebec_deductions: dec!(0),    // J: Quebec only, annual TP-1015.3-V line 19
    quebec_additional_tax: dec!(0), // L: Quebec only, additional Quebec tax per pay
};
let deductions = calculate(&pay)?;
// federal_tax 217.49, provincial_tax 120.66, cpp 130.26, cpp2 0.00, ei 39.36
// (worked by hand in tests/edition_124.rs)
```

`federal_tax`, `provincial_tax` and `total_tax` are per pay. `total_tax` is `federal_tax`
plus `provincial_tax` plus `additional_tax`.

## Rounding

Money is `rust_decimal::Decimal`; the crate never uses floating point. Each named factor
(C, C2, F5, A, the K's, T3, T4, V1, V2, S, T2, and Quebec's H, I, Y and A) is rounded to cents, half up, at the point the
text and its worked examples round it. Rate ratios and products inside a formula are not
rounded. The CPP basic exemption per pay is truncated to cents (T4127 Chapter 1). K2's terms
are not rounded before they are summed; T4127's bonus example rounds them, which moves its
T1 by two cents and leaves TB (323.54) the same.

## Tests

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --all --check
```

- `tests/ontario_case.rs` (2026) and `tests/edition_124.rs` (2027) each check one Ontario
  case worked by hand; the arithmetic is in their comments. `edition_124.rs` also runs a full
  2027 year in every province to the exact CPP, CPP2 and EI maximums, checks the 2027 BPAF
  and BPAMB formulas and each claim code 1 credit against CRA's claim-code tables, and checks
  that the edition changes on January 1.
- `tests/properties.rs` holds deterministic sweeps: CPP, CPP2 and EI stop at their maxima,
  tax is never negative, `calculate` of a 2027 Quebec pay and unknown provinces are errors, dates
  outside the edition are errors, and the age window for CPP is applied.
- `tests/quebec_federal.rs` checks a Quebec case worked by hand (and captured in PDOC), the
  QPP, EI and QPIP maximums, and a full 2027 year.
- `tests/quebec_income_tax.rs` checks Quebec income tax against Revenu Québec's worked
  example (TP-1015.F-V Appendix 1), its brackets and its inputs.
- `tests/json.rs` checks that `Pay` round-trips through JSON, with snake_case fields,
  decimal strings and two-letter province codes.
- `tests/cases.rs` loads every `cases/*.csv` file and checks each row. The format is in
  `cases/README.md`. A row's edition must be the edition of its pay date.

## Releasing (maintainers)

A release is a version tag. `.github/workflows/release.yml` runs on a pushed `v*` tag, and
only then: it checks that the tag matches the `version` of both crates, runs fmt, clippy and
every test (which includes every PDOC case in `cases/`), fails if `cargo xtask pdoc-due
--check` reports a capture still due for the newest edition, and then publishes `payroll-ca`
to crates.io and `@wenmar/payroll-ca` to npm. No registry token is stored: both registries
use trusted publishing, so each publish job gets a short-lived token from GitHub.

For a new T4127 edition (January and July):

1. Add the edition's tables (`rates/edNNN.rs`) and its tests; capture the PDOC cases until
   `bin/pdoc-due` reports nothing to capture.
2. `bin/release minor` (a new edition is a minor version while the crate is 0.x; `patch` for
   a fix). It bumps both crates, runs every check the release workflow runs, commits
   "Release vX.Y.Z", tags it, and asks before pushing main and the tag. `--dry-run` runs the
   checks and changes nothing; `--yes` pushes without asking.

### First release, and setting up trusted publishing

Trusted publishing can only be set up on a package that exists, so the first version of each
is published by hand:

```sh
# crates.io (payroll-ca only; payroll-ca-wasm is publish = false)
cargo publish -p payroll-ca

# npm: build the package, set its name, then publish it
wasm-pack build crates/payroll-ca-wasm --target bundler --scope wenmar --release
#   wasm-pack names the package @wenmar/payroll-ca-wasm (from the crate name). Rename it
#   to the published name before publishing:
node -e 'const f="crates/payroll-ca-wasm/pkg/package.json";const p=require("./"+f);p.name="@wenmar/payroll-ca";require("fs").writeFileSync(f,JSON.stringify(p,null,2)+"\n")'
(cd crates/payroll-ca-wasm/pkg && npm publish --access public)
```

Then, once:

- crates.io: crate `payroll-ca` > Settings > Trusted Publishing: repository
  `wenmar-pro/payroll-ca`, workflow `release.yml`, environment `release`;
- npm: package `@wenmar/payroll-ca` > Settings > Trusted publisher: GitHub Actions, the same
  repository, workflow and environment;
- GitHub: Settings > Environments > New environment `release`; add yourself as a required
  reviewer if each release should wait for your approval.

## Maintenance

Each new T4127 edition (January and July) gets PDOC reference captures, taken by hand in
CRA's calculator (it refuses scripted requests). `bin/pdoc-due` lists the captures the
newest edition still needs and the inputs to type for each: a case whose rate tables did not
change since its last capture is not captured again. It compares rate tables only; an edition
that changes a formula in the T4127 text needs every case captured again.

    bin/pdoc-due [PROVINCE...]   # what to capture, e.g. bin/pdoc-due ON
    bin/pdoc-import              # PDFs -> cases/pdoc-<edition>.csv, then the case test

PDFs go in `reference/pdoc/<edition>/<province>-<case>.pdf` (not committed). `pdoc-import`
needs `pdftotext` (poppler) and refuses a PDF whose inputs are not the case its name says.

Maintained by Wenmar, <https://wenmarpro.com>. Licensed under the Apache License 2.0
(see `LICENSE`).
