use super::{
    ColorRepresentation, FlavorQuantumNumbers, Mass, Particle, ParticleType, SPECIES, all_particles,
};

fn named(name: &str) -> Particle {
    all_particles()
        .into_iter()
        .find(|particle| particle.name() == name)
        .unwrap_or_else(|| panic!("missing particle: {name}"))
}

fn flavor_of(name: &str) -> FlavorQuantumNumbers {
    named(name)
        .flavor()
        .unwrap_or_else(|| panic!("no flavor quantum numbers: {name}"))
}

/// Sums one flavor quantum number over the constituents of a hadron.
fn sum(names: &[&str], number: impl Fn(FlavorQuantumNumbers) -> i8) -> i8 {
    names.iter().map(|name| number(flavor_of(name))).sum()
}

fn quarks_and_antiquarks() -> Vec<Particle> {
    all_particles()
        .into_iter()
        .filter(|particle| particle.species().particle_type == ParticleType::Quark)
        .collect()
}

#[test]
fn flavor_table_matches_the_pdg() {
    // I₃ in halves, strangeness, charm, bottomness, topness (PDG 2026, Table 15.1).
    let expected = [
        ("Down quark", [-1, 0, 0, 0, 0]),
        ("Up quark", [1, 0, 0, 0, 0]),
        ("Strange quark", [0, -1, 0, 0, 0]),
        ("Charm quark", [0, 0, 1, 0, 0]),
        ("Bottom quark", [0, 0, 0, -1, 0]),
        ("Top quark", [0, 0, 0, 0, 1]),
    ];
    for (name, numbers) in expected {
        let flavor = flavor_of(name);
        let actual = [
            flavor.isospin_3_halves,
            flavor.strangeness,
            flavor.charm,
            flavor.bottomness,
            flavor.topness,
        ];
        assert_eq!(actual, numbers, "{name}");
    }
}

#[test]
fn gell_mann_nishijima_formula_holds() {
    // Q = I₃ + (baryon number + flavors) / 2 (PDG 2026, Eq. 15.1), multiplied
    // by 6 so that only integers remain.
    let particles = quarks_and_antiquarks();
    assert_eq!(particles.len(), 12);
    for particle in particles {
        let flavor = particle.flavor().expect("quarks have flavor");
        let flavors = flavor.strangeness + flavor.charm + flavor.bottomness + flavor.topness;
        assert_eq!(
            2 * particle.electric_charge_thirds(),
            3 * flavor.isospin_3_halves + particle.baryon_number_thirds() + 3 * flavors,
            "{}",
            particle.name()
        );
    }
}

#[test]
fn flavor_has_the_sign_of_the_electric_charge() {
    for particle in quarks_and_antiquarks() {
        let flavor = particle.flavor().expect("quarks have flavor");
        let total = flavor.isospin_3_halves
            + flavor.strangeness
            + flavor.charm
            + flavor.bottomness
            + flavor.topness;
        assert_eq!(
            total.signum(),
            particle.electric_charge_thirds().signum(),
            "{}",
            particle.name()
        );
    }
}

#[test]
fn antiquark_flavors_are_opposite() {
    for particle in quarks_and_antiquarks() {
        let quark = particle.species().flavor.expect("quarks have flavor");
        let expected = if particle.is_anti() {
            quark.conjugate()
        } else {
            quark
        };
        assert_eq!(particle.flavor(), Some(expected), "{}", particle.name());
    }
    assert_eq!(flavor_of("Strange antiquark").strangeness, 1);
    assert_eq!(flavor_of("Down antiquark").isospin_3_halves, 1);
    assert_eq!(
        FlavorQuantumNumbers::ZERO.conjugate(),
        FlavorQuantumNumbers::ZERO
    );
}

#[test]
fn flavors_of_known_hadrons() {
    // PDG 2026, naming scheme 8.3: K⁺, D⁺ and B⁺ have positive strangeness,
    // charm and bottomness, and all have positive I₃.
    let k_plus = ["Up quark", "Strange antiquark"];
    assert_eq!(sum(&k_plus, |f| f.strangeness), 1);
    assert_eq!(sum(&k_plus, |f| f.isospin_3_halves), 1);
    let d_plus = ["Charm quark", "Down antiquark"];
    assert_eq!(sum(&d_plus, |f| f.charm), 1);
    assert_eq!(sum(&d_plus, |f| f.isospin_3_halves), 1);
    let b_plus = ["Up quark", "Bottom antiquark"];
    assert_eq!(sum(&b_plus, |f| f.bottomness), 1);
    assert_eq!(sum(&b_plus, |f| f.isospin_3_halves), 1);

    let proton = ["Up quark", "Up quark", "Down quark"];
    assert_eq!(sum(&proton, |f| f.isospin_3_halves), 1);
    let neutron = ["Up quark", "Down quark", "Down quark"];
    assert_eq!(sum(&neutron, |f| f.isospin_3_halves), -1);
}

#[test]
fn only_quarks_have_flavor_quantum_numbers() {
    for species in &SPECIES {
        let is_quark = species.particle_type == ParticleType::Quark;
        assert_eq!(is_quark, species.flavor.is_some(), "{}", species.name);
    }
}

#[test]
fn color_of_every_particle() {
    for particle in all_particles() {
        let is_quark = particle.species().particle_type == ParticleType::Quark;
        let expected = match (is_quark, particle.is_anti()) {
            (true, false) => ColorRepresentation::Fundamental,
            (true, true) => ColorRepresentation::ConjugateFundamental,
            _ if particle.name() == "Gluon" => ColorRepresentation::Octet,
            _ => ColorRepresentation::Singlet,
        };
        assert_eq!(particle.color(), expected, "{}", particle.name());
    }
}

#[test]
fn color_representations() {
    let expected = [
        (ColorRepresentation::Singlet, 1, (0, 0), "1"),
        (ColorRepresentation::Fundamental, 3, (1, 0), "3"),
        (
            ColorRepresentation::ConjugateFundamental,
            3,
            (0, 1),
            "3\u{304}",
        ),
        (ColorRepresentation::Octet, 8, (1, 1), "8"),
    ];
    for (color, dimension, labels, symbol) in expected {
        assert_eq!(color.dimension(), dimension);
        assert_eq!(color.label(), symbol);
        assert_eq!(color.multiplet_labels(), labels);
        // Conjugation swaps the labels and is its own inverse.
        assert_eq!(color.conjugate().multiplet_labels(), (labels.1, labels.0));
        assert_eq!(color.conjugate().conjugate(), color);
    }
}

#[test]
fn only_the_five_lighter_quarks_state_a_confidence_level() {
    for species in &SPECIES {
        let level = match species.mass {
            Mass::Measured {
                confidence_level_percent,
                ..
            } => confidence_level_percent,
            _ => continue,
        };
        // The PDG gives the top mass without a confidence level.
        let is_quark = species.particle_type == ParticleType::Quark;
        let expected = (is_quark && species.symbol != "t").then_some(90);
        assert_eq!(level, expected, "{}", species.name);
    }
}

#[test]
fn rounded_bottom_mass_is_the_published_value() {
    let bottom = named("Bottom quark");
    assert_eq!(bottom.species().mass.rounded_label(), "≈4.186 GeV/c²");
    assert_eq!(
        bottom.mass_lines(),
        [
            "4.186 GeV/c²",
            "± 0.006 GeV/c², CL = 90%",
            "m\u{304}b(m\u{304}b), MS-bar"
        ]
    );
}
