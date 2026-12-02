//! Contents computed by hand or quoted by the PDG, and counts.

use super::tests::particles;
use super::{
    HadronCategory, MultiquarkGroup, MultiquarkState, StateMinimalContent, generate,
    multiquark_states,
};

/// Group that contains this content, given as in `tests::combination`.
fn group(quarks: &str, antiquarks: &str) -> MultiquarkGroup {
    let content = [particles(quarks, false), particles(antiquarks, true)].concat();
    let n = content.len() as u8;
    let generated = generate(n).expect("below the cap");
    multiquark_states(&generated, 1)
        .expect("below the cap")
        .into_iter()
        .find(|group| {
            let mut combinations = group.combinations().iter();
            combinations.any(|c| c.quark_content() == content)
        })
        .unwrap_or_else(|| panic!("no group: {quarks}, {antiquarks}"))
}

/// (J in halves, P, C, multiplicity) of the S-wave states of this isospin.
fn s_wave(group: &MultiquarkGroup, isospin_halves: u8) -> Vec<(u8, i8, Option<i8>, u64)> {
    let mut states: Vec<_> = group
        .states()
        .iter()
        .filter(|s| s.l() == 0 && s.isospin_halves() == isospin_halves)
        .map(|s| (s.j_halves(), s.parity(), s.c_parity(), s.multiplicity()))
        .collect();
    states.sort();
    states
}

#[test]
fn doubly_charmed_tetraquark() {
    // Content of Tcc(3875)⁺ (review 15, 15.4.1). By hand, cc is 3̄ with spin 1 or
    // 6 with spin 0; the two antiquarks have the conjugate color, with (S, I) =
    // (0, 0), (1, 1) for 3 and (0, 1), (1, 0) for 6̄.
    let group = group("cc", "ud");
    assert_eq!(s_wave(&group, 0), [(2, 1, None, 2)]);
    let isovector = [(0, 1, None, 2), (2, 1, None, 1), (4, 1, None, 1)];
    assert_eq!(s_wave(&group, 2), isovector);
}

#[test]
fn fully_charmed_tetraquark() {
    // 0++ twice, 1+− and 2++. Tccc̄c̄(6900): 0+(2++) in its listing.
    let expected = [(0, 1, Some(1), 2), (2, 1, Some(-1), 1), (4, 1, Some(1), 1)];
    assert_eq!(s_wave(&group("cc", "cc"), 0), expected);
}

#[test]
fn hidden_charm_tetraquark() {
    // Tcc̄1(3900): 1+(1+−) in its listing. The neutral member is in this group.
    let expected = [
        (0, 1, Some(1), 4),
        (2, 1, Some(-1), 4),
        (2, 1, Some(1), 2),
        (4, 1, Some(1), 2),
    ];
    let neutral = group("uc", "uc");
    assert_eq!(s_wave(&neutral, 2), expected);
    assert_eq!(s_wave(&neutral, 0), expected);
    let contents: Vec<_> = neutral
        .combinations()
        .iter()
        .map(|c| c.quark_content()[0].species().symbol)
        .collect();
    assert_eq!(contents, ["u", "d"]);

    // Charged member: no C, but G = +1 for the 1+− neutral partner.
    let charged = group("uc", "dc");
    let g_plus = |s: &&MultiquarkState| s.l() == 0 && s.j_halves() == 2 && s.g_parity() == Some(1);
    let state = charged.states().iter().find(g_plus).expect("1+(1+)");
    assert_eq!(state.c_parity(), None);
    assert_eq!((state.isospin_halves(), state.multiplicity()), (2, 4));
}

#[test]
fn hidden_charm_pentaquark() {
    // By hand: 1 ⊗ 1 and 8 ⊗ 8 couplings of uud and cc̄, I = 1/2.
    let expected = [(1, -1, None, 5), (3, -1, None, 4), (5, -1, None, 1)];
    assert_eq!(s_wave(&group("uudc", "c"), 1), expected);
    // Pcc̄s(4338)⁰: 0(1/2−) in its listing.
    let strange = s_wave(&group("udsc", "c"), 0);
    assert!(strange.iter().any(|&(j, p, _, _)| (j, p) == (1, -1)));
    // P = + for the antiparticle.
    let anti = s_wave(&group("c", "uudc"), 1);
    assert!(anti.iter().all(|&(_, p, _, _)| p == 1));
}

#[test]
fn quantum_numbers_forbidden_for_mesons_are_allowed() {
    let states = group("uc", "uc");
    for (j_halves, c_parity) in [(0, -1), (2, 1)] {
        // 0−− and 1−+.
        assert!(
            states
                .states()
                .iter()
                .any(|s| (s.l(), s.j_halves(), s.parity()) == (1, j_halves, -1)
                    && s.c_parity() == Some(c_parity))
        );
    }
}

#[test]
fn three_contents_mix_through_isospin() {
    let light = group("ud", "ud");
    assert_eq!(light.combinations().len(), 3);
    let isospins: Vec<_> = light.states().iter().map(|s| s.isospin_halves()).collect();
    for isospin in [0, 2, 4] {
        assert!(isospins.contains(&isospin));
    }
    // Only I = 2 for uu and two d antiquarks.
    let doubly_charged = group("uu", "dd");
    assert!(
        doubly_charged
            .states()
            .iter()
            .all(|s| s.isospin_halves() == 4)
    );
}

