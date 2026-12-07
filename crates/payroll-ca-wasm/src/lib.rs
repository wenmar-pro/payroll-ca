//! WebAssembly bindings for `payroll-ca`. `calculate` takes and returns plain JavaScript
//! objects shaped like the crate's serde JSON: snake_case fields, decimals as strings,
//! provinces as two-letter codes.

use payroll_ca::{Deductions, Error, Pay, rates};
use wasm_bindgen::prelude::*;

/// Calculate the deductions for one pay (T4127 Option 1).
///
/// `pay` is an object with the fields of `Pay` (see the README). The result is an object
/// with `federal_tax`, `provincial_tax`, `total_tax`, `cpp`, `cpp2`, `ei`, `employer_cpp`,
/// `employer_cpp2`, `employer_ei`, `bonus_federal_tax`, `bonus_provincial_tax`, `qpip`,
/// `employer_qpip` (decimal strings) and `factors` (`[name, value]` pairs).
/// For Quebec, `provincial_tax` is Quebec income tax. Invalid input, dates outside the
/// editions, and Quebec pays whose Quebec tables are not held (2027) throw an error with the
/// message.
#[wasm_bindgen]
pub fn calculate(pay: JsValue) -> Result<JsValue, JsError> {
    run(pay, payroll_ca::calculate)
}

/// As `calculate`, without provincial or territorial tax, and for Quebec too: CPP or QPP,
/// EI, QPIP and federal tax.
#[wasm_bindgen]
pub fn calculate_federal(pay: JsValue) -> Result<JsValue, JsError> {
    run(pay, payroll_ca::calculate_federal)
}

fn run(
    pay: JsValue,
    calculation: fn(&Pay) -> Result<Deductions, Error>,
) -> Result<JsValue, JsError> {
    let pay: Pay = serde_wasm_bindgen::from_value(pay).map_err(|e| JsError::new(&e.to_string()))?;
    let deductions = calculation(&pay).map_err(|e| JsError::new(&e.to_string()))?;
    serde_wasm_bindgen::to_value(&deductions).map_err(|e| JsError::new(&e.to_string()))
}

/// The newest T4127 edition the crate holds, for example `"124 (2027-01-01 to 2027-12-31)"`.
#[wasm_bindgen]
pub fn edition() -> String {
    let all = rates::editions();
    all[all.len() - 1].describe()
}

/// The T4127 edition used for a pay dated `pay_date` (`YYYY-MM-DD`), for example
/// `"123 (2026-07-01 to 2026-12-31)"`. Throws if the date is invalid or no edition covers it.
#[wasm_bindgen]
pub fn edition_for(pay_date: &str) -> Result<String, JsError> {
    let date = chrono::NaiveDate::parse_from_str(pay_date, "%Y-%m-%d")
        .map_err(|e| JsError::new(&format!("invalid pay_date {pay_date:?}: {e}")))?;
    rates::rate_set_for(date)
        .map(|set| set.describe())
        .map_err(|e| JsError::new(&e.to_string()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn edition_names_the_newest_edition_and_its_dates() {
        assert_eq!(super::edition(), "124 (2027-01-01 to 2027-12-31)");
    }

    #[test]
    fn edition_for_picks_the_edition_by_pay_date() {
        assert_eq!(
            super::edition_for("2026-12-31").ok(),
            Some("123 (2026-07-01 to 2026-12-31)".to_string())
        );
        assert_eq!(
            super::edition_for("2027-01-01").ok(),
            Some("124 (2027-01-01 to 2027-12-31)".to_string())
        );
    }
}
