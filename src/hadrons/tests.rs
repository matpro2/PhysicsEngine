//! Known hadrons.

use super::{DEFAULT_MAX_CONSTITUENTS, FlavorCombination, HadronCategory, generate, hadron_quarks};
use crate::particles::{FlavorQuantumNumbers, Particle};

/// The only generated combination with these quarks and these antiquarks, given
/// by the letters of the quarks in the order u, d, s, c, b.
fn combination(quarks: &str, antiquarks: &str) -> FlavorCombination {
    let expected = [particles(quarks, false), particles(antiquarks, true)].concat();
    let generated = generate(DEFAULT_MAX_CONSTITUENTS).expect("default N");
    let found: Vec<_> = generated
        .combinations()
        .iter()
        .filter(|combination| combination.quark_content() == expected)
        .collect();
    assert_eq!(found.len(), 1, "quarks {quarks}, antiquarks {antiquarks}");
    found[0].clone()
}

fn particles(letters: &str, is_anti: bool) -> Vec<Particle> {
    letters
        .chars()
        .map(|letter| {
            hadron_quarks(is_anti)
                .into_iter()
                .find(|quark| quark.species().symbol == letter.to_string())
                .unwrap_or_else(|| panic!("not a quark of a hadron: {letter}"))
        })
        .collect()
}

#[test]
fn proton_and_antiproton() {
    let proton = combination("uud", "");
    assert_eq!(proton.electric_charge(), 1);
    assert_eq!(proton.baryon_number(), 1);
    assert_eq!(proton.constituent_count(), 3);
    assert_eq!(proton.category(), Some(HadronCategory::Baryon));
    let isospin_only = FlavorQuantumNumbers {
        isospin_3_halves: 1,
        ..FlavorQuantumNumbers::ZERO
    };
    assert_eq!(proton.flavor(), isospin_only);

    let antiproton = combination("", "uud");
    assert_eq!(antiproton.electric_charge(), -1);
    assert_eq!(antiproton.baryon_number(), -1);
    assert_eq!(antiproton.category(), Some(HadronCategory::Baryon));
    assert_eq!(antiproton.flavor(), isospin_only.conjugate());
}

#[test]
fn neutron() {
    let neutron = combination("udd", "");
    assert_eq!(neutron.electric_charge(), 0);
    assert_eq!(neutron.baryon_number(), 1);
    assert_eq!(neutron.flavor().isospin_3_halves, -1);
}

#[test]
fn k_plus() {
    let k_plus = combination("u", "s");
    assert_eq!(k_plus.electric_charge(), 1);
    assert_eq!(k_plus.baryon_number(), 0);
    assert_eq!(k_plus.flavor().strangeness, 1);
    assert_eq!(k_plus.flavor().isospin_3_halves, 1);
    assert_eq!(k_plus.category(), Some(HadronCategory::Meson));
}

#[test]
fn mesons_with_charm_or_bottomness() {
    let d_plus = combination("c", "d");
    assert_eq!(d_plus.electric_charge(), 1);
    assert_eq!(d_plus.flavor().charm, 1);
    let b_plus = combination("u", "b");
    assert_eq!(b_plus.electric_charge(), 1);
    assert_eq!(b_plus.flavor().bottomness, 1);
}

#[test]
fn exotic_contents_quoted_by_the_pdg() {
    // PDG 2026, 15.5: pentaquark of minimal content uudc and a charm antiquark.
    let pentaquark = combination("uudc", "c");
    assert_eq!(pentaquark.category(), Some(HadronCategory::Pentaquark));
    assert_eq!(pentaquark.electric_charge(), 1);
    assert_eq!(pentaquark.baryon_number(), 1);
    assert_eq!(pentaquark.flavor().charm, 0);

    // PDG 2026, section 8.1: Tcc(3875)⁺, with two charm quarks.
    let tetraquark = combination("cc", "ud");
    assert_eq!(tetraquark.category(), Some(HadronCategory::Tetraquark));
    assert_eq!(tetraquark.electric_charge(), 1);
    assert_eq!(tetraquark.flavor().charm, 2);
}

#[test]
fn category_follows_the_generated_content() {
    // Reservation of DESIGN.md, 6.2: these two have the same quantum numbers.
    let meson = combination("u", "d");
    let tetraquark = combination("uu", "ud");
    assert_eq!(meson.category(), Some(HadronCategory::Meson));
    assert_eq!(tetraquark.category(), Some(HadronCategory::Tetraquark));
    assert_eq!(meson.electric_charge(), tetraquark.electric_charge());
    assert_eq!(meson.baryon_number(), tetraquark.baryon_number());
    assert_eq!(meson.flavor(), tetraquark.flavor());
}
