use super::format::signed_fraction;
use super::{
    Mass, MassScheme, MassUnit, Particle, ParticleSpecies, ParticleType, SPECIES, Statistics,
    create_particle,
};
use std::collections::HashSet;

fn find(name: &str) -> &'static ParticleSpecies {
    SPECIES
        .iter()
        .find(|particle| particle.name == name)
        .unwrap_or_else(|| panic!("missing particle: {name}"))
}

/// The particle (not the antiparticle) of a species.
fn particle(name: &str) -> Particle {
    create_particle(find(name), false).expect("a particle can always be created")
}

fn of_type(particle_type: ParticleType) -> Vec<&'static ParticleSpecies> {
    SPECIES
        .iter()
        .filter(|p| p.particle_type == particle_type)
        .collect()
}

#[test]
fn particle_type_sizes() {
    assert_eq!(of_type(ParticleType::Quark).len(), 6);
    assert_eq!(of_type(ParticleType::Lepton).len(), 6);
    assert_eq!(of_type(ParticleType::GaugeBoson).len(), 4);
    assert_eq!(of_type(ParticleType::ScalarParticle).len(), 1);
}

#[test]
fn statistics_match_spin() {
    // Spin-statistics theorem: fermions have half-integer spin.
    for p in &SPECIES {
        let is_fermion = p.particle_type.statistics() == Statistics::Fermion;
        assert_eq!(is_fermion, p.spin_halves % 2 == 1, "{}", p.name);
    }
}

#[test]
fn symbols_are_the_expected_ones_and_unique() {
    let symbols: Vec<String> = SPECIES
        .iter()
        .map(|p| format!("{}{}", p.symbol, p.symbol_subscript.unwrap_or("")))
        .collect();
    let expected = [
        "u", "d", "c", "s", "t", "b", "e", "νe", "μ", "νμ", "τ", "ντ", "γ", "g", "Z", "W⁺", "H",
    ];
    assert_eq!(symbols, expected);
    assert_eq!(symbols.iter().collect::<HashSet<_>>().len(), 17);
}

#[test]
fn names_are_unique_and_filled() {
    let names: HashSet<_> = SPECIES.iter().map(|p| p.name).collect();
    assert_eq!(names.len(), 17);
    assert!(SPECIES.iter().all(|p| !p.name.is_empty()));
}

#[test]
fn electric_charges() {
    assert_eq!(find("Up quark").electric_charge_thirds, 2);
    assert_eq!(find("Down quark").electric_charge_thirds, -1);
    assert_eq!(find("Electron").electric_charge_thirds, -3);
    assert_eq!(find("Electron neutrino").electric_charge_thirds, 0);
    assert_eq!(find("W⁺ boson").electric_charge_thirds, 3);
    assert_eq!(find("Photon").electric_charge_thirds, 0);
}

#[test]
fn proton_and_neutron_charges_from_quarks() {
    let up = find("Up quark").electric_charge_thirds;
    let down = find("Down quark").electric_charge_thirds;
    assert_eq!(up + up + down, 3);
    assert_eq!(up + down + down, 0);
}

#[test]
fn quantum_numbers_match_particle_type() {
    for p in &SPECIES {
        let (spin, baryon, lepton) = match p.particle_type {
            ParticleType::Quark => (1, 1, 0),
            ParticleType::Lepton => (1, 0, 1),
            ParticleType::GaugeBoson => (2, 0, 0),
            ParticleType::ScalarParticle => (0, 0, 0),
        };
        assert_eq!(p.spin_halves, spin, "{}", p.name);
        assert_eq!(p.baryon_number_thirds, baryon, "{}", p.name);
        assert_eq!(p.lepton_number, lepton, "{}", p.name);

        match p.particle_type.statistics() {
            Statistics::Fermion => assert!((1..=3).contains(&p.generation), "{}", p.name),
            Statistics::Boson => assert_eq!(p.generation, 0, "{}", p.name),
        }
    }
}

