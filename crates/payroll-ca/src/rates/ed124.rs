//! T4127 124th edition, effective 2027-01-01.
//!
//! Source values (transcribed as Rust literals; the CSV files are not committed):
//! - `rtsncmtrshldcnstnt-01-27e.csv` (Table 8.1: A, R/V, K/KP), sha256
//!   8949b7926ed40e4020ee260902704ddd02919708334c7041d9017b42b35b785b
//! - `thrrtsmnts-01-27e.csv` (Table 8.2: basic amounts, CEA, S2, V1 surtax), sha256
//!   59ee92534d7a1bf70db1887eb55d7ad0563b50783a522507029e9902dd70b1c2
//! - `cpp-qpp-ttl-01-27e.csv` (Table 8.3), sha256
//!   47748084b566d1c2e480569505033f49e6f40c612da9d6af870c7efd49646248
//! - `cpp-qpp-br-01-27e.csv` (Table 8.4), sha256
//!   22c556fce62c1c78a08d691cae0d4572bb1a6d560b59d0e8a218653593a885dc
//! - `cpp-qpp-addntl-01-27e.csv` (Table 8.5), sha256
//!   0116d36d0bbe0f3071759ab1e0528e7bceccfcada6b340bda22f0cbe7d9e3458
//! - `cpp-qpp-scnd-addntl-01-27e.csv` (Table 8.6), sha256
//!   cde7c03f18146d3cbe2c48f75f0e01a25e85e418e2cd57188ab13cbeb16b6dc1
//! - `ei-01-27e.csv` (Table 8.7), sha256
//!   4aecd1e414c92868ba33ee63ed62e990f7a9b8579cd4d06480005703020b64f2
//! - `qpip-01-27e.csv` (Table 8.8), sha256
//!   440074c131230335c3a6963c4494fc57d9030eaf201e6c610f9b344d3b3df34c
//! - `t4127-01-27e.pdf` (the January 2027 text, full Option 1 formulas), sha256
//!   8eedff2b13103e4986a65006aff9964c9aadc388ae7814152e60cbcff04a273b
//!
//! The Option 1 formulas are those of the January 2026 text with the 2027 values. What
//! changed besides the indexed amounts ("What's new for January 1, 2027?"):
//! - CPP base rate 4.95% → 4.75% (total 5.75%); the K2 ratio is now 0.0475/0.0575.
//! - British Columbia: indexation paused at 2026 levels for 2027 to 2030; the lowest rate
//!   is the full-year 5.60% (6.14% in July 2026 was a prorated rate).
//! - Newfoundland and Labrador: BPA 15,495.
//! - Prince Edward Island: top rate is the full-year 20% (21% in July 2026 was prorated).
//! - Index rates (Table 8.2): BC paused, so `None`.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal::dec;

use super::{
    Bracket, CppRates, EiRates, Jurisdiction, OhpBand, PhaseOut, QpipRates, QuebecRates, RateSet,
    Reduction, Supplemental, Surtax,
};
use crate::Province;

fn br(threshold: Decimal, rate: Decimal, constant: Decimal) -> Bracket {
    Bracket {
        threshold,
        rate,
        constant,
    }
}

fn jur(brackets: Vec<Bracket>, basic_amount: Decimal, index_rate: Option<Decimal>) -> Jurisdiction {
    Jurisdiction {
        brackets,
        basic_amount,
        index_rate,
        cea: None,
        reduction: Reduction::None,
        surtax: None,
        supplemental: None,
    }
}

