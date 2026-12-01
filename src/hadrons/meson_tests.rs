use super::{
    DEFAULT_MAX_CONSTITUENTS, ExcitationError, ExcitationLimits, MesonComposition, MesonState,
    generate, meson_states,
};
use std::collections::BTreeSet;

/// J, P and C.
type Jpc = (u16, i8, i8);

fn states(l_max: u8, n_max: u8) -> Vec<MesonState> {
    let generated = generate(DEFAULT_MAX_CONSTITUENTS).expect("default N");
    meson_states(&generated, ExcitationLimits { l_max, n_max }).expect("below the cap")
}

fn jpc_set(states: &[MesonState]) -> BTreeSet<Jpc> {
    states
        .iter()
        .filter_map(|state| Some((state.j(), state.parity(), state.c_parity()?)))
        .collect()
}

fn jpc_of_wave(l: u16) -> BTreeSet<Jpc> {
    let mut states = states(3, 1);
    states.retain(|state| state.l() == l);
    jpc_set(&states)
}

/// Ground state with this s, for a composition given by its quark letters.
fn ground_state(quark: &str, antiquark: &str, s: u16) -> MesonState {
    let wanted = |state: &MesonState| match state.composition() {
        MesonComposition::Quarks {
            quark: q,
            antiquark: a,
        } => q.species().symbol == quark && a.species().symbol == antiquark,
        _ => false,
    };
    only_ground_state(wanted, s)
}

fn mixed_ground_state(composition: MesonComposition, s: u16) -> MesonState {
    only_ground_state(|state| state.composition() == composition, s)
}

fn only_ground_state(wanted: impl Fn(&MesonState) -> bool, s: u16) -> MesonState {
    let found: Vec<_> = states(0, 1)
        .into_iter()
        .filter(|state| state.s() == s && wanted(state))
        .collect();
    assert_eq!(found.len(), 1);
    found[0]
}

#[test]
fn s_p_and_d_waves() {
    // PDG 2026, Table 15.2.
    assert_eq!(jpc_of_wave(0), BTreeSet::from([(0, -1, 1), (1, -1, -1)]));
    assert_eq!(
        jpc_of_wave(1),
        BTreeSet::from([(1, 1, -1), (0, 1, 1), (1, 1, 1), (2, 1, 1)])
    );
    assert_eq!(
        jpc_of_wave(2),
        BTreeSet::from([(2, -1, 1), (1, -1, -1), (2, -1, -1), (3, -1, -1)])
    );
}

#[test]
fn forbidden_quantum_numbers_are_never_produced() {
    // PDG 2026, review 15, 15.3: 0−− and P = (−1)^J with CP = −1.
    let produced = jpc_set(&states(6, 1));
    let forbidden = |&(j, p, c): &Jpc| {
        let natural = p == if j % 2 == 0 { 1 } else { -1 };
        (j, p, c) == (0, -1, -1) || (natural && c * p == -1)
    };
    assert!(!produced.iter().any(forbidden));
    for exotic in [(0, -1, -1), (0, 1, -1), (1, -1, 1), (2, 1, -1), (3, -1, 1)] {
        assert!(forbidden(&exotic));
        assert!(!produced.contains(&exotic));
    }
    // Everything else is produced.
    for j in 0..=5 {
        for p in [-1, 1] {
            for c in [-1, 1] {
                let jpc = (j, p, c);
                assert_eq!(produced.contains(&jpc), !forbidden(&jpc), "{jpc:?}");
            }
        }
    }
}

#[test]
fn counts_of_the_design() {
    for (l_max, count) in [(0, 100), (1, 300), (2, 500)] {
        assert_eq!(states(l_max, 2).len(), count);
    }
    let default = ExcitationLimits::default();
    assert_eq!((default.l_max, default.n_max), (2, 2));
}

#[test]
fn every_state_is_unique() {
    let all = states(2, 2);
    for (index, state) in all.iter().enumerate() {
        assert!(!all[index + 1..].contains(state));
    }
}

