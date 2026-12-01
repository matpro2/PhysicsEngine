use super::{
    ChargeConjugation, Particle, ParticleError, ParticleFilter, SPECIES, Statistics, all_particles,
    create_particle,
};
use std::collections::HashSet;

fn named(name: &str) -> Particle {
    all_particles()
        .into_iter()
        .find(|particle| particle.name() == name)
        .unwrap_or_else(|| panic!("missing particle: {name}"))
}

fn full_symbol(particle: &Particle) -> String {
    particle.symbol_of(particle.is_anti())
}

fn filtered(filter: ParticleFilter) -> Vec<Particle> {
    all_particles()
        .into_iter()
        .filter(|particle| filter.accepts(particle))
        .collect()
}

#[test]
fn there_are_30_particles_and_antiparticles() {
    assert_eq!(SPECIES.len(), 17);
    assert_eq!(all_particles().len(), 30);
}

#[test]
fn each_antiparticle_follows_its_particle() {
    let particles = all_particles();
    assert!(!particles[0].is_anti());
    for pair in particles.windows(2) {
        if pair[1].is_anti() {
            assert!(!pair[0].is_anti());
            assert_eq!(pair[0].species(), pair[1].species());
        }
    }
}

#[test]
fn additive_quantum_numbers_are_opposite() {
    let pairs = all_particles();
    let antiparticles: Vec<_> = pairs.iter().filter(|p| p.is_anti()).collect();
    assert_eq!(antiparticles.len(), 13);
    for anti in antiparticles {
        let matter = create_particle(anti.species(), false).expect("always valid");
        let name = anti.name();
        assert_eq!(
            anti.electric_charge_thirds(),
            -matter.electric_charge_thirds(),
            "{name}"
        );
        assert_eq!(
            anti.baryon_number_thirds(),
            -matter.baryon_number_thirds(),
            "{name}"
        );
        assert_eq!(anti.lepton_number(), -matter.lepton_number(), "{name}");
        assert_eq!(
            anti.weak_isospin_t3_halves(),
            matter.weak_isospin_t3_halves().map(|value| -value),
            "{name}"
        );
    }
}

#[test]
fn known_antiparticle_values() {
    let positron = named("Positron");
    assert_eq!(positron.electric_charge_thirds(), 3);
    assert_eq!(positron.lepton_number(), -1);
    assert_eq!(positron.weak_isospin_t3_halves(), Some(1));

    let anti_up = named("Up antiquark");
    assert_eq!(anti_up.electric_charge_thirds(), -2);
    assert_eq!(anti_up.baryon_number_thirds(), -1);

    let w_minus = named("W⁻ boson");
    assert_eq!(w_minus.electric_charge_thirds(), -3);
    assert_eq!(w_minus.weak_isospin_t3_halves(), Some(-2));
}

#[test]
fn antiproton_charge_from_antiquarks() {
    let up = named("Up antiquark").electric_charge_thirds();
    let down = named("Down antiquark").electric_charge_thirds();
    assert_eq!(up + up + down, -3);
}

#[test]
fn mass_and_spin_are_identical() {
    for anti in all_particles().iter().filter(|p| p.is_anti()) {
        let matter = create_particle(anti.species(), false).expect("always valid");
        assert_eq!(anti.species().mass, matter.species().mass);
        assert_eq!(anti.spin_halves(), matter.spin_halves());
        // Neutrino text differs: the CPT assumption depends on the state.
        if anti.species().symbol != "ν" {
            assert_eq!(anti.mass_lines(), matter.mass_lines(), "{}", anti.name());
        }
    }
}

#[test]
fn self_conjugate_species_have_no_antiparticle() {
    for name in ["Photon", "Gluon", "Z boson", "Higgs boson"] {
        let species = named(name).species();
        assert_eq!(
            create_particle(species, true),
            Err(ParticleError::SelfConjugateSpecies),
            "{name}"
        );
        assert!(create_particle(species, false).is_ok());
    }
}

#[test]
fn charge_conjugation_of_each_species() {
    for species in &SPECIES {
        let label = species.charge_conjugation.label();
        let expected = match species.name {
            "Photon" | "Gluon" | "Z boson" | "Higgs boson" => "self-conjugate",
            "Electron neutrino" | "Muon neutrino" | "Tau neutrino" => "unknown (Dirac or Majorana)",
            _ => "distinct antiparticle",
        };
        assert_eq!(label, expected, "{}", species.name);
    }
}

