# Pay::new and an open Error: new inputs no longer break the caller

**Goal:** a caller builds a `Pay` with `Pay::new(pay_date, province, periods_per_year)` and sets
only the fields it has, so a field added to `Pay` later does not break it; and `Error` is
`#[non_exhaustive]`, so a variant added later does not break a caller's `match`. Nothing
calculates differently: every existing test and `cases/*.csv` row passes unchanged.

**Why:** Wenmar, the only user of this crate (it pins a git rev), builds `Pay` as a struct
literal in one adapter (`crates/accounting/src/payroll/engine.rs` in the Wenmar repository).
Moving it from rev `f08bbb9` to `e5db80b` meant writing out twelve new fields as zero
(rpp_rrsp … quebec_additional_tax) and matching a new `Error` variant. With `Pay::new` and a
wildcard arm, the next move is a rev change only.

Do not bump the version, tag or release: the owner releases with `bin/release`.

## Files

- `crates/payroll-ca/src/lib.rs`
- `crates/payroll-ca/tests/json.rs` (one new test)
- `README.md` (the usage example)

## Step 1: the test first

Add to the end of `crates/payroll-ca/tests/json.rs`:

```rust
/// `Pay::new` is the literal with every amount zero, no exemption, no birth date: the same
/// deductions as writing the fields out.
#[test]
fn pay_new_is_the_zero_pay() {
    let mut built = Pay::new(
        NaiveDate::from_ymd_opt(2026, 8, 14).unwrap(),
        Province::ON,
        26,
    );
    built.gross_taxable = dec!(2400.00);
    built.pensionable = dec!(2400.00);
    built.insurable = dec!(2400.00);
    built.federal_claim = dec!(16452.00);
    built.provincial_claim = dec!(12989.00);
    assert_eq!(built, ontario_pay());
    assert_eq!(calculate(&built).unwrap(), calculate(&ontario_pay()).unwrap());
}
```

`ontario_pay()` (top of the same file) sets every other field to zero, `false` or `None`. If it
sets any field to something else, set that field on `built` too, so the two are equal.

Run: `cargo test -p payroll-ca --test json pay_new_is_the_zero_pay`
Expected: fails to compile (`no function or associated item named new`).

## Step 2: `Pay::new`

In `crates/payroll-ca/src/lib.rs`, directly after the `pub struct Pay { ... }` block, add an
`impl Pay` with one function. Write every field of `Pay` in the literal, in the struct's order:
read the struct and copy its field list. Each `Decimal` field is `Decimal::ZERO`, each `bool` is
`false`, each `Option` is `None`; `pay_date`, `province` and `periods_per_year` come from the
arguments.

```rust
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
            // … every remaining field of `Pay`, in order …
        }
    }
}
```

Run: `cargo test -p payroll-ca --test json`
Expected: passes.

## Step 3: `Error` is non-exhaustive

In `crates/payroll-ca/src/lib.rs`, put `#[non_exhaustive]` on the line directly above
`pub enum Error {` (below its `#[derive(...)]`), and add to its doc comment:
`/// New variants may be added; match with a wildcard arm.`

Inside this crate nothing changes (`non_exhaustive` binds only other crates). The tests in
`crates/payroll-ca/tests/` are other crates: run them and add a `_ => …` arm to any `match` on
`Error` that no longer compiles (`assert!(matches!(..))` and `assert_eq!` need nothing). Check
`crates/payroll-ca-wasm/src/` the same way.

Run: `cargo test --workspace`
Expected: passes.

## Step 4: the README

In `README.md`, change the usage example that builds a `Pay` literal to build it with
`Pay::new(...)` and set the fields it uses, and add one sentence after it: "Fields added in a
later version start at zero in `Pay::new`." If the README has no such example, add none.

## Verification

Run each as its own command:

1. `cargo fmt --all --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace`
4. `cargo build -p payroll-ca-wasm --target wasm32-unknown-unknown --release`

Done when: `cargo test --workspace`
