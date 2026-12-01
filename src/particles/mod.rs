//! The 17 fundamental particle species, their antiparticles and their raw values.

mod constants;
mod filter;
mod format;
mod particle;
mod table;
mod types;

#[cfg(test)]
mod antiparticle_tests;
#[cfg(test)]
mod tests;

pub use filter::ParticleFilter;
pub use particle::{Particle, ParticleError, all_particles, create_particle};
pub use table::SPECIES;
pub use types::{
    AntiparticleName, ChargeConjugation, Mass, MassScheme, MassUnit, ParticleSpecies, ParticleType,
    Statistics,
};