#[test]
fn light_nonet() {
    // One multiplet: 1 ¹S₀. No charm or bottomness.
    let nonet: Vec<_> = states(0, 1)
        .into_iter()
        .filter(|state| state.s() == 0)
        .filter(|state| match state.composition() {
            MesonComposition::Quarks { quark, antiquark } => [quark, antiquark]
                .iter()
                .all(|particle| ["u", "d", "s"].contains(&particle.species().symbol)),
            _ => true,
        })
        .collect();
    assert_eq!(nonet.len(), 9);
    let with_isospin = |halves: u8| {
        nonet
            .iter()
            .filter(|state| state.composition().isospin_halves() == halves)
            .count()
    };
    // π⁺, π⁻, π⁰; four kaons; η and η′.
    assert_eq!(with_isospin(2), 3);
    assert_eq!(with_isospin(1), 4);
    assert_eq!(with_isospin(0), 2);
}

#[test]
fn unmixed_light_pairs_are_not_states() {
    for state in states(2, 2) {
        if let MesonComposition::Quarks { quark, antiquark } = state.composition() {
            let same = quark.species() == antiquark.species();
            let heavy = ["c", "b"].contains(&quark.species().symbol);
            assert!(!same || heavy);
        }
    }
}

#[test]
fn isospin() {
    for (quark, antiquark, halves) in [
        ("u", "d", 2),
        ("d", "u", 2),
        ("u", "s", 1),
        ("c", "d", 1),
        ("c", "s", 0),
        ("c", "c", 0),
        ("b", "b", 0),
    ] {
        let composition = ground_state(quark, antiquark, 0).composition();
        assert_eq!(composition.isospin_halves(), halves, "{quark}, {antiquark}");
    }
}

#[test]
fn c_parity_needs_a_quark_and_its_own_antiquark() {
    for (quark, antiquark) in [("u", "d"), ("u", "s"), ("c", "d"), ("u", "b"), ("b", "c")] {
        assert_eq!(ground_state(quark, antiquark, 0).c_parity(), None);
    }
    for composition in [
        MesonComposition::NeutralIsovector,
        MesonComposition::F,
        MesonComposition::FPrime,
    ] {
        assert_eq!(mixed_ground_state(composition, 0).c_parity(), Some(1));
        assert_eq!(mixed_ground_state(composition, 1).c_parity(), Some(-1));
    }
    assert_eq!(ground_state("c", "c", 0).c_parity(), Some(1));
    assert_eq!(ground_state("b", "b", 1).c_parity(), Some(-1));
}

#[test]
fn g_parity_of_known_mesons() {
    let neutral = MesonComposition::NeutralIsovector;
    // π: −, charged and neutral.
    assert_eq!(ground_state("u", "d", 0).g_parity(), Some(-1));
    assert_eq!(mixed_ground_state(neutral, 0).g_parity(), Some(-1));
    // ρ: +.
    assert_eq!(ground_state("d", "u", 1).g_parity(), Some(1));
    assert_eq!(mixed_ground_state(neutral, 1).g_parity(), Some(1));
    // η: +, ω: −, J/ψ: −.
    assert_eq!(
        mixed_ground_state(MesonComposition::F, 0).g_parity(),
        Some(1)
    );
    assert_eq!(
        mixed_ground_state(MesonComposition::F, 1).g_parity(),
        Some(-1)
    );
    assert_eq!(ground_state("c", "c", 1).g_parity(), Some(-1));
    // K, D and B have no G-parity, nor do Ds and Bc.
    for (quark, antiquark) in [("u", "s"), ("c", "d"), ("u", "b"), ("c", "s"), ("c", "b")] {
        assert_eq!(ground_state(quark, antiquark, 0).g_parity(), None);
    }
}

#[test]
fn unusable_limits_are_reported() {
    let generated = generate(2).expect("N = 2");
    let before = generated.clone();
    let result = |l_max, n_max| meson_states(&generated, ExcitationLimits { l_max, n_max });
    assert_eq!(result(2, 0), Err(ExcitationError::NoRadialLevel));
    assert_eq!(
        result(255, 255),
        Err(ExcitationError::TooManyCandidates {
            count: 25 * 255 * 1_022
        })
    );
    // A large ℓ alone stays below the cap.
    assert_eq!(result(255, 1).expect("below the cap").len(), 25 * 1_022);
    // The generated combinations are only read.
    assert_eq!(generated, before);
}