#[test]
fn names_and_symbols_are_unique() {
    let particles = all_particles();
    let names: HashSet<_> = particles.iter().map(Particle::name).collect();
    let symbols: HashSet<_> = particles.iter().map(full_symbol).collect();
    assert_eq!(names.len(), 30);
    assert_eq!(symbols.len(), 30);
}

#[test]
fn antiparticle_names_and_symbols() {
    let expected = [
        ("Up antiquark", "u\u{304}"),
        ("Down antiquark", "d\u{304}"),
        ("Charm antiquark", "c\u{304}"),
        ("Strange antiquark", "s\u{304}"),
        ("Top antiquark", "t\u{304}"),
        ("Bottom antiquark", "b\u{304}"),
        ("Positron", "e⁺"),
        ("Electron antineutrino", "ν\u{304}e"),
        ("Antimuon", "μ⁺"),
        ("Muon antineutrino", "ν\u{304}μ"),
        ("Antitau", "τ⁺"),
        ("Tau antineutrino", "ν\u{304}τ"),
        ("W⁻ boson", "W⁻"),
    ];
    let actual: Vec<_> = all_particles()
        .iter()
        .filter(|p| p.is_anti())
        .map(|p| (p.name(), full_symbol(p)))
        .collect();
    assert_eq!(actual.len(), expected.len());
    for ((name, symbol), (expected_name, expected_symbol)) in actual.iter().zip(expected) {
        assert_eq!(*name, expected_name);
        assert_eq!(symbol, expected_symbol);
    }
}

#[test]
fn filters() {
    assert_eq!(ParticleFilter::default(), ParticleFilter::All);
    assert_eq!(filtered(ParticleFilter::All).len(), 30);

    let particles = filtered(ParticleFilter::Particles);
    assert_eq!(particles.len(), 17);
    assert!(particles.iter().all(|p| !p.is_anti()));

    let antiparticles = filtered(ParticleFilter::Antiparticles);
    assert_eq!(antiparticles.len(), 17);
    assert_eq!(antiparticles.iter().filter(|p| p.is_anti()).count(), 13);

    for name in ["Photon", "Gluon", "Z boson", "Higgs boson"] {
        assert!(particles.iter().any(|p| p.name() == name));
        assert!(antiparticles.iter().any(|p| p.name() == name));
    }
}

#[test]
fn unknown_species_are_the_three_neutrinos() {
    let unknown: Vec<_> = SPECIES
        .iter()
        .filter(|s| matches!(s.charge_conjugation, ChargeConjugation::Unknown(_)))
        .map(|s| s.name)
        .collect();
    assert_eq!(
        unknown,
        ["Electron neutrino", "Muon neutrino", "Tau neutrino"]
    );
}

#[test]
fn chirality_depends_on_the_state() {
    for particle in all_particles() {
        let statistics = particle.species().particle_type.statistics();
        let expected = match (statistics, particle.is_anti()) {
            (Statistics::Boson, _) => "",
            (Statistics::Fermion, false) => "(left-handed chirality)",
            (Statistics::Fermion, true) => "(right-handed chirality)",
        };
        assert_eq!(particle.chirality_label(), expected, "{}", particle.name());
    }
}

#[test]
fn cpt_assumption_is_shown_on_the_state_that_was_not_measured() {
    let cpt = "assumption: CPT symmetry";
    let cases = [
        ("Electron neutrino", "ν\u{304}e < 0.45 eV/c², CL = 90%", cpt),
        ("Electron antineutrino", "< 0.45 eV/c², CL = 90%", ""),
        ("Muon neutrino", "< 0.19 MeV/c², CL = 90%", ""),
        ("Muon antineutrino", "νμ < 0.19 MeV/c², CL = 90%", cpt),
        ("Tau neutrino", "< 18.2 MeV/c², CL = 95%", ""),
        ("Tau antineutrino", "ντ < 18.2 MeV/c², CL = 95%", cpt),
    ];
    for (name, limit, hypothesis) in cases {
        assert_eq!(named(name).mass_lines(), ["", limit, hypothesis], "{name}");
    }
}

#[test]
fn self_conjugate_species_have_no_additive_quantum_number() {
    for species in &SPECIES {
        if species.charge_conjugation == ChargeConjugation::SelfConjugate {
            assert_eq!(species.electric_charge_thirds, 0, "{}", species.name);
            assert_eq!(species.baryon_number_thirds, 0, "{}", species.name);
            assert_eq!(species.lepton_number, 0, "{}", species.name);
            assert_eq!(
                species.weak_isospin_t3_halves.unwrap_or(0),
                0,
                "{}",
                species.name
            );
        }
    }
}
