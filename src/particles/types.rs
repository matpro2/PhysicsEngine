//! Structure of a particle record. Terms are defined in NOMENCLATURE.md.

use super::color::ColorRepresentation;
use super::flavor::FlavorQuantumNumbers;

/// Quantum statistics: Fermi-Dirac or Bose-Einstein.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Statistics {
    Fermion,
    Boson,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleType {
    Quark,
    Lepton,
    GaugeBoson,
    ScalarParticle,
}

impl ParticleType {
    /// Derived from the type so that the two cannot contradict each other.
    pub fn statistics(self) -> Statistics {
        match self {
            ParticleType::Quark | ParticleType::Lepton => Statistics::Fermion,
            ParticleType::GaugeBoson | ParticleType::ScalarParticle => Statistics::Boson,
        }
    }
}

/// Display unit of a mass. Storage is always in eV/c².
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MassUnit {
    Ev,
    Mev,
    Gev,
}

/// A quark is not observed free: its mass is only meaningful in a given scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MassScheme {
    /// MS-bar at the renormalization scale μ = 2 GeV.
    MsBar2Gev,
    /// MS-bar, charm mass at the scale of its own mass.
    MsBarCharm,
    /// MS-bar, bottom mass at the scale of its own mass.
    MsBarBottom,
    DirectMeasurement,
}

/// A mass is a measurement, not an exact number: its type says what is known.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mass {
    Measured {
        value_ev: f64,
        uncertainty_ev: f64,
        /// `None` if the source does not state it.
        confidence_level_percent: Option<u8>,
        unit: MassUnit,
        /// Published decimals, in `unit`. An `f64` does not keep trailing
        /// zeros (172.60), although they are part of the measurement.
        decimals: usize,
        scheme: Option<MassScheme>,
    },
    /// Upper limit on a neutrino mass.
    ///
    /// A flavor state (νe, νμ, ντ) is not a mass eigenstate: it is a
    /// superposition of ν₁, ν₂ and ν₃. The limit therefore does not apply to
    /// "the" mass of a particle of given flavor.
    UpperLimit {
        /// Exact label of the PDG listing.
        pdg_label: &'static str,
        limit_ev: f64,
        confidence_level_percent: u8,
        unit: MassUnit,
        decimals: usize,
        /// True if the measurement is on the antiparticle. Applying the limit to
        /// the other state assumes CPT symmetry (equal masses).
        measured_on_antiparticle: bool,
    },
    /// Zero mass according to theory, with the experimental limit if any.
    TheoreticalZero { experimental_limit_ev: Option<f64> },
}

/// Name and symbol of an antiparticle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AntiparticleName {
    pub name: &'static str,
    pub symbol: &'static str,
}

/// How a species behaves under charge conjugation. The antiparticle name is
/// stored here so that a self-conjugate species cannot have one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChargeConjugation {
    DistinctAntiparticle(AntiparticleName),
    SelfConjugate,
    /// Neutrinos: whether they are Dirac particles (distinct antiparticle) or
    /// Majorana particles (self-conjugate) is not known. Experiments still
    /// distinguish neutrinos from antineutrinos, hence the name.
    Unknown(AntiparticleName),
}

/// Quantized quantities are integers (thirds or halves): a floating-point number
/// cannot represent 1/3 exactly.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticleSpecies {
    pub name: &'static str,
    pub symbol: &'static str,
    /// Neutrino flavor (ν with e, μ or τ). Separate field, because Unicode has
    /// no subscript μ or τ.
    pub symbol_subscript: Option<&'static str>,
    pub particle_type: ParticleType,
    /// 1 to 3 for fermions, 0 for bosons (no generation).
    pub generation: u8,
    /// Q, in thirds of e.
    pub electric_charge_thirds: i8,
    /// In halves.
    pub spin_halves: u8,
    /// T₃, in halves. For fermions, value of the left-handed
    /// component: the right-handed component has T₃ = 0.
    /// `None` if the species is not a T₃ eigenstate.
    pub weak_isospin_t3_halves: Option<i8>,
    /// In thirds.
    pub baryon_number_thirds: i8,
    pub lepton_number: i8,
    /// `None` for species that are not quarks.
    pub flavor: Option<FlavorQuantumNumbers>,
    pub color: ColorRepresentation,
    pub charge_conjugation: ChargeConjugation,
    pub mass: Mass,
    /// Reservation to display with the values.
    pub note: Option<&'static str>,
}
