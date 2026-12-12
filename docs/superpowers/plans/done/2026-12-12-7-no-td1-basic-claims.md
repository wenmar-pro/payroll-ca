# No TD1 on file: the basic personal amount as the claim

**Goal:** `Pay` gains two flags, `federal_claim_basic` and `provincial_claim_basic`. With
`federal_claim_basic`, TC is the federal basic personal amount BPAF at the pay's net income NI,
whatever `federal_claim` says. With `provincial_claim_basic`, TCP is the province's basic
amount: Table 8.2's basic amount, Manitoba's BPAMB at NI, Yukon's BPAYT at NI, and in Quebec
Revenu Québec's basic personal amount for E. Both `false` (the default, and in `Pay::new`)
calculates exactly as today: every existing test and `cases/*.csv` row passes unchanged.

**Why:** Wenmar (the only user of this crate) has employees with no TD1 on file. T4127 says
what to use then, and for a high income BPAF and BPAMB phase down, so a flat claim of the
maximum under-withholds. Wenmar's plan 4458 sets these two fields: keep the names.

Do not bump the version, tag or release: the owner releases with `bin/release`.

**Sources** (`reference/` is gitignored; in a worktree it is a link to the main checkout's):
`reference/t4127-124/t4127-124.txt`, lines below.

## The rules (quoted)

Chapter 2, lines 323 to 325:
> If federal Form TD1 is not submitted by the employer or pensioner, TC is calculated using the
> BPAF formula. If the appropriate provincial or territorial Form TD1 is not submitted by the
> employee or pensioner, TCP is the province or territory's Basic Personal Amount. For Manitoba
> and Yukon, use BPAMB and BPAYT formulas respectively.

BPAF, lines 327 to 335 (2027 values; 2026: 16,452 to 14,829 between 181,440 and 258,482):
> Where NI* ≤ $186,157, BPAF = $16,879
> Where $186,157 < NI* < $265,203, BPAF** = $16,879 - (NI* - $186,157) × ($1,665 / $79,046)***
> Where NI* ≥ $265,203, BPAF = $15,214
> \* NI = A + HD. ** rounded to the cent, half up. *** no rounding on this division.

BPAMB, lines 337 to 345: 15,780 to 0 between NI 200,000 and 400,000 (same notes).
BPAYT, lines 347 to 349: "The Yukon Basic Personal Amount (BPAYT) formula mirrors the federal
Basic Personal Amount (BPAF) formula. BPAYT = BPAF".

All three are already in the crate: `RateSet::federal_basic_personal_amount(ni)` (BPAF, also
BPAYT) and `RateSet::manitoba_basic_personal_amount(ni)` (BPAMB), built on `PhaseOut::at`,
which rounds to cents. The other provinces' basic amounts are `rates.province(p).basic_amount`.
Quebec's is `QuebecRates.basic_amount` (18,952 for 2026; `rates.quebec` is `None` for 2027, and a
2027 Quebec `calculate` is already `Error::QuebecTablesUnavailable`).

**NI.** A is computed in `calc::run` as `P × (I − F − F2 − F5A − U1) − HD`, so NI = A + HD
(`a + pay.prescribed_zone`). With a bonus, T4127 computes the tax on "A with B" and "A without B":
each of those runs uses its own A for NI. Compute the claims inside `federal_and_provincial` from
`v.a`, so every run gets its own.

## Files

- `crates/payroll-ca/src/lib.rs`: the two `Pay` fields; `Pay::new`.
- `crates/payroll-ca/src/calc.rs`: TC and TCP in `federal_and_provincial`; E in `quebec_tax`.
- Every `Pay { ... }` literal in the tests (they stop compiling otherwise):
  `crates/payroll-ca/tests/{cases,edition_124,json,ontario_case,pre_tax_and_bonus,properties,quebec_federal,quebec_income_tax,t4032}.rs`
  (`quebec_income_tax.rs` has two). Add `federal_claim_basic: false, provincial_claim_basic:
  false,` after `quebec_additional_tax`. Check with `grep -rn "Pay {" crates xtask`.
- `crates/payroll-ca/tests/no_td1.rs` (new).
- `README.md`: the JS example and one paragraph.

## Step 1: the fields

In `crates/payroll-ca/src/lib.rs`, add at the end of `pub struct Pay`:

