//! Particles and antiparticles built from the species table.

use super::color::ColorRepresentation;
use super::flavor::FlavorQuantumNumbers;
use super::table::SPECIES;
use super::types::{ChargeConjugation, ParticleSpecies};
use std::fmt;

/// One state of a species: the particle or its antiparticle. Fields are private
/// so that `create_particle` is the only way to build one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Particle {
    species: &'static ParticleSpecies,
    is_anti: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleError {
    /// A self-conjugate species has no distinct antiparticle.
    SelfConjugateSpecies,
}

impl fmt::Display for ParticleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParticleError::SelfConjugateSpecies => {
                write!(
                    formatter,
                    "a self-conjugate species has no distinct antiparticle"
                )
            }
        }
    }
}

impl std::error::Error for ParticleError {}

pub fn create_particle(
    species: &'static ParticleSpecies,
    is_anti: bool,
) -> Result<Particle, ParticleError> {
    if is_anti && species.charge_conjugation == ChargeConjugation::SelfConjugate {
        return Err(ParticleError::SelfConjugateSpecies);
    }
    Ok(Particle { species, is_anti })
}

/// Every particle, each one followed by its antiparticle if it has one.
pub fn all_particles() -> Vec<Particle> {
    SPECIES
        .iter()
        .flat_map(|species| [false, true].map(|is_anti| create_particle(species, is_anti)))
        // Self-conjugate species are the only refused ones: nothing is lost.
        .filter_map(Result::ok)
        .collect()
}

impl Particle {
    pub fn species(&self) -> &'static ParticleSpecies {
        self.species
    }

    pub fn is_anti(&self) -> bool {
        self.is_anti
    }

    pub fn name(&self) -> &'static str {
        match self.species.charge_conjugation {
            ChargeConjugation::DistinctAntiparticle(anti) | ChargeConjugation::Unknown(anti)
                if self.is_anti =>
            {
                anti.name
            }
            _ => self.species.name,
        }
    }

    /// Symbol without its subscript.
    pub fn symbol(&self) -> &'static str {
        self.symbol_of_state(self.is_anti)
    }

    /// Full symbol of the particle or antiparticle of the same species.
    pub fn symbol_of(&self, is_anti: bool) -> String {
        let subscript = self.species.symbol_subscript.unwrap_or("");
        format!("{}{subscript}", self.symbol_of_state(is_anti))
    }

    fn symbol_of_state(&self, is_anti: bool) -> &'static str {
        match self.species.charge_conjugation {
            ChargeConjugation::DistinctAntiparticle(anti) | ChargeConjugation::Unknown(anti)
                if is_anti =>
            {
                anti.symbol
            }
            _ => self.species.symbol,
        }
    }

    pub fn electric_charge_thirds(&self) -> i8 {
        self.conjugate(self.species.electric_charge_thirds)
    }

    pub fn weak_isospin_t3_halves(&self) -> Option<i8> {
        self.species
            .weak_isospin_t3_halves
            .map(|value| self.conjugate(value))
    }

    pub fn baryon_number_thirds(&self) -> i8 {
        self.conjugate(self.species.baryon_number_thirds)
    }

    pub fn lepton_number(&self) -> i8 {
        self.conjugate(self.species.lepton_number)
    }

    pub fn flavor(&self) -> Option<FlavorQuantumNumbers> {
        if self.is_anti {
            self.species.flavor.map(FlavorQuantumNumbers::conjugate)
        } else {
            self.species.flavor
        }
    }

    pub fn color(&self) -> ColorRepresentation {
        if self.is_anti {
            self.species.color.conjugate()
        } else {
            self.species.color
        }
    }

    pub fn spin_halves(&self) -> u8 {
        self.species.spin_halves
    }

    /// Additive quantum numbers are opposite for an antiparticle.
    fn conjugate(&self, value: i8) -> i8 {
        if self.is_anti { -value } else { value }
    }
}
