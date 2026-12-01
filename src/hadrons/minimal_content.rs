//! Minimal quark content of a combination (PDG 2026, review 8).

use crate::particles::Particle;

/// Quarks that remain without the pairs that change no flavor quantum number.
#[derive(Debug, Clone, PartialEq)]
pub enum MinimalContent {
    /// "qq̄": every pair is removed, but a meson keeps one of them. Which one is
    /// not defined, since uū, dd̄ and ss̄ mix.
    LightUnflavored,
    Quarks(Vec<Particle>),
}

impl MinimalContent {
    /// Removes the pairs of a light quark (u, d, s) and its own antiquark. The
    /// pairs cc̄ and bb̄ are kept: the PDG counts the hidden-heavy flavor.
    ///
    /// The PDG rule also uses isospin and parities, which belong to a state and
    /// not to a combination. See the limit in DESIGN.md, section 6.2.
    pub(super) fn of(quark_content: &[Particle]) -> Self {
        let mut remaining: Vec<Particle> = Vec::new();
        for &particle in quark_content {
            let partner = remaining
                .iter()
                .position(|other| is_light_pair(other, &particle));
            match partner {
                Some(index) => {
                    remaining.remove(index);
                }
                None => remaining.push(particle),
            }
        }
        if remaining.is_empty() {
            MinimalContent::LightUnflavored
        } else {
            MinimalContent::Quarks(remaining)
        }
    }

    /// Numbers of quarks and of antiquarks.
    pub(super) fn counts(&self) -> (usize, usize) {
        match self {
            MinimalContent::LightUnflavored => (1, 1),
            MinimalContent::Quarks(particles) => {
                let antiquarks = particles.iter().filter(|quark| quark.is_anti()).count();
                (particles.len() - antiquarks, antiquarks)
            }
        }
    }
}

/// True for uū, dd̄ and ss̄.
pub(super) fn is_light_pair(first: &Particle, second: &Particle) -> bool {
    first.species() == second.species() && first.is_anti() != second.is_anti() && is_light(first)
}

/// u, d or s: no charm, bottomness or topness.
pub(super) fn is_light(quark: &Particle) -> bool {
    quark
        .flavor()
        .is_some_and(|flavor| flavor.charm == 0 && flavor.bottomness == 0 && flavor.topness == 0)
}
