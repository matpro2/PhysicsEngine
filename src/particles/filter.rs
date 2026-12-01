//! Selection of particles or antiparticles.

use super::particle::Particle;
use super::types::ChargeConjugation;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ParticleFilter {
    #[default]
    All,
    Particles,
    Antiparticles,
}

impl ParticleFilter {
    pub const ALL: [ParticleFilter; 3] = [
        ParticleFilter::All,
        ParticleFilter::Particles,
        ParticleFilter::Antiparticles,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ParticleFilter::All => "All",
            ParticleFilter::Particles => "Particles",
            ParticleFilter::Antiparticles => "Antiparticles",
        }
    }

    pub fn accepts(self, particle: &Particle) -> bool {
        // A self-conjugate species is both its own particle and antiparticle.
        let is_self_conjugate =
            particle.species().charge_conjugation == ChargeConjugation::SelfConjugate;
        match self {
            ParticleFilter::All => true,
            ParticleFilter::Particles => !particle.is_anti(),
            ParticleFilter::Antiparticles => particle.is_anti() || is_self_conjugate,
        }
    }
}
