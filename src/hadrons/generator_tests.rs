use super::{
    DEFAULT_MAX_CONSTITUENTS, FlavorCombination, GenerationError, HadronCategory, MAX_COMBINATIONS,
    contains_color_singlet, generate, hadron_quarks,
};
use crate::particles::{ColorRepresentation, Particle};
use std::collections::BTreeSet;

fn combinations(max_constituents: u8) -> Vec<FlavorCombination> {
    generate(max_constituents)
        .expect("N is below the cap")
        .combinations()
        .to_vec()
}

/// Occurrences of each quark, then of each antiquark.
fn occurrences(content: &[Particle]) -> Vec<usize> {
    [false, true]
        .into_iter()
        .flat_map(hadron_quarks)
        .map(|quark| content.iter().filter(|other| **other == quark).count())
        .collect()
}

#[test]
fn counts_by_number_of_constituents() {
    let all = combinations(7);
    for (constituents, count) in [(2, 25), (3, 70), (4, 225), (5, 700), (6, 1_645), (7, 3_780)] {
        let actual = all
            .iter()
            .filter(|combination| combination.constituent_count() == constituents)
            .count();
        assert_eq!(actual, count, "{constituents} constituents");
    }
}

#[test]
fn cumulative_counts() {
    for (n, count) in [(2, 25), (3, 95), (4, 320), (5, 1_020), (6, 2_665)] {
        assert_eq!(combinations(n).len(), count, "N = {n}");
    }
    let default = generate(DEFAULT_MAX_CONSTITUENTS).expect("default N");
    assert_eq!(default.max_constituents(), 5);
    assert_eq!(default.combinations().len(), 1_020);
}

#[test]
fn counts_by_category() {
    let all = combinations(6);
    let expected = [
        (Some(HadronCategory::Meson), 2, 25),
        (Some(HadronCategory::Baryon), 3, 70),
        (Some(HadronCategory::Tetraquark), 4, 225),
        (Some(HadronCategory::Pentaquark), 5, 700),
        (None, 6, 1_645),
    ];
    for (category, constituents, count) in expected {
        let found: Vec<_> = all.iter().filter(|c| c.category() == category).collect();
        assert_eq!(found.len(), count, "{category:?}");
        assert!(found.iter().all(|c| c.constituent_count() == constituents));
    }
}

#[test]
fn counts_by_baryon_number() {
    let all = combinations(5);
    let count = |number: i8| all.iter().filter(|c| c.baryon_number() == number).count();
    assert_eq!(count(0), 25 + 225);
    assert_eq!(count(1), 35 + 350);
    assert_eq!(count(-1), 35 + 350);
}

#[test]
fn no_duplicate_and_every_conjugate_is_present() {
    let all = combinations(6);
    let unique: BTreeSet<_> = all.iter().map(|c| occurrences(c.quark_content())).collect();
    assert_eq!(unique.len(), all.len());
    for content in &unique {
        let (quarks, antiquarks) = content.split_at(5);
        assert!(unique.contains(&[antiquarks, quarks].concat()));
    }
}

#[test]
fn gell_mann_nishijima_formula_holds_for_every_combination() {
    for combination in combinations(7) {
        assert!(combination.satisfies_gell_mann_nishijima());
    }
}

#[test]
fn every_combination_is_a_color_singlet() {
    for combination in combinations(7) {
        let content = combination.quark_content();
        let of_color = |color| {
            content
                .iter()
                .filter(|quark| quark.color() == color)
                .count() as u8
        };
        let quarks = of_color(ColorRepresentation::Fundamental);
        let antiquarks = of_color(ColorRepresentation::ConjugateFundamental);
        // Nothing but quarks and antiquarks.
        assert_eq!(usize::from(quarks + antiquarks), content.len());
        assert!(contains_color_singlet(quarks, antiquarks));
    }
}

#[test]
fn products_without_singlet_are_refused() {
    for (quarks, antiquarks) in [
        (0, 0),
        (1, 0),
        (0, 1),
        (2, 0),
        (2, 1),
        (4, 0),
        (3, 1),
        (5, 0),
    ] {
        assert!(!contains_color_singlet(quarks, antiquarks));
    }
}

#[test]
fn color_product_agrees_with_the_divisibility_rule() {
    // DESIGN.md, 6.2: here the rule is checked against the actual product.
    for quarks in 0..=9_u8 {
        for antiquarks in 0..=9_u8 {
            let divisible = quarks.abs_diff(antiquarks).is_multiple_of(3);
            let expected = divisible && quarks + antiquarks > 0;
            assert_eq!(contains_color_singlet(quarks, antiquarks), expected);
        }
    }
}

#[test]
fn the_top_quark_is_excluded() {
    for is_anti in [false, true] {
        let symbols: Vec<_> = hadron_quarks(is_anti)
            .iter()
            .map(|quark| quark.species().symbol)
            .collect();
        assert_eq!(symbols, ["u", "d", "s", "c", "b"]);
    }
    for combination in combinations(6) {
        assert_eq!(combination.flavor().topness, 0);
        let mut content = combination.quark_content().iter();
        assert!(content.all(|quark| quark.species().symbol != "t"));
    }
}

#[test]
fn unusable_values_of_n_are_reported() {
    for max_constituents in [0, 1] {
        assert_eq!(
            generate(max_constituents),
            Err(GenerationError::TooFewConstituents { max_constituents })
        );
    }
    // N = 11 is the last one below the cap.
    let largest = combinations(11).len();
    assert_eq!(largest, 117_711);
    assert!(largest as u64 <= MAX_COMBINATIONS);
    for max_constituents in [12, 255] {
        assert_eq!(
            generate(max_constituents),
            Err(GenerationError::TooManyCombinations { max_constituents })
        );
    }
}