```rust
    /// No federal TD1 on file: TC is BPAF at net income NI = A + HD (T4127 Chapter 2), and
    /// `federal_claim` is ignored.
    #[serde(default)]
    pub federal_claim_basic: bool,
    /// No provincial or territorial TD1 on file: TCP is the basic personal amount (Table
    /// 8.2), BPAMB at NI in Manitoba, BPAYT at NI in Yukon; in Quebec E is Revenu Québec's
    /// basic personal amount. `provincial_claim` is ignored.
    #[serde(default)]
    pub provincial_claim_basic: bool,
```

and `federal_claim_basic: false, provincial_claim_basic: false,` at the end of the literal in
`Pay::new`. Extend the doc comment of `federal_claim` ("TC: federal total claim amount from Form TD1 …")
by adding "; see `federal_claim_basic`", and likewise for `provincial_claim`. Add the two lines
to every test literal listed above.

Run: `cargo test --workspace`
Expected: passes (nothing reads the flags yet).

## Step 2: the tests

Create `crates/payroll-ca/tests/no_td1.rs`. Build pays with `Pay::new(date, province, p)` and
set gross, pensionable, insurable (all equal) and the fields named. Helpers: `factor(&d, name)`
as in `tests/edition_124.rs`; `with_claims(pay, tc, tcp)` returning a copy with the flags off and
the claims set. "Same tax" means `federal_tax`, `provincial_tax` and `total_tax` are equal.

1. **PDOC, normal income.** Each of these `cases/pdoc-124.csv` rows (pay date 2027-01-15,
   everything else zero), calculated with both flags on and both claims `0`, gives PDOC's
   federal and provincial tax (PDOC was given the basic amounts as claims):
   - ON, P 52, 800.00: federal 54.68, provincial 33.39 (first data row; claims 16,879 / 13,261).
   - YT, P 52, 800.00: federal 54.68, provincial 24.99 (claims 16,879 / 16,879: BPAYT).
   - MB, P 12, 12,000.00 with `ytd_cpp_base_and_first` 4,039.00, `ytd_ei` 1,161.12,
     `ytd_pensionable` 72,000.00: federal 1,891.73, provincial 1,384.37 (claims 16,879 /
     15,780; NI ≈ 140,141 is below both phase-out starts).
   - 2026, `cases/pdoc-123.csv` first data row: ON, 2026-07-15, P 52, 800.00: federal 55.74,
     provincial 33.58 (claims 16,452 / 12,989).
   Each also has the same tax as `with_claims(pay, BPAF max, basic amount)`.
2. **Federal phase-out.** ON, 2027-01-15, P 26, 10,000.00. By hand: C = 0.0575 × (10,000 −
   134.61) = 567.26; C2 = 0; F5 = 567.26 × (0.01/0.0575) = 98.65; A = 26 × (10,000 − 98.65)
   = 257,435.10; BPAF = 16,879 − (257,435.10 − 186,157) × (1,665/79,046) = 15,377.62.
   With `federal_claim_basic` only (claims 16,879 / 13,261 set):
   - factor `BPAF` = 15,377.62 and factor `A` = 257,435.10;
   - same federal tax as `with_claims(pay, 15377.62, 13261)`;
   - federal tax HIGHER than with the flag off: K1 falls from 2,363.06 to 2,152.87 (0.14 ×
     15,377.62), so T1 rises by 210.19 and the per-pay federal tax by 210.19 / 26 = 8.08
     (assert the difference is 8.08 or 8.09 to allow the per-pay rounding);
   - provincial tax unchanged (the provincial flag is off).
3. **NI includes HD.** The same pay with `prescribed_zone` 1,000.00: A is 256,435.10 and factor
   `BPAF` is still 15,377.62 (NI = A + HD).
