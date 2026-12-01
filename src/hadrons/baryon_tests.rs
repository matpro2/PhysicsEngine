use super::{
    BaryonState, DEFAULT_MAX_CONSTITUENTS, ExcitationError, FlavorMultiplet, MAX_BAND,
    Su6Multiplet, baryon_states, generate,
};
use crate::particles::Particle;

fn states(max_band: u8) -> Vec<BaryonState> {
    let generated = generate(DEFAULT_MAX_CONSTITUENTS).expect("default N");
    baryon_states(&generated, max_band).expect("supported band")
}

fn content(state: &BaryonState) -> String {
    state.quarks().map(|quark| quark.species().symbol).concat()
}

/// Baryon states of this content in this band only.
fn baryons_of(letters: &str, band: u8) -> Vec<BaryonState> {
    let mut found = states(band);
    found.retain(|s| !s.is_antibaryon() && s.band() == band && content(s) == letters);
    found
}

/// Number of states, internal multiplicity included.
fn total<'a>(states: impl IntoIterator<Item = &'a BaryonState>) -> u32 {
    let multiplicities = states.into_iter().map(|s| u32::from(s.multiplicity()));
    multiplicities.sum()
}

fn total_of_j(states: &[BaryonState], j_halves: u8) -> u32 {
    total(states.iter().filter(|s| s.j_halves() == j_halves))
}

fn is_light_content(state: &BaryonState) -> bool {
    content(state).chars().all(|letter| "uds".contains(letter))
}

fn is_heavy(quark: &Particle) -> bool {
    ["c", "b"].contains(&quark.species().symbol)
}

#[test]
fn ground_state_of_each_kind_of_content() {
    // Content, number of J = 1/2 states, number of J = 3/2 states.
    for (letters, half, three_halves) in [
        ("uud", 1, 1),
        ("udd", 1, 1),
        ("uuu", 0, 1),
        ("ddd", 0, 1),
        ("sss", 0, 1),
        ("uds", 2, 1),
        // PDG 2026, 15.5.2: "two dsc and two usc spin-1/2 states".
        ("usc", 2, 1),
        ("dsc", 2, 1),
        ("ucb", 2, 1),
        ("ucc", 1, 1),
        ("ccc", 0, 1),
    ] {
        let ground = baryons_of(letters, 0);
        assert_eq!(total_of_j(&ground, 1), half, "{letters}");
        assert_eq!(total_of_j(&ground, 3), three_halves, "{letters}");
        assert_eq!(total(&ground), half + three_halves, "{letters}");
    }
}

#[test]
fn ground_state_of_uds() {
    let labels: Vec<_> = baryons_of("uds", 0)
        .iter()
        .map(|s| (s.j_halves(), s.isospin_halves(), s.flavor_multiplet()))
        .collect();
    assert_eq!(
        labels,
        [
            (1, 2, Some(FlavorMultiplet::Octet)),
            (1, 0, Some(FlavorMultiplet::Octet)),
            (3, 2, Some(FlavorMultiplet::Decuplet)),
        ]
    );
    // The flavor singlet appears with N = 1 only: J = 1/2 and 3/2, as Λ(1405)
    // and Λ(1520) in Table 15.6.
    let singlets: Vec<_> = baryons_of("uds", 1)
        .into_iter()
        .filter(|s| s.flavor_multiplet() == Some(FlavorMultiplet::Singlet))
        .map(|s| (s.j_halves(), s.isospin_halves(), s.parity()))
        .collect();
    assert_eq!(singlets, [(1, 0, -1), (3, 0, -1)]);
}

#[test]
fn ground_state_octet_and_decuplet() {
    let mut ground = states(0);
    ground.retain(|s| !s.is_antibaryon() && is_light_content(s));
    let of_multiplet = |multiplet, j_halves| {
        let found = ground.iter().filter(|s| {
            s.flavor_multiplet() == Some(multiplet) && s.j_halves() == j_halves && s.parity() == 1
        });
        total(found)
    };
    assert_eq!(of_multiplet(FlavorMultiplet::Octet, 1), 8);
    assert_eq!(of_multiplet(FlavorMultiplet::Decuplet, 3), 10);
    assert_eq!(total(&ground), 18);
    assert!(
        ground
            .iter()
            .all(|s| s.su6_multiplet() == Some(Su6Multiplet::M56))
    );
}

