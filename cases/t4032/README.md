# T4032 table extracts

CRA's payroll deductions tables (T4032), read from the PDFs with
`cargo xtask t4032-import <pdf-dir> <province> <out.csv> [edition]` (PDFs from canada.ca, kept in
`reference/`, not committed). Claim amounts come from `reference/t4127-<edition>/`; name the
edition the tables belong to (`123` for the 2026 tables), or the newest edition is used.

- `<province>-<effective>.csv`: one row per income range of a federal or provincial tax table:
  `province,periods,table,from,to,cc0..cc10` (the tax for claim codes 0 to 10; a blank cell in the
  table is `0.00`).
- `claims-<province>.csv`: the claim amount each claim code stands for (T4127 "Option 1, TC").

CRA computes a row at the middle of its range and rounds it to the nearest 5 cents.

## Status: passing, within 10 cents a pay

`tests/t4032.rs` compares the engine with every amount (Ontario 2026: 33,792 amounts). The
test models the table method in the test (not in the engine, which matches PDOC):

1. **A year of the same pay.** The tables are built on a year of the same pay, so they include
   CPP2 and cap CPP, CPP2 and EI at the yearly maximums. The test models that year through the
   engine's year-to-date inputs: at an annual income at a cap, the pay's CPP, CPP2 or EI is the
   annual maximum divided by the periods. With no year-to-date (the first pay of a year) the
   engine has no CPP2 on a pay below the YMPE and no caps, and provincial amounts at
   $250,000 a year differ by up to $24 a month.
2. **The BPAF phase-out on the federal claim.** Above net income $181,440 the tables reduce
   the basic part of every claim code by the BPAF shortfall (to $227.22 a year at the top
   rate). The test computes A from a first calculation and re-runs with the phased-out claim.

Amounts must then agree within 10 cents a pay (two nickels). Measured against the formula
method, the tables' federal amounts run $0.24-$0.66 a year above it below the YMPE, stepping
at taxable incomes of $36,000 and $48,000, by a cause not in the T4127 text; annual-versus-
per-pay rounding also flips some nickels (102 provincial amounts by one nickel). Without the
modelling above, 19,112 of the 33,792 amounts differ.
