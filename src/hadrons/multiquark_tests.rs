//! General properties, and comparison with the mesons and baryons.

use super::multiquarks::groups;
use super::quark_classes::IsospinGroup;
use super::{
    ExcitationError, ExcitationLimits, FlavorCombination, MesonComposition, MultiquarkGroup,
    MultiquarkState, baryon_states, generate, meson_states, multiquark_states,
};
use std::collections::BTreeMap;

/// I, L, J (halves), P, G and C of a state.
type Labels = (u8, u8, u8, i8, Option<i8>, Option<i8>);
type Counts = BTreeMap<Labels, u64>;

fn labels(state: &MultiquarkState) -> Labels {
    (
        state.isospin_halves(),
        state.l(),
        state.j_halves(),
        state.parity(),
        state.g_parity(),
        state.c_parity(),
    )
}

fn counts(group: &MultiquarkGroup) -> Counts {
    group
        .states()
        .iter()
        .map(|state| (labels(state), state.multiplicity()))
        .collect()
}

/// Groups with exactly this number of constituents, up to L = 1.
fn groups_of(constituents: u8) -> Vec<MultiquarkGroup> {
    let generated = generate(constituents).expect("below the cap");
    let of_size = generated
        .combinations()
        .iter()
        .filter(|c| c.constituent_count() == usize::from(constituents));
    groups(of_size, 1).expect("below the cap")
}

fn all_groups() -> Vec<MultiquarkGroup> {
    multiquark_states(&generate(5).expect("N = 5"), 1).expect("below the cap")
}

fn find_group(combinations: &[FlavorCombination], group: IsospinGroup) -> bool {
    combinations
        .iter()
        .any(|combination| IsospinGroup::of(combination) == group)
}

#[test]
fn the_method_gives_the_meson_states() {
    let generated = generate(2).expect("N = 2");
    let limits = ExcitationLimits { l_max: 1, n_max: 1 };
    let mesons = meson_states(&generated, limits).expect("below the cap");
    let groups = groups_of(2);
    let mut total = 0;
    for group in &groups {
        let first = group.combinations()[0].quark_content();
        let is_light_unflavored = first[0].species() == first[1].species()
            && first[0].species().symbol != "c"
            && first[0].species().symbol != "b";
        let is_strange_pair = is_light_unflavored && first[0].species().symbol == "s";

        let mut expected = Counts::new();
        for meson in &mesons {
            let belongs = match meson.composition() {
                MesonComposition::Quarks { quark, antiquark } => {
                    !is_light_unflavored
                        && group
                            .combinations()
                            .iter()
                            .any(|c| c.quark_content() == [quark, antiquark])
                }
                // f and f′ are two I = 0 states: one per group, before mixing.
                MesonComposition::NeutralIsovector | MesonComposition::F => {
                    is_light_unflavored && !is_strange_pair
                }
                MesonComposition::FPrime => is_strange_pair,
            };
            if belongs {
                let key = (
                    meson.composition().isospin_halves(),
                    meson.l() as u8,
                    2 * meson.j() as u8,
                    meson.parity(),
                    meson.g_parity(),
                    meson.c_parity(),
                );
                *expected.entry(key).or_default() += 1;
                total += 1;
            }
        }
        assert_eq!(counts(group), expected, "{:?}", group.group());
    }
    // Every meson state was compared.
    assert_eq!(total, mesons.len());
}

#[test]
fn the_method_gives_the_baryon_states() {
    let generated = generate(3).expect("N = 3");
    let baryons = baryon_states(&generated, 1).expect("supported band");
    let groups = groups_of(3);
    let mut total = 0;
    for group in &groups {
        // Without antiquarks, I₃ fixes the content.
        assert_eq!(group.combinations().len(), 1);
        let mut expected = Counts::new();
        let content = group.combinations()[0].quark_content();
        for baryon in baryons.iter().filter(|b| b.quarks() == content) {
            let key = (
                baryon.isospin_halves(),
                baryon.l(),
                baryon.j_halves(),
                baryon.parity(),
                None,
                None,
            );
            *expected.entry(key).or_default() += u64::from(baryon.multiplicity());
            total += 1;
        }
        assert_eq!(counts(group), expected, "{:?}", group.group());
    }
    assert_eq!(total, baryons.len());
}