/// Build the 124th edition rate set.
pub fn rate_set() -> RateSet {
    // Federal: Table 8.1 row "Federal" (A, R, K); BPAF maximum 16,879 (Chapter 2;
    // Table 8.9 claim code 1) and CEA 1,540 (Table 8.2).
    // Index rate 0.026: Table 8.2, t4127-124.txt line 1537.
    let mut federal = jur(
        vec![
            br(dec!(0), dec!(0.14), dec!(0)),
            br(dec!(60044), dec!(0.205), dec!(3903)),
            br(dec!(120088), dec!(0.26), dec!(10508)),
            br(dec!(186157), dec!(0.29), dec!(16092)),
            br(dec!(265203), dec!(0.33), dec!(26701)),
        ],
        dec!(16879),
        Some(dec!(0.026)),
    );
    federal.cea = Some(dec!(1540));

    let mut provinces = Vec::new();

    // Alberta: K5P = ((K1P + K2P) − 4,993.92) × 0.25 (Step 5, Alberta).
    // Index rate 0.020 (footnote *: the lower of the CPI and 2.0%): Table 8.2,
    // t4127-124.txt line 1538.
    let mut ab = jur(
        vec![
            br(dec!(0), dec!(0.08), dec!(0)),
            br(dec!(62424), dec!(0.10), dec!(1248)),
            br(dec!(157344), dec!(0.12), dec!(4395)),
            br(dec!(188813), dec!(0.13), dec!(6283)),
            br(dec!(251750), dec!(0.14), dec!(8801)),
            br(dec!(377625), dec!(0.15), dec!(12577)),
        ],
        dec!(23225),
        Some(dec!(0.020)),
    );
    ab.supplemental = Some(Supplemental {
        threshold: dec!(4993.92),
        rate: dec!(0.25),
    });
    provinces.push((Province::AB, ab));

    // British Columbia: S (Step 5, British Columbia): 690, phased out from 25,570 at 3.56%
    // to 44,952; S2 690 in Table 8.2.
    // Index rate None ("–"; indexation paused 2027 to 2030, line 198): Table 8.2,
    // t4127-124.txt line 1539.
    let mut bc = jur(
        vec![
            br(dec!(0), dec!(0.056), dec!(0)),
            br(dec!(50363), dec!(0.077), dec!(1058)),
            br(dec!(100728), dec!(0.105), dec!(3878)),
            br(dec!(115648), dec!(0.1229), dec!(5948)),
            br(dec!(140430), dec!(0.147), dec!(9332)),
            br(dec!(190405), dec!(0.168), dec!(13331)),
            br(dec!(265545), dec!(0.205), dec!(23156)),
        ],
        dec!(13216),
        None,
    );
    bc.reduction = Reduction::BritishColumbia {
        s2: dec!(690),
        phase_start: dec!(25570),
        phase_end: dec!(44952),
        phase_rate: dec!(0.0356),
    };
    provinces.push((Province::BC, bc));

    // Manitoba: not indexed; BPAMB maximum 15,780 (Chapter 2).
    // Index rate None ("–"): Table 8.2, t4127-124.txt line 1540.
    provinces.push((
        Province::MB,
        jur(
            vec![
                br(dec!(0), dec!(0.108), dec!(0)),
                br(dec!(47000), dec!(0.1275), dec!(917)),
                br(dec!(100000), dec!(0.174), dec!(5567)),
            ],
            dec!(15780),
            None,
        ),
    ));

    // Index rate 0.026: Table 8.2, t4127-124.txt line 1541.
    provinces.push((
        Province::NB,
        jur(
            vec![
                br(dec!(0), dec!(0.094), dec!(0)),
                br(dec!(53693), dec!(0.14), dec!(2470)),
                br(dec!(107388), dec!(0.16), dec!(4618)),
                br(dec!(198902), dec!(0.195), dec!(11579)),
            ],
            dec!(14019),
            Some(dec!(0.026)),
        ),
    ));

    // Index rate 0.033: Table 8.2, t4127-124.txt line 1542.
    provinces.push((
        Province::NL,
        jur(
            vec![
                br(dec!(0), dec!(0.087), dec!(0)),
                br(dec!(46152), dec!(0.145), dec!(2677)),
                br(dec!(92303), dec!(0.158), dec!(3877)),
                br(dec!(164792), dec!(0.178), dec!(7173)),
                br(dec!(230710), dec!(0.198), dec!(11787)),
                br(dec!(294734), dec!(0.208), dec!(14734)),
                br(dec!(589469), dec!(0.213), dec!(17681)),
                br(dec!(1178938), dec!(0.218), dec!(23576)),
            ],
            dec!(15495),
            Some(dec!(0.033)),
        ),
    ));

    // Index rate 0.035: Table 8.2, t4127-124.txt line 1543.
    provinces.push((
        Province::NS,
        jur(
            vec![
                br(dec!(0), dec!(0.0879), dec!(0)),
                br(dec!(32080), dec!(0.1495), dec!(1976)),
                br(dec!(64160), dec!(0.1667), dec!(3080)),
                br(dec!(100827), dec!(0.175), dec!(3917)),
                br(dec!(162624), dec!(0.21), dec!(9608)),
            ],
            dec!(12350),
            Some(dec!(0.035)),
        ),
    ));

    // Index rate 0.026: Table 8.2, t4127-124.txt line 1544.
    provinces.push((
        Province::NT,
        jur(
            vec![
                br(dec!(0), dec!(0.059), dec!(0)),
                br(dec!(54381), dec!(0.086), dec!(1468)),
                br(dec!(108765), dec!(0.122), dec!(5384)),
                br(dec!(176827), dec!(0.1405), dec!(8655)),
            ],
            dec!(18672),
            Some(dec!(0.026)),
        ),
    ));

    // Index rate 0.026: Table 8.2, t4127-124.txt line 1545.
    provinces.push((
        Province::NU,
        jur(
            vec![
                br(dec!(0), dec!(0.04), dec!(0)),
                br(dec!(57252), dec!(0.07), dec!(1718)),
                br(dec!(114503), dec!(0.09), dec!(4008)),
                br(dec!(186156), dec!(0.115), dec!(8662)),
            ],
            dec!(20170),
            Some(dec!(0.026)),
        ),
    ));

    // Ontario: surtax V1 (Table 8.2, T4 to V1 5,940 / 7,603; rates 0.20 / 0.36) and the
    // tax reduction S with S2 = 306 (Table 8.2). OHP bands V2 are in `ohp` below.
    // Index rate 0.021: Table 8.2, t4127-124.txt line 1547.
    let mut on = jur(
        vec![
            br(dec!(0), dec!(0.0505), dec!(0)),
            br(dec!(55023), dec!(0.0915), dec!(2256)),
            br(dec!(110049), dec!(0.1116), dec!(4468)),
            br(dec!(150000), dec!(0.1216), dec!(5968)),
            br(dec!(220000), dec!(0.1316), dec!(8168)),
        ],
        dec!(13261),
        Some(dec!(0.021)),
    );
    on.surtax = Some(Surtax {
        first_threshold: dec!(5940),
        first_rate: dec!(0.20),
        second_threshold: dec!(7603),
        second_rate: dec!(0.36),
    });
    on.reduction = Reduction::Ontario { s2: dec!(306) };
    provinces.push((Province::ON, on));

    // Prince Edward Island: not indexed; top bracket 20% from 200,000.
    // Index rate None ("–"): Table 8.2, t4127-124.txt line 1549.
    provinces.push((
        Province::PE,
        jur(
            vec![
                br(dec!(0), dec!(0.095), dec!(0)),
                br(dec!(33928), dec!(0.1347), dec!(1347)),
                br(dec!(65820), dec!(0.166), dec!(3407)),
                br(dec!(106890), dec!(0.1762), dec!(4497)),
                br(dec!(142520), dec!(0.19), dec!(6464)),
                br(dec!(200000), dec!(0.20), dec!(8464)),
            ],
            dec!(15000),
            None,
        ),
    ));

    // Index rate 0.026 (footnote **: the basic amount also rises by $500, outside the
    // worksheet): Table 8.2, t4127-124.txt line 1551.
    provinces.push((
        Province::SK,
        jur(
            vec![
                br(dec!(0), dec!(0.105), dec!(0)),
                br(dec!(55950), dec!(0.125), dec!(1119)),
                br(dec!(159856), dec!(0.145), dec!(4316)),
            ],
            dec!(21411),
            Some(dec!(0.026)),
        ),
    ));

    // Yukon: BPAYT mirrors the federal BPAF (Chapter 2); K4P uses the CEA (Step 5, Yukon).
    // Index rate 0.026: Table 8.2, t4127-124.txt line 1552.
    let mut yt = jur(
        vec![
            br(dec!(0), dec!(0.064), dec!(0)),
            br(dec!(60044), dec!(0.09), dec!(1561)),
            br(dec!(120088), dec!(0.109), dec!(3843)),
            br(dec!(186157), dec!(0.128), dec!(7380)),
            br(dec!(500000), dec!(0.15), dec!(18380)),
        ],
        dec!(16879),
        Some(dec!(0.026)),
    );
    yt.cea = Some(dec!(1540));
    provinces.push((Province::YT, yt));

    RateSet {
        edition: 124,
        effective: NaiveDate::from_ymd_opt(2027, 1, 1).expect("valid date"),
        valid_until: NaiveDate::from_ymd_opt(2027, 12, 31).expect("valid date"),
        federal,
        provinces,
        // Tables 8.3 to 8.6.
        cpp: CppRates {
            ympe: dec!(76700),
            yampe: dec!(87400),
            basic_exemption: dec!(3500),
            base_rate: dec!(0.0475),
            total_rate: dec!(0.0575),
            max_base: dec!(3477.00),
            max_total: dec!(4209.00),
            second_rate: dec!(0.04),
            max_second: dec!(428),
        },
        // Table 8.7.
        ei: EiRates {
            max_insurable: dec!(70800),
            rate: dec!(0.0164),
            max_employee: dec!(1161.12),
            employer_multiplier: dec!(1.4),
        },
        // QPP: Tables 8.3 to 8.6, row "QPP (QC)".
        qpp: CppRates {
            ympe: dec!(76700),
            yampe: dec!(87400),
            basic_exemption: dec!(3500),
            base_rate: dec!(0.053),
            total_rate: dec!(0.063),
            max_base: dec!(3879.60),
            max_total: dec!(4611.60),
            second_rate: dec!(0.04),
            max_second: dec!(428),
        },
        // Table 8.7, row "QC".
        ei_quebec: EiRates {
            max_insurable: dec!(70800),
            rate: dec!(0.0129),
            max_employee: dec!(913.32),
            employer_multiplier: dec!(1.4),
        },
        // Table 8.8.
        qpip: QpipRates {
            max_insurable: dec!(106000),
            rate: dec!(0.0043),
            employer_rate: dec!(0.00602),
            max_employee: dec!(455.80),
            max_employer: dec!(638.12),
        },
        // Table 8.2, row "QC", column "Abatement".
        quebec_abatement: dec!(0.165),
        // TP-1015.F-V (2027-01) section 2.1.1, line numbers of its `pdftotext -layout` text.
        quebec: Some(QuebecRates {
            // Step 2, the T and K table (lines 463 to 466).
            brackets: vec![
                br(dec!(0), dec!(0.14), dec!(0)),
                br(dec!(56055), dec!(0.19), dec!(2802)),
                br(dec!(112105), dec!(0.24), dec!(8408)),
                br(dec!(136410), dec!(0.2575), dec!(10795)),
            ],
            // Step 2, variable E1 (line 501).
            basic_amount: dec!(19549),
            // Step 1, variable H (line 391).
            worker_deduction_rate: dec!(0.06),
            worker_deduction_max: dec!(1495),
            // Step 2, Y (line 457).
            credit_rate: dec!(0.14),
        }),
        // Step 5, Ontario (V2): unchanged from 2026.
        ohp: vec![
            OhpBand {
                lower: dec!(20000),
                upper: Some(dec!(36000)),
                base: dec!(0),
                rate: dec!(0.06),
                cap: dec!(300),
            },
            OhpBand {
                lower: dec!(36000),
                upper: Some(dec!(48000)),
                base: dec!(300),
                rate: dec!(0.06),
                cap: dec!(450),
            },
            OhpBand {
                lower: dec!(48000),
                upper: Some(dec!(72000)),
                base: dec!(450),
                rate: dec!(0.25),
                cap: dec!(600),
            },
            OhpBand {
                lower: dec!(72000),
                upper: Some(dec!(200000)),
                base: dec!(600),
                rate: dec!(0.25),
                cap: dec!(750),
            },
            OhpBand {
                lower: dec!(200000),
                upper: None,
                base: dec!(750),
                rate: dec!(0.25),
                cap: dec!(900),
            },
        ],
        // Chapter 2: BPAF (16,879 to 15,214 between 186,157 and 265,203) and BPAMB.
        bpaf: PhaseOut {
            max: dec!(16879),
            min: dec!(15214),
            start: dec!(186157),
            end: dec!(265203),
        },
        bpamb: PhaseOut {
            max: dec!(15780),
            min: dec!(0),
            start: dec!(200000),
            end: dec!(400000),
        },
    }
}