4. **Above the phase-out.** ON, P 26, 12,000.00 (A > 265,203): factor `BPAF` = 15,214.00.
5. **Manitoba phase-out.** MB, 2027-01-15, P 12, 25,000.00. By hand: C = 0.0575 × (25,000 −
   291.66) = 1,420.73; F5 = 247.08; A = 12 × (25,000 − 247.08) = 297,035.04; BPAMB = 15,780 −
   (297,035.04 − 200,000) × (15,780/200,000) = 8,123.94. With `provincial_claim_basic` only
   (claims 16,879 / 15,780): factor `BPAMB` = 8,123.94; same provincial tax as
   `with_claims(pay, 16879, 8123.94)`; provincial tax HIGHER than with the flag off by
   (0.108 × 15,780 − 0.108 × 8,123.94) / 12 = (1,704.24 − 877.39) / 12 = 68.90 (assert 68.90 or
   68.91 — K1P is rounded to cents before T4, check the code's order); federal tax unchanged.
6. **Yukon phase-out.** YT, P 26, 10,000.00 with `provincial_claim_basic` only: factor `BPAYT`
   = 15,377.62 (the BPAF of test 2: same A), same provincial tax as `with_claims(pay, 16879,
   15377.62)`.
7. **Other provinces.** For every province but QC, MB and YT, 2027, P 26, 2,400.00, with
   `provincial_claim_basic`: same tax as `with_claims(pay, 16879, rates.province(p).basic_amount)`
   (take `rates` from `payroll_ca::rates::rate_set_for`).
8. **Quebec.** `first_pays()` of `tests/quebec_income_tax.rs` (copy it: QC, 2026-12-11, P 26,
   4,000.00, `rpp_rrsp` 200.00) with `provincial_claim_basic`: factor `Q:E` = 18,952 and the same
   tax as with `provincial_claim` 18,952. A 2027 QC pay with `federal_claim_basic` works in
   `calculate_federal` and gives the same federal tax as with `federal_claim` 16,879.
9. **A bonus, normal income.** ON, 2027, P 26, 2,400.00 with `bonus` 1,000.00 (pensionable and
   insurable 3,400.00) and both flags: same tax, `bonus_federal_tax` and `bonus_provincial_tax`
   as `with_claims(pay, 16879, 13261)`.
10. **Flags off change nothing.** A pay with the flags false and claims 0 differs from the same
    pay with the flags true (federal tax lower with the flags): the flags are read. And
    `cargo test --workspace` keeps every existing test and case row.
11. **JSON default.** Serialize `Pay::new(...)` to a `serde_json::Value`, remove
    `federal_claim_basic` and `provincial_claim_basic` from the object, deserialize: both are
    `false`. A serialized pay has `"federal_claim_basic": false`.

Run: `cargo test -p payroll-ca --test no_td1`
Expected: tests 1 to 9 fail (the flags are not read), 10 fails, 11 passes.

## Step 3: TC and TCP in `calc.rs`

In `federal_and_provincial`, right after `let quebec = …`, compute `let ni = a +
pay.prescribed_zone;` and replace `pay.federal_claim` in K1 with:

```rust
    let tc = if pay.federal_claim_basic {
        f.tagged("BPAF", tag, rates.federal_basic_personal_amount(ni))
    } else {
        pay.federal_claim
    };
    let k1 = f.tagged("K1", tag, cents(low_f * tc));
```

After `let low_p = …`, replace `pay.provincial_claim` in K1P with:

```rust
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
```

The factor is pushed only when its flag is on, so the factor lists of existing pays do not
change. `f.tagged` with `tag` "" puts the plain name; with " with B" / " without B" the bonus
runs get their own.

In `quebec_tax`, `E` becomes:

```rust
    let claim = if pay.provincial_claim_basic {
        q.basic_amount
    } else {
        pay.provincial_claim
    };
    let e = f.put(
        "Q:E",
        claim.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero),
    );
```

`validate` is unchanged: a claim given with a flag on is still checked, and ignored.

Run: `cargo test -p payroll-ca --test no_td1`, then `cargo test --workspace`
Expected: passes. If a hand value disagrees with the code, recheck the quoted formula and
`PhaseOut::at`; never change an existing expected value, a `cases/*.csv` row or a T4127 figure.

## Step 4: the README

In the JS example in `README.md`, after `quebec_additional_tax`, add (move the trailing comma):

```js
  federal_claim_basic: false,      // no federal TD1: TC = BPAF at NI (federal_claim ignored)
  provincial_claim_basic: false    // no provincial TD1: TCP = basic amount, BPAMB, BPAYT
```

and after the sentence on `federal_claim`/`provincial_claim` in the limits or usage text, one
paragraph: "With no TD1 on file, set `federal_claim_basic` and `provincial_claim_basic`
instead of claims: TC is BPAF at net income, TCP the province's basic personal amount (BPAMB and
BPAYT at net income in Manitoba and Yukon; Revenu Québec's basic amount for E in Quebec)."

## Verification

Run each as its own command:

1. `cargo fmt --all --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace`
4. `cargo build -p payroll-ca-wasm --target wasm32-unknown-unknown --release`

Done when: `cargo test --workspace`
