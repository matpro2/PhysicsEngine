//! The table of the 17 particles. This is the only place where their values are written.

use super::constants::*;
use super::types::{Mass, MassScheme, MassUnit, Particle, ParticleType};

// Shared values, completed particle by particle below.
const QUARK: Particle = Particle {
    name: "",
    symbol: "",
    symbol_subscript: None,
    particle_type: ParticleType::Quark,
    generation: 0,
    electric_charge_thirds: 0,
    spin_halves: 1,
    weak_isospin_t3_halves: 0,
    baryon_number_thirds: 1,
    lepton_number: 0,
    mass: Mass::TheoreticalZero {
        experimental_limit_ev: None,
    },
};

const UP_TYPE_QUARK: Particle = Particle {
    electric_charge_thirds: 2,
    weak_isospin_t3_halves: 1,
    ..QUARK
};

const DOWN_TYPE_QUARK: Particle = Particle {
    electric_charge_thirds: -1,
    weak_isospin_t3_halves: -1,
    ..QUARK
};

const CHARGED_LEPTON: Particle = Particle {
    particle_type: ParticleType::Lepton,
    electric_charge_thirds: -3,
    weak_isospin_t3_halves: -1,
    baryon_number_thirds: 0,
    lepton_number: 1,
    ..QUARK
};

const NEUTRINO: Particle = Particle {
    symbol: "ν",
    electric_charge_thirds: 0,
    weak_isospin_t3_halves: 1,
    ..CHARGED_LEPTON
};

const GAUGE_BOSON: Particle = Particle {
    particle_type: ParticleType::GaugeBoson,
    spin_halves: 2,
    baryon_number_thirds: 0,
    ..QUARK
};

/// Display order: quarks, leptons, then bosons.
pub static PARTICLES: [Particle; 17] = [
    Particle {
        name: "Up quark",
        symbol: "u",
        generation: 1,
        mass: mev(MASS_UP_EV, MASS_UP_UNCERTAINTY_EV, 2).with_scheme(MassScheme::MsBar2Gev),
        ..UP_TYPE_QUARK
    },
    Particle {
        name: "Down quark",
        symbol: "d",
        generation: 1,
        mass: mev(MASS_DOWN_EV, MASS_DOWN_UNCERTAINTY_EV, 2).with_scheme(MassScheme::MsBar2Gev),
        ..DOWN_TYPE_QUARK
    },
    Particle {
        name: "Charm quark",
        symbol: "c",
        generation: 2,
        mass: gev(MASS_CHARM_EV, MASS_CHARM_UNCERTAINTY_EV, 4).with_scheme(MassScheme::MsBarCharm),
        ..UP_TYPE_QUARK
    },
    Particle {
        name: "Strange quark",
        symbol: "s",
        generation: 2,
        mass: mev(MASS_STRANGE_EV, MASS_STRANGE_UNCERTAINTY_EV, 1)
            .with_scheme(MassScheme::MsBar2Gev),
        ..DOWN_TYPE_QUARK
    },
    Particle {
        name: "Top quark",
        symbol: "t",
        generation: 3,
        mass: gev(MASS_TOP_EV, MASS_TOP_UNCERTAINTY_EV, 2)
            .with_scheme(MassScheme::DirectMeasurement),
        ..UP_TYPE_QUARK
    },
    Particle {
        name: "Bottom quark",
        symbol: "b",
        generation: 3,
        mass: gev(MASS_BOTTOM_EV, MASS_BOTTOM_UNCERTAINTY_EV, 4)
            .with_scheme(MassScheme::MsBarBottom),
        ..DOWN_TYPE_QUARK
    },
    Particle {
        name: "Electron",
        symbol: "e",
        generation: 1,
        mass: mev(MASS_ELECTRON_EV, MASS_ELECTRON_UNCERTAINTY_EV, 11),
        ..CHARGED_LEPTON
    },
    Particle {
        name: "Electron neutrino",
        symbol_subscript: Some("e"),
        generation: 1,
        mass: Mass::UpperLimit {
            pdg_label: "ν̄ MASS (electron based)",
            limit_ev: MASS_LIMIT_ELECTRON_NEUTRINO_EV,
            confidence_level_percent: 90,
            unit: MassUnit::Ev,
            decimals: 2,
            cpt_assumed: true,
        },
        ..NEUTRINO
    },
    Particle {
        name: "Muon",
        symbol: "μ",
        generation: 2,
        mass: mev(MASS_MUON_EV, MASS_MUON_UNCERTAINTY_EV, 7),
        ..CHARGED_LEPTON
    },
    Particle {
        name: "Muon neutrino",
        symbol_subscript: Some("μ"),
        generation: 2,
        mass: Mass::UpperLimit {
            pdg_label: "ν MASS (muon based)",
            limit_ev: MASS_LIMIT_MUON_NEUTRINO_EV,
            confidence_level_percent: 90,
            unit: MassUnit::Mev,
            decimals: 2,
            cpt_assumed: false,
        },
        ..NEUTRINO
    },
    Particle {
        name: "Tau",
        symbol: "τ",
        generation: 3,
        mass: mev(MASS_TAU_EV, MASS_TAU_UNCERTAINTY_EV, 2),
        ..CHARGED_LEPTON
    },
    Particle {
        name: "Tau neutrino",
        symbol_subscript: Some("τ"),
        generation: 3,
        mass: Mass::UpperLimit {
            pdg_label: "ν MASS (tau based)",
            limit_ev: MASS_LIMIT_TAU_NEUTRINO_EV,
            confidence_level_percent: 95,
            unit: MassUnit::Mev,
            decimals: 1,
            cpt_assumed: false,
        },
        ..NEUTRINO
    },
    Particle {
        name: "Photon",
        symbol: "γ",
        mass: Mass::TheoreticalZero {
            experimental_limit_ev: Some(MASS_LIMIT_PHOTON_EV),
        },
        ..GAUGE_BOSON
    },
    Particle {
        name: "Gluon",
        symbol: "g",
        ..GAUGE_BOSON
    },
    Particle {
        name: "Z boson",
        symbol: "Z",
        mass: gev(MASS_Z_EV, MASS_Z_UNCERTAINTY_EV, 4),
        ..GAUGE_BOSON
    },
    // The PDG heading is "W": exception documented in NOMENCLATURE.md, because
    // Q = +1 and T₃ = +1 are the values of the W⁺ (the W⁻ is its antiparticle).
    Particle {
        name: "W⁺ boson",
        symbol: "W⁺",
        electric_charge_thirds: 3,
        weak_isospin_t3_halves: 2,
        mass: gev(MASS_W_EV, MASS_W_UNCERTAINTY_EV, 4),
        ..GAUGE_BOSON
    },
    // T₃ = −1/2: value of the neutral component of the Higgs doublet. After
    // symmetry breaking, the H boson is not a T₃ eigenstate.
    Particle {
        name: "Higgs boson",
        symbol: "H",
        particle_type: ParticleType::ScalarBoson,
        spin_halves: 0,
        weak_isospin_t3_halves: -1,
        mass: gev(MASS_HIGGS_EV, MASS_HIGGS_UNCERTAINTY_EV, 2),
        ..GAUGE_BOSON
    },
];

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
