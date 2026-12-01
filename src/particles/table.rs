//! The table of the 17 particle species. This is the only place where their values are written.

use super::color::ColorRepresentation;
use super::constants::*;
use super::types::{
    AntiparticleName, ChargeConjugation, Mass, MassScheme, MassUnit, ParticleSpecies, ParticleType,
};

// Shared values, completed particle by particle below.
const QUARK: ParticleSpecies = ParticleSpecies {
    name: "",
    symbol: "",
    symbol_subscript: None,
    particle_type: ParticleType::Quark,
    generation: 0,
    electric_charge_thirds: 0,
    spin_halves: 1,
    weak_isospin_t3_halves: Some(0),
    baryon_number_thirds: 1,
    lepton_number: 0,
    flavor: None,
    color: ColorRepresentation::Triplet,
    charge_conjugation: ChargeConjugation::SelfConjugate,
    mass: Mass::TheoreticalZero {
        experimental_limit_ev: None,
    },
    note: None,
};

const HIGGS_T3_NOTE: &str = "The physical H boson is not a T₃ eigenstate: it is formed from the \
    neutral component of the doublet and its conjugate.";

const UP_TYPE_QUARK: ParticleSpecies = ParticleSpecies {
    electric_charge_thirds: 2,
    weak_isospin_t3_halves: Some(1),
    ..QUARK
};

const DOWN_TYPE_QUARK: ParticleSpecies = ParticleSpecies {
    electric_charge_thirds: -1,
    weak_isospin_t3_halves: Some(-1),
    ..QUARK
};

const CHARGED_LEPTON: ParticleSpecies = ParticleSpecies {
    particle_type: ParticleType::Lepton,
    electric_charge_thirds: -3,
    weak_isospin_t3_halves: Some(-1),
    baryon_number_thirds: 0,
    lepton_number: 1,
    color: ColorRepresentation::Singlet,
    ..QUARK
};

const NEUTRINO: ParticleSpecies = ParticleSpecies {
    symbol: "ν",
    electric_charge_thirds: 0,
    weak_isospin_t3_halves: Some(1),
    ..CHARGED_LEPTON
};

const GAUGE_BOSON: ParticleSpecies = ParticleSpecies {
    particle_type: ParticleType::GaugeBoson,
    spin_halves: 2,
    baryon_number_thirds: 0,
    color: ColorRepresentation::Singlet,
    ..QUARK
};

