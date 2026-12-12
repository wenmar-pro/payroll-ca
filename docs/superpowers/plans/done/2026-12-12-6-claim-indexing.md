# Claim indexing: Table 8.2's index rates and `index_claim`

**Goal:** every `rates::Jurisdiction` carries its Table 8.2 index rate (`index_rate:
Option<Decimal>`, `None` where the table shows "–"), and a new
`payroll_ca::index_claim(claim, non_indexed, province, year)` runs T4127's Chapter 2 indexing
worksheet: it takes a TD1 claim of year `year - 1` to year `year`. Nothing calculates
differently: every existing test and `cases/*.csv` row passes unchanged.

**Why:** Wenmar (the only user of this crate) keeps each employee's TD1 claims. When the year
turns and no new TD1 is on file, T4127 tells the employer to index the old claim ("indexing is
considered more accurate" than claim codes). Wenmar's plan 4458 calls exactly this API:
keep the names and the signature below.

Do not bump the version, tag or release: the owner releases with `bin/release`.

**Sources** (`reference/` is gitignored; in a worktree it is a link to the main checkout's):
- `reference/t4127-124/t4127-124.txt` (2027 text): Chapter 2 lines 248 to 285; Table 8.2 "Other
  rates and amounts for 2027" lines 1533 to 1557; its reprint of the 2026 table, Table 8.23,
  lines 1904 to 1925.
- `reference/t4127-123/t4127-123.txt` (July 2026 text): Table 8.2 "effective July 1, 2026",
  lines 493 to 512. `reference/t4127-123/t4127-jan-123.txt` (January 2026 text): Manitoba lines
  210 to 214, Chapter 2 line 318, Table 8.2 lines 1563 to 1582.

## The worksheet (quoted, t4127-124.txt lines 264 to 285)

> 1. Enter the total claim amount reported on Form TD1
> 2. Minus: Any pension income amount, tuition fees, and full-time or part-time education
>    amounts claimed on Form TD1*
> 3. Amount subject to annual indexing (line 1 minus line 2)
> 4. Enter the indexing factor that applies for the year**
> 5. Multiply line 3 by line 4 (rounded to the nearest dollar)
> 6. Enter the amount from line 2 (non-indexed amounts)
> 7. Revised factor TC or TCP (total of personal tax credits amounts) (line 5 plus line 6)
>
> \* For Ontario only, do not include any amounts on line 2, since all Ontario credits are indexed.
> \** Yukon personal amounts are not directly attributable to indexing, because they have
> harmonized amounts with the federal values.
>
> No indexing applies to British Columbia, Manitoba and Prince Edward Island.

The "indexing factor" of line 4 is `1 + index rate` (Table 8.2's "Index rate" column).
"Rounded to the nearest dollar" is half up (Chapter 1's rule, applied to dollars).

## The index rates (copy these; cite the table lines in the code comments)

| | 2026: ed123.rs | 2027: ed124.rs |
|---|---|---|
| Federal | 0.020 | 0.026 |
| AB | 0.020 | 0.020 (footnote *: "the lower of the CPI and 2.0%") |
| BC | 0.022 | `None` ("–"; indexation paused 2027 to 2030, line 198) |
| MB | `None` (see below) | `None` ("–") |
| NB | 0.020 | 0.026 |
| NL | 0.011 | 0.033 |
| NS | 0.016 | 0.035 |
| NT | 0.020 | 0.026 |
| NU | 0.020 | 0.026 |
| ON | 0.019 | 0.021 |
| PE | `None` ("–") | `None` ("–") |
| SK | 0.020 | 0.026 (footnote **: the basic amount also rises by $500, outside the worksheet) |
| YT | 0.020 | 0.026 |
| QC | no entry (`RateSet.provinces` has no QC) | no entry |

2026 column: Table 8.2 of the July 2026 text, `t4127-123.txt` lines 497 to 512 (the same
figures as `other-rates-amounts-26e.csv` and the January 2026 text's lines 1567 to 1582).
2027 column: `t4127-124.txt` lines 1537 to 1552.

**Manitoba 2026 is `None`, not 0.021.** The 2026 Table 8.2 prints 0.021 for MB, but the January
2026 text says (lines 211 and 212) "for 2025 and subsequent tax years, the Manitoba Basic Personal
Amount (BPAMB) and the Manitoba personal income tax bracket thresholds will not be indexed", the
2026 BPAMB stayed 15,780, and the 2027 text's reprint of the 2026 table (Table 8.23, line 1912)
shows "–" for MB. Write `None` with a comment that quotes both. If you find a line in
`reference/` that contradicts this, stop and report it instead of choosing.

## Files

- `crates/payroll-ca/src/rates.rs`: `Jurisdiction.index_rate`.
- `crates/payroll-ca/src/rates/ed123.rs`, `crates/payroll-ca/src/rates/ed124.rs`: the values.
- `crates/payroll-ca/src/lib.rs`: `index_claim`.
- `crates/payroll-ca/tests/index_claim.rs` (new).
- `README.md`: the "Indexing claims at the new year" limit.

## Step 1: the tests first

Create `crates/payroll-ca/tests/index_claim.rs`:

```rust
//! T4127 Chapter 2, Option 1: indexing a TD1 claim to the next year.

use chrono::NaiveDate;
use payroll_ca::rates::editions;
use payroll_ca::{Error, Province, index_claim};
use rust_decimal::{Decimal, dec};

fn rates_of(edition: u32) -> Vec<(Option<Province>, Option<Decimal>)> {
    let set = editions().iter().find(|s| s.edition == edition).unwrap();
    let mut all = vec![(None, set.federal.index_rate)];
    all.extend(set.provinces.iter().map(|(p, j)| (Some(*p), j.index_rate)));
    all
}
```

Then these tests (names are suggestions; values are binding):

1. **The table, both editions.** `rates_of(123)` contains exactly: federal 0.020, AB 0.020,
   BC 0.022, MB None, NB 0.020, NL 0.011, NS 0.016, NT 0.020, NU 0.020, ON 0.019, PE None,
   SK 0.020, YT 0.020. `rates_of(124)`: federal 0.026, AB 0.020, BC None, MB None, NB 0.026,
   NL 0.033, NS 0.035, NT 0.026, NU 0.026, ON 0.021, PE None, SK 0.026, YT 0.026. Compare as
   a list in the order of `RateSet.provinces` (AB, BC, MB, NB, NL, NS, NT, NU, ON, PE, SK, YT).
2. **Ontario's worksheet.** `index_claim(dec!(12989), dec!(0), Some(Province::ON), 2027)` is
   `13262`: 12,989 × 1.021 = 13,261.769, rounded to the dollar. (CRA's 2027 Ontario basic
   amount is 13,261: CRA indexes the unrounded legislated amount, the worksheet the rounded
   claim. Assert 13262, and say so in a comment.) A second claim: 15,000 → 15,315
   (15,000 × 1.021 = 15,315.000).
3. **Ontario ignores line 2.** `index_claim(dec!(20000), dec!(5000), Some(Province::ON), 2027)`
   equals `index_claim(dec!(20000), dec!(0), Some(Province::ON), 2027)` = 20,420.
4. **Federal with a non-indexed part.** `index_claim(dec!(20000), dec!(5000), None, 2027)` =
   round(15,000 × 1.026) + 5,000 = 15,390 + 5,000 = 20,390.
5. **No indexing returns the claim.** For 2027: BC 13,216, MB 15,780, PE 15,000 come back
   unchanged; for 2026: MB 15,780 and PE 15,000 unchanged. `Some(Province::QC)` returns the
   claim unchanged for 2026 and 2027 (any claim, e.g. 18,952 with non_indexed 0).
6. **2026 basic amounts indexed by the 2027 rates.** `index_claim(ed123 basic, 0, Some(p),
   2027)` equals the ed124 `basic_amount` for NB (13,664 → 14,019.264 → 14,019), NS (11,932 →
   12,349.62 → 12,350), NU (19,659 → 20,170.134 → 20,170) and NL (15,000 × 1.033 = 15,495; the
   text says so at line 204: "the BPA is increased to $15,000 plus indexation, resulting in a BPA
   of $15,495"). Do not assert equality for the others; the worksheet gives: federal 16,452 →
   16,880 (BPAF maximum is 16,879), ON 12,989 → 13,262 (13,261), AB 22,769 → 23,224 (23,225),
   NT 18,198 → 18,671 (18,672), YT 16,452 → 16,880 (BPAYT = BPAF, footnote **), SK 20,381 →
   20,911 (21,411: the $500 of footnote ** is not indexing). Assert these worksheet values in
   one test, with a comment that CRA's published amounts differ by a dollar (or by SK's $500)
   and that the worksheet, not the table, is what `index_claim` computes.
7. **2026 is an edition year.** `index_claim(dec!(12000), dec!(0), Some(Province::ON), 2026)` =
   round(12,000 × 1.019) = 12,228; BC 2026: 10,000 → 10,220.
8. **Out of range.** Years 2025 and 2028 give `Err(Error::DateOutOfRange { date, effective,
   valid_until })` with `date` = January 1 of that year, `effective` = 2026-07-01 and
   `valid_until` = 2027-12-31.
9. **Invalid input.** `index_claim(dec!(1000), dec!(1001), None, 2027)` is
   `Err(Error::InvalidPay(_))`; so are a negative `claim` and a negative `non_indexed`.

Run: `cargo test -p payroll-ca --test index_claim`
Expected: fails to compile (`no field index_rate`, `no function index_claim`).

## Step 2: `Jurisdiction.index_rate`

In `crates/payroll-ca/src/rates.rs`, add to `pub struct Jurisdiction`, after `basic_amount`:

```rust
    /// Table 8.2's "Index rate" of the edition's year: the rate that took last year's
    /// personal amounts to this year's (T4127 Chapter 2, Option 1 indexing). `None` where the
    /// table shows "–" (no indexing).
    pub index_rate: Option<Decimal>,
```

In both `ed123.rs` and `ed124.rs`, give `fn jur` a third parameter `index_rate:
Option<Decimal>` and set it in the literal. Update every `jur(...)` call (federal and the twelve
provinces and territories) with the value from the table above, and add the source to the
comment above each jurisdiction, e.g. `// Index rate 0.021: Table 8.2, t4127-124.txt line 1547.`
Put the Manitoba 2026 explanation (above) in `ed123.rs` at MB. Update the module docs of
`ed124.rs` ("What changed …") with one line: "Index rates (Table 8.2): BC paused, so `None`".

Nothing in `calc.rs` reads `index_rate`.

Run: `cargo test -p payroll-ca --test index_claim` (still fails: no `index_claim`).

## Step 3: `index_claim`

In `crates/payroll-ca/src/lib.rs`, after `calculate_federal`, add (imports: `chrono::Datelike`,
`rust_decimal::RoundingStrategy`):

```rust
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
```

`editions()` is oldest first, so "the first edition whose `effective` is in `year`" is the
`find` above. Add one line to the crate docs at the top of `lib.rs`: "[`index_claim`] indexes a
last-year TD1 claim to this year (T4127 Chapter 2)."

Run: `cargo test -p payroll-ca --test index_claim`
Expected: passes. If a hand value above disagrees with the code, recheck the table line and the
worksheet before changing anything; never change a quoted T4127 figure to make a test pass.

## Step 4: the README

Replace the "**Indexing claims at the new year.**" bullet in `README.md` with:

```markdown
- **Indexing claims at the new year.** `index_claim(claim, non_indexed, province, year)` runs
  T4127's Chapter 2 indexing worksheet with Table 8.2's index rate for `year` (`province: None`
  for the federal claim). BC (2027), Manitoba and PEI are not indexed and Quebec's claim is
  Revenu Québec's: the claim comes back unchanged. The worksheet rounds the indexed claim, so it
  can differ by a dollar from CRA's published basic amount. Which claims to index, and when, is
  the caller's.
```

## Verification

Run each as its own command:

1. `cargo fmt --all --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace`
4. `cargo build -p payroll-ca-wasm --target wasm32-unknown-unknown --release`

Never change an existing test's expected value, a `cases/*.csv` row, or a T4127 figure.

Done when: `cargo test --workspace`