#[test]
fn su6_multiplets_have_their_dimension() {
    // PDG 2026, Eq. 15.29: sum of (2S+1) over the flavor states.
    for (band, l, su6) in [
        (0, 0, Su6Multiplet::M56),
        (1, 1, Su6Multiplet::M70),
        (2, 0, Su6Multiplet::M56),
        (2, 0, Su6Multiplet::M70),
        (2, 2, Su6Multiplet::M56),
        (2, 2, Su6Multiplet::M70),
        (2, 1, Su6Multiplet::M20),
    ] {
        let members: Vec<_> = states(MAX_BAND)
            .into_iter()
            .filter(|s| !s.is_antibaryon() && s.su6_multiplet() == Some(su6))
            .filter(|s| s.band() == band && s.l() == l)
            .collect();
        // One J is enough to count each (flavor, S) once: the largest one.
        let dimension: u32 = members
            .iter()
            .filter(|s| s.j_halves() == 2 * l + s.spin_halves())
            .map(|s| u32::from(s.multiplicity()) * u32::from(s.spin_halves() + 1))
            .sum();
        assert_eq!(dimension, u32::from(su6.dimension()), "N = {band}, L = {l}");

        // Number of states of each (flavor multiplet, S).
        let count = |multiplet, spin_halves| {
            total(members.iter().filter(|s| {
                s.flavor_multiplet() == Some(multiplet)
                    && s.spin_halves() == spin_halves
                    && s.j_halves() == 2 * l + spin_halves
            }))
        };
        let expected = match su6 {
            Su6Multiplet::M56 => [(0, 10), (8, 0), (0, 0)],
            Su6Multiplet::M70 => [(10, 0), (8, 8), (1, 0)],
            Su6Multiplet::M20 => [(0, 0), (8, 0), (0, 1)],
        };
        let multiplets = [
            FlavorMultiplet::Decuplet,
            FlavorMultiplet::Octet,
            FlavorMultiplet::Singlet,
        ];
        for (multiplet, (half, three_halves)) in multiplets.into_iter().zip(expected) {
            assert_eq!(count(multiplet, 1), half, "{multiplet:?}");
            assert_eq!(count(multiplet, 3), three_halves, "{multiplet:?}");
        }
    }
}

#[test]
fn first_excited_band_of_nucleon_and_delta() {
    // PDG 2026, Table 15.6, (70, 1−).
    let j_of = |isospin_halves, spin_halves| -> Vec<u8> {
        baryons_of("uud", 1)
            .iter()
            .filter(|s| s.isospin_halves() == isospin_halves && s.spin_halves() == spin_halves)
            .map(BaryonState::j_halves)
            .collect()
    };
    assert_eq!(j_of(1, 1), [1, 3]);
    assert_eq!(j_of(1, 3), [1, 3, 5]);
    assert_eq!(j_of(3, 1), [1, 3]);
    assert!(j_of(3, 3).is_empty());
    // uuu: only Δ, with S = 1/2.
    assert!(baryons_of("uuu", 1).iter().all(|s| s.spin_halves() == 1));
}

#[test]
fn one_heavy_quark() {
    let excited = baryons_of("udc", 1);
    for (multiplet, isospin_halves) in [
        (FlavorMultiplet::Sextet, 2),
        (FlavorMultiplet::TripletBar, 0),
    ] {
        let of_multiplet: Vec<_> = excited
            .iter()
            .copied()
            .filter(|s| s.flavor_multiplet() == Some(multiplet))
            .collect();
        assert!(
            of_multiplet
                .iter()
                .all(|s| s.isospin_halves() == isospin_halves)
        );
        assert_eq!(total(&of_multiplet), 7);
    }
    // Ground state: the sextet has J = 1/2 and 3/2, the antitriplet J = 1/2.
    let ground: Vec<_> = baryons_of("usb", 0)
        .iter()
        .map(|s| (s.flavor_multiplet(), s.j_halves()))
        .collect();
    assert_eq!(
        ground,
        [
            (Some(FlavorMultiplet::Sextet), 1),
            (Some(FlavorMultiplet::TripletBar), 1),
            (Some(FlavorMultiplet::Sextet), 3),
        ]
    );
}