/// Display order: quarks, leptons, then bosons.
pub static SPECIES: [ParticleSpecies; 17] = [
    ParticleSpecies {
        name: "Up quark",
        flavor: Some(FLAVOR_UP),
        symbol: "u",
        charge_conjugation: distinct("Up antiquark", "u\u{304}"),
        generation: 1,
        mass: mev(MASS_UP_EV, MASS_UP_UNCERTAINTY_EV, 2).with_scheme(MassScheme::MsBar2Gev),
        ..UP_TYPE_QUARK
    },
    ParticleSpecies {
        name: "Down quark",
        flavor: Some(FLAVOR_DOWN),
        symbol: "d",
        charge_conjugation: distinct("Down antiquark", "d\u{304}"),
        generation: 1,
        mass: mev(MASS_DOWN_EV, MASS_DOWN_UNCERTAINTY_EV, 2).with_scheme(MassScheme::MsBar2Gev),
        ..DOWN_TYPE_QUARK
    },
    ParticleSpecies {
        name: "Charm quark",
        flavor: Some(FLAVOR_CHARM),
        symbol: "c",
        charge_conjugation: distinct("Charm antiquark", "c\u{304}"),
        generation: 2,
        mass: gev(MASS_CHARM_EV, MASS_CHARM_UNCERTAINTY_EV, 4).with_scheme(MassScheme::MsBarCharm),
        ..UP_TYPE_QUARK
    },
    ParticleSpecies {
        name: "Strange quark",
        flavor: Some(FLAVOR_STRANGE),
        symbol: "s",
        charge_conjugation: distinct("Strange antiquark", "s\u{304}"),
        generation: 2,
        mass: mev(MASS_STRANGE_EV, MASS_STRANGE_UNCERTAINTY_EV, 1)
            .with_scheme(MassScheme::MsBar2Gev),
        ..DOWN_TYPE_QUARK
    },
    ParticleSpecies {
        name: "Top quark",
        flavor: Some(FLAVOR_TOP),
        symbol: "t",
        charge_conjugation: distinct("Top antiquark", "t\u{304}"),
        generation: 3,
        mass: gev(MASS_TOP_EV, MASS_TOP_UNCERTAINTY_EV, 2)
            .with_scheme(MassScheme::DirectMeasurement),
        ..UP_TYPE_QUARK
    },
    ParticleSpecies {
        name: "Bottom quark",
        flavor: Some(FLAVOR_BOTTOM),
        symbol: "b",
        charge_conjugation: distinct("Bottom antiquark", "b\u{304}"),
        generation: 3,
        mass: gev(MASS_BOTTOM_EV, MASS_BOTTOM_UNCERTAINTY_EV, 4)
            .with_scheme(MassScheme::MsBarBottom),
        ..DOWN_TYPE_QUARK
    },
    ParticleSpecies {
        name: "Electron",
        symbol: "e",
        charge_conjugation: distinct("Positron", "e⁺"),
        generation: 1,
        mass: mev(MASS_ELECTRON_EV, MASS_ELECTRON_UNCERTAINTY_EV, 11),
        ..CHARGED_LEPTON
    },
    ParticleSpecies {
        name: "Electron neutrino",
        symbol_subscript: Some("e"),
        charge_conjugation: unknown("Electron antineutrino"),
        generation: 1,
        mass: Mass::UpperLimit {
            pdg_label: "ν̄ MASS (electron based)",
            limit_ev: MASS_LIMIT_ELECTRON_NEUTRINO_EV,
            confidence_level_percent: 90,
            unit: MassUnit::Ev,
            decimals: 2,
            measured_on_antiparticle: true,
        },
        ..NEUTRINO
    },
    ParticleSpecies {
        name: "Muon",
        symbol: "μ",
        charge_conjugation: distinct("Antimuon", "μ⁺"),
        generation: 2,
        mass: mev(MASS_MUON_EV, MASS_MUON_UNCERTAINTY_EV, 7),
        ..CHARGED_LEPTON
    },
    ParticleSpecies {
        name: "Muon neutrino",
        symbol_subscript: Some("μ"),
        charge_conjugation: unknown("Muon antineutrino"),
        generation: 2,
        mass: Mass::UpperLimit {
            pdg_label: "ν MASS (muon based)",
            limit_ev: MASS_LIMIT_MUON_NEUTRINO_EV,
            confidence_level_percent: 90,
            unit: MassUnit::Mev,
            decimals: 2,
            measured_on_antiparticle: false,
        },
        ..NEUTRINO
    },
    ParticleSpecies {
        name: "Tau",
        symbol: "τ",
        charge_conjugation: distinct("Antitau", "τ⁺"),
        generation: 3,
        mass: mev(MASS_TAU_EV, MASS_TAU_UNCERTAINTY_EV, 2),
        ..CHARGED_LEPTON
    },
    ParticleSpecies {
        name: "Tau neutrino",
        symbol_subscript: Some("τ"),
        charge_conjugation: unknown("Tau antineutrino"),
        generation: 3,
        mass: Mass::UpperLimit {
            pdg_label: "ν MASS (tau based)",
            limit_ev: MASS_LIMIT_TAU_NEUTRINO_EV,
            confidence_level_percent: 95,
            unit: MassUnit::Mev,
            decimals: 1,
            measured_on_antiparticle: false,
        },
        ..NEUTRINO
    },
    ParticleSpecies {
        name: "Photon",
        symbol: "γ",
        mass: Mass::TheoreticalZero {
            experimental_limit_ev: Some(MASS_LIMIT_PHOTON_EV),
        },
        ..GAUGE_BOSON
    },
    ParticleSpecies {
        name: "Gluon",
        symbol: "g",
        color: ColorRepresentation::Octet,
        ..GAUGE_BOSON
    },
    ParticleSpecies {
        name: "Z boson",
        symbol: "Z",
        mass: gev(MASS_Z_EV, MASS_Z_UNCERTAINTY_EV, 4),
        ..GAUGE_BOSON
    },
    // The PDG heading is "W": exception documented in NOMENCLATURE.md, because
    // Q = +1 and T₃ = +1 are the values of the W⁺ (the W⁻ is its antiparticle).
    ParticleSpecies {
        name: "W⁺ boson",
        symbol: "W⁺",
        charge_conjugation: distinct("W⁻ boson", "W⁻"),
        electric_charge_thirds: 3,
        weak_isospin_t3_halves: Some(2),
        mass: gev(MASS_W_EV, MASS_W_UNCERTAINTY_EV, 4),
        ..GAUGE_BOSON
    },
    ParticleSpecies {
        name: "Higgs boson",
        symbol: "H",
        note: Some(HIGGS_T3_NOTE),
        particle_type: ParticleType::ScalarBoson,
        spin_halves: 0,
        weak_isospin_t3_halves: None,
        mass: gev(MASS_HIGGS_EV, MASS_HIGGS_UNCERTAINTY_EV, 2),
        ..GAUGE_BOSON
    },
];

const fn distinct(name: &'static str, symbol: &'static str) -> ChargeConjugation {
    ChargeConjugation::DistinctAntiparticle(AntiparticleName { name, symbol })
}

const fn unknown(name: &'static str) -> ChargeConjugation {
    ChargeConjugation::Unknown(AntiparticleName {
        name,
        symbol: "ν\u{304}",
    })
}

const fn mev(value_ev: f64, uncertainty_ev: f64, decimals: usize) -> Mass {
    measured(value_ev, uncertainty_ev, MassUnit::Mev, decimals)
}

const fn gev(value_ev: f64, uncertainty_ev: f64, decimals: usize) -> Mass {
    measured(value_ev, uncertainty_ev, MassUnit::Gev, decimals)
}

const fn measured(value_ev: f64, uncertainty_ev: f64, unit: MassUnit, decimals: usize) -> Mass {
    Mass::Measured {
        value_ev,
        uncertainty_ev,
        unit,
        decimals,
        scheme: None,
    }
}

impl Mass {
    /// No effect on a mass that is not measured, since it has no scheme.
    const fn with_scheme(self, new_scheme: MassScheme) -> Mass {
        match self {
            Mass::Measured {
                value_ev,
                uncertainty_ev,
                unit,
                decimals,
                ..
            } => Mass::Measured {
                value_ev,
                uncertainty_ev,
                unit,
                decimals,
                scheme: Some(new_scheme),
            },
            other => other,
        }
    }
}
