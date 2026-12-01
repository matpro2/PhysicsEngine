use super::tests::{combination_up_to, particles};
use super::{FlavorCombination, HadronCategory, MinimalContent, generate};

fn combination(quarks: &str, antiquarks: &str) -> FlavorCombination {
    combination_up_to(6, quarks, antiquarks)
}

fn assert_minimal(generated: (&str, &str), minimal: (&str, &str), category: HadronCategory) {
    let combination = combination(generated.0, generated.1);
    let expected = [particles(minimal.0, false), particles(minimal.1, true)].concat();
    assert_eq!(
        combination.minimal_content(),
        MinimalContent::Quarks(expected),
        "{generated:?}"
    );
    assert_eq!(combination.category(), Some(category), "{generated:?}");
}

#[test]
fn light_pairs_are_removed() {
    assert_minimal(("u", "d"), ("u", "d"), HadronCategory::Meson);
    assert_minimal(("uud", ""), ("uud", ""), HadronCategory::Baryon);
    assert_minimal(("uu", "ud"), ("u", "d"), HadronCategory::Meson);
    assert_minimal(("uuds", "s"), ("uud", ""), HadronCategory::Baryon);
    assert_minimal(("uc", "uc"), ("c", "c"), HadronCategory::Meson);
    // No pair of the same flavor: nothing is removed.
    assert_minimal(("uu", "dd"), ("uu", "dd"), HadronCategory::Tetraquark);
    assert_minimal(("cc", "ud"), ("cc", "ud"), HadronCategory::Tetraquark);
}

#[test]
fn hidden_heavy_pairs_are_kept() {
    assert_minimal(("uudc", "c"), ("uudc", "c"), HadronCategory::Pentaquark);
    assert_minimal(("cc", "cc"), ("cc", "cc"), HadronCategory::Tetraquark);
    assert_minimal(("b", "b"), ("b", "b"), HadronCategory::Meson);
}

#[test]
fn a_meson_keeps_one_light_pair() {
    for (quarks, antiquarks) in [("u", "u"), ("s", "s"), ("ud", "ud"), ("uds", "uds")] {
        let combination = combination(quarks, antiquarks);
        assert_eq!(
            combination.minimal_content(),
            MinimalContent::LightUnflavored
        );
        assert_eq!(combination.category(), Some(HadronCategory::Meson));
    }
}

#[test]
fn no_category_from_six_minimal_constituents() {
    assert_eq!(combination("uuuuuu", "").category(), None);
    assert_eq!(combination("udscbb", "").category(), None);
    // Six constituents, but a smaller minimal content.
    assert_eq!(
        combination("uuu", "uud").category(),
        Some(HadronCategory::Meson)
    );
}

#[test]
fn counts_by_category() {
    // By hand. 4 constituents: 153 pairs of pairs without a common light flavor,
    // the 72 others are mesons. 5 constituents, per sign: 2 × 70 with a heavy
    // lone (anti)quark and 3 × 35 with a light one are pentaquarks.
    let generated = generate(5).expect("N = 5");
    let count = |constituents: usize, category| {
        generated
            .combinations()
            .iter()
            .filter(|c| c.constituent_count() == constituents && c.category() == Some(category))
            .count()
    };
    assert_eq!(count(2, HadronCategory::Meson), 25);
    assert_eq!(count(3, HadronCategory::Baryon), 70);
    assert_eq!(count(4, HadronCategory::Tetraquark), 153);
    assert_eq!(count(4, HadronCategory::Meson), 72);
    assert_eq!(count(5, HadronCategory::Pentaquark), 490);
    assert_eq!(count(5, HadronCategory::Baryon), 210);
}

#[test]
fn minimal_content_keeps_the_quantum_numbers() {
    for combination in generate(6).expect("N = 6").combinations() {
        let MinimalContent::Quarks(particles) = combination.minimal_content() else {
            assert_eq!(combination.electric_charge(), 0);
            assert_eq!(combination.baryon_number(), 0);
            continue;
        };
        let smaller = FlavorCombination::new(particles);
        assert_eq!(smaller.electric_charge(), combination.electric_charge());
        assert_eq!(smaller.baryon_number(), combination.baryon_number());
        assert_eq!(smaller.flavor(), combination.flavor());
        assert_eq!(smaller.category(), combination.category());
    }
}