#[test]
fn each_generation_is_two_weak_doublets() {
    for particle_type in [ParticleType::Quark, ParticleType::Lepton] {
        for generation in 1..=3 {
            let members: Vec<_> = of_type(particle_type)
                .into_iter()
                .filter(|p| p.generation == generation)
                .collect();
            assert_eq!(members.len(), 2);
            let t3_sum: Option<i8> = members.iter().map(|p| p.weak_isospin_t3_halves).sum();
            assert_eq!(t3_sum, Some(0));
        }
    }
}

#[test]
fn classification_labels() {
    assert_eq!(
        particle("Up quark").classification_label(),
        "Fermion · Quark"
    );
    assert_eq!(particle("Tau").classification_label(), "Fermion · Lepton");
    assert_eq!(
        particle("Photon").classification_label(),
        "Boson · Gauge boson"
    );
    assert_eq!(
        particle("Higgs boson").classification_label(),
        "Boson · Scalar particle"
    );
}

#[test]
fn masses_are_consistent() {
    for p in &SPECIES {
        match p.mass {
            Mass::Measured {
                value_ev,
                uncertainty_ev,
                scheme,
                ..
            } => {
                assert!(value_ev > uncertainty_ev && uncertainty_ev > 0.0);
                let is_quark = p.particle_type == ParticleType::Quark;
                assert_eq!(is_quark, scheme.is_some(), "{}", p.name);
            }
            Mass::UpperLimit { limit_ev, .. } => {
                assert_eq!(p.symbol, "ν");
                assert!(limit_ev > 0.0);
            }
            Mass::TheoreticalZero {
                experimental_limit_ev,
            } => {
                assert!(["Photon", "Gluon"].contains(&p.name));
                assert_eq!(p.name == "Photon", experimental_limit_ev.is_some());
            }
        }
    }
    let limits = SPECIES
        .iter()
        .filter(|p| matches!(p.mass, Mass::UpperLimit { .. }));
    assert_eq!(limits.count(), 3);
}

#[test]
fn quark_mass_schemes() {
    let scheme_of = |name| match find(name).mass {
        Mass::Measured { scheme, .. } => scheme,
        _ => None,
    };
    for name in ["Up quark", "Down quark", "Strange quark"] {
        assert_eq!(scheme_of(name), Some(MassScheme::MsBar2Gev));
    }
    assert_eq!(scheme_of("Charm quark"), Some(MassScheme::MsBarCharm));
    assert_eq!(scheme_of("Bottom quark"), Some(MassScheme::MsBarBottom));
    assert_eq!(scheme_of("Top quark"), Some(MassScheme::DirectMeasurement));
}

#[test]
fn fractions_are_readable() {
    assert_eq!(signed_fraction(2, 3), "+2/3");
    assert_eq!(signed_fraction(-1, 3), "−1/3");
    assert_eq!(signed_fraction(-3, 3), "−1");
    assert_eq!(signed_fraction(0, 3), "0");
    assert_eq!(particle("Up quark").electric_charge_label(), "+2/3 e");
    assert_eq!(particle("Electron").spin_label(), "1/2");
    assert_eq!(particle("Photon").spin_label(), "1");
    assert_eq!(particle("W⁺ boson").weak_isospin_t3_label(), "+1");
    assert_eq!(particle("Down quark").weak_isospin_t3_label(), "−1/2");
}