#[test]
fn every_combination_is_in_one_group() {
    let groups = all_groups();
    let combinations: usize = groups.iter().map(|g| g.combinations().len()).sum();
    assert_eq!(combinations, 225 + 700);
    for group in &groups {
        assert!(find_group(group.combinations(), group.group()));
        assert!(!group.states().is_empty());
    }
}

#[test]
fn parity_of_the_s_and_p_waves() {
    for group in all_groups() {
        // Four quarks and one antiquark, or the opposite: one or four antiquarks.
        let antiquarks = group.group().antiquarks.total();
        let s_wave = if antiquarks == 1 { -1 } else { 1 };
        for state in group.states() {
            let expected = if state.l() == 0 { s_wave } else { -s_wave };
            assert_eq!(state.parity(), expected);
        }
    }
}

#[test]
fn c_and_g_parity_only_when_defined() {
    for group in all_groups() {
        let key = group.group();
        let is_self_conjugate = key.quarks == key.antiquarks;
        for state in group.states() {
            assert_eq!(state.g_parity().is_some(), is_self_conjugate);
            let has_c = is_self_conjugate && key.i3_halves == 0;
            assert_eq!(state.c_parity().is_some(), has_c);
        }
    }
}

#[test]
fn isospin_is_compatible_with_i3() {
    for group in all_groups() {
        let i3 = group.group().i3_halves.unsigned_abs();
        let nonstrange = group.group().quarks.nonstrange + group.group().antiquarks.nonstrange;
        for state in group.states() {
            assert!(i3 <= state.isospin_halves());
            assert!(state.isospin_halves() <= nonstrange);
            assert_eq!(i3 % 2, state.isospin_halves() % 2);
        }
    }
}

#[test]
fn members_of_a_multiplet_have_the_same_states() {
    // Same classes and different I₃: each I appears identically where it can.
    let groups = all_groups();
    for a in &groups {
        for b in &groups {
            let same_classes = a.group().quarks == b.group().quarks
                && a.group().antiquarks == b.group().antiquarks;
            if !same_classes {
                continue;
            }
            let smallest = a.group().i3_halves.abs().max(b.group().i3_halves.abs());
            let common = |group: &MultiquarkGroup| -> Vec<_> {
                group
                    .states()
                    .iter()
                    .filter(|s| s.isospin_halves() >= smallest.unsigned_abs())
                    .map(|s| {
                        (
                            s.isospin_halves(),
                            s.l(),
                            s.j_halves(),
                            s.g_parity(),
                            s.multiplicity(),
                        )
                    })
                    .collect()
            };
            assert_eq!(common(a), common(b));
        }
    }
}

#[test]
fn antiparticles_have_the_conjugate_states() {
    let groups = all_groups();
    for group in &groups {
        let key = group.group();
        let conjugate = groups
            .iter()
            .find(|other| {
                let other = other.group();
                other.quarks == key.antiquarks
                    && other.antiquarks == key.quarks
                    && other.i3_halves == -key.i3_halves
            })
            .expect("conjugate group");
        let constituents = key.quarks.total() + key.antiquarks.total();
        let parity_sign = if constituents % 2 == 0 { 1 } else { -1 };
        assert_eq!(group.states().len(), conjugate.states().len());
        for (state, other) in group.states().iter().zip(conjugate.states()) {
            assert_eq!(state.isospin_halves(), other.isospin_halves());
            assert_eq!((state.l(), state.j_halves()), (other.l(), other.j_halves()));
            assert_eq!(state.multiplicity(), other.multiplicity());
            assert_eq!(state.g_parity(), other.g_parity());
            assert_eq!(state.parity(), parity_sign * other.parity());
        }
    }
}

#[test]
fn unsupported_limits_are_reported() {
    let generated = generate(4).expect("N = 4");
    let before = generated.clone();
    assert_eq!(
        multiquark_states(&generated, 2),
        Err(ExcitationError::UnsupportedMultiquarkL { l_max: 2 })
    );
    assert!(multiquark_states(&generated, 1).is_ok());
    // The generated combinations are only read.
    assert_eq!(generated, before);
    let without_multiquarks = generate(3).expect("N = 3");
    assert_eq!(multiquark_states(&without_multiquarks, 1), Ok(Vec::new()));
}