/// Category of the states of each isospin.
fn category(group: &MultiquarkGroup, isospin_halves: u8) -> Option<HadronCategory> {
    let state = group
        .states()
        .iter()
        .find(|s| s.isospin_halves() == isospin_halves)
        .expect("isospin present");
    state.category()
}

#[test]
fn minimal_content_depends_on_isospin() {
    let hidden_charm = group("uc", "uc");
    assert_eq!(category(&hidden_charm, 0), Some(HadronCategory::Meson));
    assert_eq!(category(&hidden_charm, 2), Some(HadronCategory::Tetraquark));

    let light = group("ud", "ud");
    assert_eq!(category(&light, 0), Some(HadronCategory::Meson));
    assert_eq!(category(&light, 2), Some(HadronCategory::Meson));
    assert_eq!(category(&light, 4), Some(HadronCategory::Tetraquark));
    assert!(light.states().iter().all(|s| {
        let is_unflavored = s.minimal_content() == StateMinimalContent::LightUnflavored;
        is_unflavored == (s.isospin_halves() < 4)
    }));

    // With one more pair: I = 1/2 and 3/2 reduce to three quarks, not I = 5/2.
    let five = group("uudd", "d");
    assert_eq!(category(&five, 1), Some(HadronCategory::Baryon));
    assert_eq!(category(&five, 3), Some(HadronCategory::Baryon));
    let exotic = group("uuuu", "d");
    assert_eq!(category(&exotic, 5), Some(HadronCategory::Pentaquark));

    assert_eq!(
        category(&group("uudc", "c"), 1),
        Some(HadronCategory::Pentaquark)
    );
    // A pair ss̄ is always removed, a pair cc̄ never.
    assert_eq!(category(&group("us", "ss"), 1), Some(HadronCategory::Meson));
    assert_eq!(
        category(&group("cc", "cc"), 0),
        Some(HadronCategory::Tetraquark)
    );
}

#[test]
fn six_constituents() {
    let generated = generate(6).expect("N = 6");
    let groups = multiquark_states(&generated, 1).expect("below the cap");
    let of_six = groups
        .iter()
        .filter(|g| g.combinations()[0].constituent_count() == 6);
    let count: usize = of_six.map(|g| g.states().len()).sum();
    assert_eq!(count, 17_392);
    // Same method, no category when the minimal content has 6 quarks.
    let dibaryon = group("uuuddd", "");
    assert!(dibaryon.states().iter().all(|s| s.category().is_none()));
    // Deuteron quantum numbers, I = 0 and J^P = 1+, are allowed.
    assert!(
        s_wave(&dibaryon, 0)
            .iter()
            .any(|&(j, p, _, _)| (j, p) == (2, 1))
    );
    // Identical quarks: one S-wave state with J = 0 for cccccc.
    assert_eq!(s_wave(&group("cccccc", ""), 0), [(0, 1, None, 1)]);
}

#[test]
fn counts_of_the_design() {
    // Constituents, L, candidates, states with their multiplicities, and number
    // of states with their 2J+1 projections (DESIGN.md, 6.7). The last one is
    // computed independently, for 10 flavor-spin states of a quark:
    // - qq is 3̄ (55 symmetric states) or 6 (45 antisymmetric ones): 55² + 45²;
    // - qqqq of color 3 has the symmetry [3, 1]: 1485 states, times 10 for the
    //   antiquark, times 2 with the antiparticles;
    // - with one excited constituent, 2 × 100 × (55 + 45) or 2 × 10 × (220 + 330)
    //   × 10 plus the excited antiquark, minus the center of mass, times 3 (L = 1).
    let expected = [
        (4, 0, 717, 1_900, 55 * 55 + 45 * 45),
        (4, 1, 1_047, 13_100, 3 * (20_000 - 5_050)),
        (5, 0, 2_340, 9_000, 2 * 1_485 * 10),
        (5, 1, 3_224, 85_000, 3 * 2 * (220 + 330) * 10 * 10),
    ];
    let groups = multiquark_states(&generate(5).expect("N = 5"), 1).expect("below the cap");
    assert_eq!(groups.len(), 200 + 630);
    for (constituents, l, candidates, with_multiplicity, projections) in expected {
        let states: Vec<_> = groups
            .iter()
            .filter(|g| g.combinations()[0].constituent_count() == constituents)
            .flat_map(MultiquarkGroup::states)
            .filter(|s| s.l() == l)
            .collect();
        assert_eq!(states.len(), candidates);
        let total: u64 = states.iter().map(|s| s.multiplicity()).sum();
        assert_eq!(total, with_multiplicity);
        let dimension: u64 = states
            .iter()
            .map(|s| s.multiplicity() * u64::from(s.j_halves() + 1))
            .sum();
        assert_eq!(dimension, projections, "{constituents}, L = {l}");
    }
}