#[test]
fn labels_follow_the_number_of_heavy_quarks() {
    for state in states(MAX_BAND) {
        let heavy = state.quarks().iter().filter(|q| is_heavy(q)).count();
        assert_eq!(state.su6_multiplet().is_some(), heavy == 0);
        assert_eq!(state.flavor_multiplet().is_some(), heavy <= 1);
        if heavy == 0 {
            assert_eq!(state.multiplicity(), 1);
        }
    }
    // Without another label, the two J = 1/2 states of ucb are merged.
    let ground = baryons_of("ucb", 0);
    assert_eq!(ground.len(), 2);
    assert_eq!(ground[0].multiplicity(), 2);
}

#[test]
fn isospin_is_compatible_with_i3() {
    for state in states(MAX_BAND) {
        let i3: i8 = state
            .quarks()
            .iter()
            .filter_map(Particle::flavor)
            .map(|flavor| flavor.isospin_3_halves)
            .sum();
        assert!(i3.unsigned_abs() <= state.isospin_halves());
        assert_eq!(i3.unsigned_abs() % 2, state.isospin_halves() % 2);
    }
}

#[test]
fn parity() {
    for state in states(MAX_BAND) {
        let l_sign = if state.l() % 2 == 0 { 1 } else { -1 };
        let sign = if state.is_antibaryon() { -1 } else { 1 };
        // Two quanta coupled to L = 1: (20, 1+).
        let is_exception = state.band() == 2 && state.l() == 1;
        let expected = if is_exception { 1 } else { l_sign };
        assert_eq!(state.parity(), sign * expected);
    }
}

#[test]
fn antibaryons_have_the_conjugate_states() {
    let all = states(MAX_BAND);
    let antibaryons: Vec<_> = all.iter().filter(|s| s.is_antibaryon()).collect();
    let baryons: Vec<_> = all.iter().filter(|s| !s.is_antibaryon()).collect();
    assert_eq!(antibaryons.len(), baryons.len());
    for anti in antibaryons {
        let matching: Vec<_> = baryons
            .iter()
            .filter(|b| {
                content(b) == content(anti)
                    && b.isospin_halves() == anti.isospin_halves()
                    && b.band() == anti.band()
                    && b.l() == anti.l()
                    && b.spin_halves() == anti.spin_halves()
                    && b.j_halves() == anti.j_halves()
                    && b.su6_multiplet() == anti.su6_multiplet()
                    && b.multiplicity() == anti.multiplicity()
                    && b.flavor_multiplet()
                        == anti.flavor_multiplet().map(FlavorMultiplet::conjugate)
            })
            .collect();
        assert_eq!(matching.len(), 1);
        assert_eq!(matching[0].parity(), -anti.parity());
        for (quark, antiquark) in matching[0].quarks().iter().zip(anti.quarks()) {
            let conjugate = quark.flavor().map(|flavor| flavor.conjugate());
            assert_eq!(antiquark.flavor(), conjugate);
        }
    }
}

#[test]
fn counts_by_band() {
    // With the multiplicities, antibaryons included (DESIGN.md, 6.7).
    let all = states(MAX_BAND);
    for (band, count, merged) in [(0, 150, 144), (1, 580, 422), (2, 1_720, 1_046)] {
        let of_band: Vec<_> = all.iter().filter(|s| s.band() == band).collect();
        assert_eq!(total(of_band.iter().copied()), count);
        assert_eq!(of_band.len(), merged);
    }
    assert_eq!(total(&all), 2_450);
    // Symmetric states of 3 objects among 5 flavors × 2 spins: C(12, 3).
    let ground = all
        .iter()
        .filter(|s| !s.is_antibaryon() && s.band() == 0)
        .map(|s| u32::from(s.multiplicity()) * u32::from(s.j_halves() + 1));
    assert_eq!(ground.sum::<u32>(), 220);
}

#[test]
fn unsupported_bands_are_reported() {
    let generated = generate(3).expect("N = 3");
    let before = generated.clone();
    assert_eq!(
        baryon_states(&generated, 3),
        Err(ExcitationError::UnsupportedBand { max_band: 3 })
    );
    assert!(baryon_states(&generated, 2).is_ok());
    // The generated combinations are only read.
    assert_eq!(generated, before);
    let without_baryons = generate(2).expect("N = 2");
    assert_eq!(baryon_states(&without_baryons, 2), Ok(Vec::new()));
}
