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

#[test]
fn table_8_2_index_rates_both_editions() {
    // Order: federal, then RateSet.provinces (AB, BC, MB, NB, NL, NS, NT, NU, ON, PE, SK, YT).
    let some = |s: Decimal| Some(s);
    assert_eq!(
        rates_of(123),
        vec![
            (None, some(dec!(0.020))),
            (Some(Province::AB), some(dec!(0.020))),
            (Some(Province::BC), some(dec!(0.022))),
            (Some(Province::MB), None),
            (Some(Province::NB), some(dec!(0.020))),
            (Some(Province::NL), some(dec!(0.011))),
            (Some(Province::NS), some(dec!(0.016))),
            (Some(Province::NT), some(dec!(0.020))),
            (Some(Province::NU), some(dec!(0.020))),
            (Some(Province::ON), some(dec!(0.019))),
            (Some(Province::PE), None),
            (Some(Province::SK), some(dec!(0.020))),
            (Some(Province::YT), some(dec!(0.020))),
        ]
    );
    assert_eq!(
        rates_of(124),
        vec![
            (None, some(dec!(0.026))),
            (Some(Province::AB), some(dec!(0.020))),
            (Some(Province::BC), None),
            (Some(Province::MB), None),
            (Some(Province::NB), some(dec!(0.026))),
            (Some(Province::NL), some(dec!(0.033))),
            (Some(Province::NS), some(dec!(0.035))),
            (Some(Province::NT), some(dec!(0.026))),
            (Some(Province::NU), some(dec!(0.026))),
            (Some(Province::ON), some(dec!(0.021))),
            (Some(Province::PE), None),
            (Some(Province::SK), some(dec!(0.026))),
            (Some(Province::YT), some(dec!(0.026))),
        ]
    );
}

#[test]
fn ontarios_worksheet() {
    // 12,989 × 1.021 = 13,261.769, rounded to the dollar. CRA's 2027 Ontario basic
    // amount is 13,261: CRA indexes the unrounded legislated amount, the worksheet
    // the rounded claim.
    assert_eq!(
        index_claim(dec!(12989), dec!(0), Some(Province::ON), 2027).unwrap(),
        dec!(13262)
    );
    assert_eq!(
        index_claim(dec!(15000), dec!(0), Some(Province::ON), 2027).unwrap(),
        dec!(15315)
    );
}

#[test]
fn ontario_ignores_line_2() {
    assert_eq!(
        index_claim(dec!(20000), dec!(5000), Some(Province::ON), 2027).unwrap(),
        index_claim(dec!(20000), dec!(0), Some(Province::ON), 2027).unwrap()
    );
    assert_eq!(
        index_claim(dec!(20000), dec!(5000), Some(Province::ON), 2027).unwrap(),
        dec!(20420)
    );
}

#[test]
fn federal_with_a_non_indexed_part() {
    // round(15,000 × 1.026) + 5,000 = 15,390 + 5,000.
    assert_eq!(
        index_claim(dec!(20000), dec!(5000), None, 2027).unwrap(),
        dec!(20390)
    );
}

#[test]
fn no_indexing_returns_the_claim() {
    for (claim, province) in [
        (dec!(13216), Province::BC),
        (dec!(15780), Province::MB),
        (dec!(15000), Province::PE),
    ] {
        assert_eq!(
            index_claim(claim, dec!(0), Some(province), 2027).unwrap(),
            claim,
            "{province:?} 2027"
        );
    }
    for (claim, province) in [(dec!(15780), Province::MB), (dec!(15000), Province::PE)] {
        assert_eq!(
            index_claim(claim, dec!(0), Some(province), 2026).unwrap(),
            claim,
            "{province:?} 2026"
        );
    }
    for year in [2026, 2027] {
        assert_eq!(
            index_claim(dec!(18952), dec!(0), Some(Province::QC), year).unwrap(),
            dec!(18952),
            "QC {year}"
        );
    }
}

#[test]
fn the_2026_basic_amounts_at_the_2027_rates() {
    let set124 = editions().iter().find(|s| s.edition == 124).unwrap();
    for province in [Province::NB, Province::NS, Province::NU, Province::NL] {
        let basic123 = editions()
            .iter()
            .find(|s| s.edition == 123)
            .unwrap()
            .province(province)
            .basic_amount;
        assert_eq!(
            index_claim(basic123, dec!(0), Some(province), 2027).unwrap(),
            set124.province(province).basic_amount,
            "{province:?}"
        );
    }

    // The worksheet, not CRA's published amount: CRA's differ by a dollar (or by
    // SK's $500 of Table 8.2's footnote **) and indexing rounds the rounded claim.
    let cases = [
        (None, dec!(16452), dec!(16880)), // BPAF maximum 16,879
        (Some(Province::ON), dec!(12989), dec!(13262)), // 13,261
        (Some(Province::AB), dec!(22769), dec!(23224)), // 23,225
        (Some(Province::NT), dec!(18198), dec!(18671)), // 18,672
        (Some(Province::YT), dec!(16452), dec!(16880)), // BPAYT = BPAF, footnote **
        (Some(Province::SK), dec!(20381), dec!(20911)), // 21,411: $500 is not indexing
    ];
    for (province, claim, expected) in cases {
        assert_eq!(
            index_claim(claim, dec!(0), province, 2027).unwrap(),
            expected,
            "{province:?}"
        );
    }
}

#[test]
fn the_2026_edition_year() {
    assert_eq!(
        index_claim(dec!(12000), dec!(0), Some(Province::ON), 2026).unwrap(),
        dec!(12228)
    );
    assert_eq!(
        index_claim(dec!(10000), dec!(0), Some(Province::BC), 2026).unwrap(),
        dec!(10220)
    );
}

#[test]
fn years_without_an_edition_are_out_of_range() {
    for year in [2025, 2028] {
        assert_eq!(
            index_claim(dec!(12000), dec!(0), Some(Province::ON), year).unwrap_err(),
            Error::DateOutOfRange {
                date: NaiveDate::from_ymd_opt(year, 1, 1).unwrap(),
                effective: NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(),
                valid_until: NaiveDate::from_ymd_opt(2027, 12, 31).unwrap(),
            },
            "{year}"
        );
    }
}

#[test]
fn invalid_claims_are_rejected() {
    for (claim, non_indexed) in [
        (dec!(1000), dec!(1001)),
        (dec!(-1), dec!(0)),
        (dec!(1000), dec!(-1)),
    ] {
        assert!(
            matches!(
                index_claim(claim, non_indexed, None, 2027),
                Err(Error::InvalidPay(_))
            ),
            "{claim} / {non_indexed}"
        );
    }
}
