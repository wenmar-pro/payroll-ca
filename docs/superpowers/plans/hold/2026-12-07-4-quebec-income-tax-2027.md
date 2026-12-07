# Quebec income tax: Revenu Québec's 2027 values

<!-- dangle: depends=3 -->

Parked in `hold/` until Revenu Québec publishes TP-1015.F-V (2027-01). On 2026-12-07 its page,
https://www.revenuquebec.ca/en/online-services/forms-and-publications/current-details/tp-1015.f-v/,
said "The 2027-01 version of this document will be available soon". To activate: check that the PDF
below downloads, then `git mv` this file into `docs/superpowers/plans/`.

**Goal:** `RateSet.quebec` of the 124th edition (`crates/payroll-ca/src/rates/ed124.rs`) becomes
`Some(QuebecRates { .. })` with the 2027 values, so `calculate` works for Quebec pays dated in 2027.

## Steps

1. Download https://www.revenuquebec.ca/documents/en/formulaires/tp/TP-1015.F-V%282027-01%29.pdf
   into `reference/tp1015-2027/` (curl with a browser-like User-Agent), record its SHA-256 in
   `reference/tp1015-2027/SOURCES.md`, and run
   `pdftotext -layout 'TP-1015.F-V(2027-01).pdf' tp1015-2027.txt`.
2. Compare its section 2.1.1 with `reference/tp1015-2026/tp1015-2026.txt` (lines 390 to 575),
   with the numbers masked out, as was done for T4127:
   `sed -E 's/\$?[0-9][0-9,]*(\.[0-9]+)?%?/N/g'` on both, then `diff`. If any formula changed
   (not only numbers), stop and write what changed in this plan's place: the formula code needs a
   new plan.
3. Fill `QuebecRates` in `ed124.rs` from section 2.1.1 of the 2027 guide: the Step 2 table
   (thresholds, rates T, constants K), the basic personal amount (the "$… (the basic personal
   amount for 2027)" in variable E1), the deduction for workers (rate and annual maximum), and
   the credit rate on E. Cite the guide's lines in comments, as `ed123.rs` does.
4. Tests in `crates/payroll-ca/tests/quebec_income_tax.rs`: the 2027 guide's Appendix 1 example
   ("For the last 4 pay periods" and the first periods without the Q and Q1 terms), worked the
   same way as the 2026 tests, dated 2027-01-15. Replace the test that a 2027 Quebec pay is
   `QuebecTablesUnavailable` with one for a date after the 124th edition (2028-01-01 is
   `DateOutOfRange`).
5. Check the 2027 QPP and QPIP figures in the guide's sections 3 and 4 against T4127's
   (`ed124.rs`: QPP max 4,611.60, QPP2 max 428.00, QPIP max 455.80 employee and 638.12 employer).
   If they differ, stop and report it.
6. README: Quebec tax covers 2026 and 2027.

Done when: `cargo test --workspace`