#[test]
fn mass_lines_match_published_digits() {
    let ms_bar = "MS-bar, μ = 2 GeV";
    let expected = [
        ("Up quark", "2.16 MeV/c²", "± 0.07 MeV/c², CL = 90%", ms_bar),
        (
            "Down quark",
            "4.70 MeV/c²",
            "± 0.07 MeV/c², CL = 90%",
            ms_bar,
        ),
        (
            "Charm quark",
            "1.2729 GeV/c²",
            "± 0.0045 GeV/c², CL = 90%",
            "m̄c(m̄c), MS-bar",
        ),
        (
            "Strange quark",
            "92.9 MeV/c²",
            "± 0.7 MeV/c², CL = 90%",
            ms_bar,
        ),
        (
            "Top quark",
            "172.60 GeV/c²",
            "± 0.27 GeV/c²",
            "direct measurements",
        ),
        (
            "Bottom quark",
            "4.186 GeV/c²",
            "± 0.006 GeV/c², CL = 90%",
            "m̄b(m̄b), MS-bar",
        ),
        (
            "Electron",
            "0.51099895069 MeV/c²",
            "± 0.00000000016 MeV/c²",
            "",
        ),
        ("Muon", "105.6583755 MeV/c²", "± 0.0000023 MeV/c²", ""),
        ("Tau", "1776.93 MeV/c²", "± 0.09 MeV/c²", ""),
        (
            "Electron neutrino",
            "",
            "ν̄e < 0.45 eV/c², CL = 90%",
            "assumption: CPT symmetry",
        ),
        ("Muon neutrino", "", "< 0.19 MeV/c², CL = 90%", ""),
        ("Tau neutrino", "", "< 18.2 MeV/c², CL = 95%", ""),
        (
            "Photon",
            "0 (theoretical)",
            "< 1×10⁻¹⁸ eV/c²",
            "experimental limit",
        ),
        ("Gluon", "0 (theoretical)", "", ""),
        ("Z boson", "91.1879 GeV/c²", "± 0.0020 GeV/c²", ""),
        ("W⁺ boson", "80.3625 GeV/c²", "± 0.0077 GeV/c²", ""),
        ("Higgs boson", "125.13 GeV/c²", "± 0.11 GeV/c²", ""),
    ];
    assert_eq!(expected.len(), SPECIES.len());
    for (name, first, second, third) in expected {
        assert_eq!(
            particle(name).mass_lines(),
            [first, second, third],
            "{name}"
        );
    }
}

#[test]
fn neutrino_mass_labels_are_the_pdg_ones() {
    assert_eq!(
        find("Electron neutrino").mass.label(),
        "ν̄ MASS (electron based)"
    );
    assert_eq!(find("Muon neutrino").mass.label(), "ν MASS (muon based)");
    assert_eq!(find("Tau neutrino").mass.label(), "ν MASS (tau based)");
    assert_eq!(find("Electron").mass.label(), "Mass");
}

#[test]
fn only_the_higgs_boson_has_no_t3_value() {
    for species in &SPECIES {
        let is_higgs = species.name == "Higgs boson";
        assert_eq!(
            is_higgs,
            species.weak_isospin_t3_halves.is_none(),
            "{}",
            species.name
        );
        assert_eq!(is_higgs, species.note.is_some(), "{}", species.name);
    }
    assert_eq!(particle("Higgs boson").weak_isospin_t3_label(), "—");
}

#[test]
fn rounded_masses() {
    let expected = [
        ("Up quark", "≈2.16 MeV/c²"),
        ("Down quark", "≈4.70 MeV/c²"),
        ("Charm quark", "≈1.273 GeV/c²"),
        ("Strange quark", "≈92.9 MeV/c²"),
        ("Top quark", "≈172.6 GeV/c²"),
        ("Bottom quark", "≈4.186 GeV/c²"),
        ("Electron", "≈0.5110 MeV/c²"),
        ("Electron neutrino", "<0.45 eV/c²"),
        ("Muon", "≈105.7 MeV/c²"),
        ("Muon neutrino", "<0.19 MeV/c²"),
        ("Tau", "≈1777 MeV/c²"),
        ("Tau neutrino", "<18.2 MeV/c²"),
        ("Photon", "0"),
        ("Gluon", "0"),
        ("Z boson", "≈91.19 GeV/c²"),
        ("W⁺ boson", "≈80.36 GeV/c²"),
        ("Higgs boson", "≈125.1 GeV/c²"),
    ];
    assert_eq!(expected.len(), SPECIES.len());
    for (name, label) in expected {
        assert_eq!(find(name).mass.rounded_label(), label, "{name}");
    }
}

#[test]
fn rounding_that_gains_a_digit_keeps_four_significant_digits() {
    let mass = Mass::Measured {
        value_ev: 9.99996e6,
        uncertainty_ev: 1.0,
        confidence_level_percent: None,
        unit: MassUnit::Mev,
        decimals: 5,
        scheme: None,
    };
    assert_eq!(mass.rounded_label(), "≈10.00 MeV/c²");
}
