//! Generation of every combination up to a number of constituents. The result is
//! plain data: filters will read it without computing anything again.

use super::color::contains_color_singlet;
use super::combination::FlavorCombination;
use crate::particles::{Particle, SPECIES, create_particle};
use std::fmt;

/// Default value of N, from DESIGN.md, section 6.7.
pub const DEFAULT_MAX_CONSTITUENTS: u8 = 5;

/// A quark and an antiquark.
pub const MIN_CONSTITUENTS: u8 = 2;

/// Safety cap of DESIGN.md, section 6.7. It is stated for candidates, and each
/// combination gives at least one.
pub const MAX_COMBINATIONS: u64 = 200_000;

/// Order of the quarks in a content.
const QUARK_ORDER: [&str; 5] = ["u", "d", "s", "c", "b"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerationError {
    TooFewConstituents { max_constituents: u8 },
    TooManyCombinations { max_constituents: u8 },
}

impl fmt::Display for GenerationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GenerationError::TooFewConstituents { max_constituents } => write!(
                formatter,
                "N = {max_constituents}: a hadron has at least {MIN_CONSTITUENTS} constituents"
            ),
            GenerationError::TooManyCombinations { max_constituents } => write!(
                formatter,
                "N = {max_constituents}: more than {MAX_COMBINATIONS} combinations"
            ),
        }
    }
}

impl std::error::Error for GenerationError {}

/// Result of a generation, read-only.
#[derive(Debug, Clone, PartialEq)]
pub struct GeneratedCombinations {
    max_constituents: u8,
    combinations: Vec<FlavorCombination>,
}

impl GeneratedCombinations {
    /// N.
    pub fn max_constituents(&self) -> u8 {
        self.max_constituents
    }

    /// By increasing number of constituents.
    pub fn combinations(&self) -> &[FlavorCombination] {
        &self.combinations
    }
}

/// Every combination of 2 to N quarks and antiquarks that contains a color
/// singlet, antiparticles included.
pub fn generate(max_constituents: u8) -> Result<GeneratedCombinations, GenerationError> {
    if max_constituents < MIN_CONSTITUENTS {
        return Err(GenerationError::TooFewConstituents { max_constituents });
    }
    let quarks = hadron_quarks(false);
    let antiquarks = hadron_quarks(true);
    let mut combinations = Vec::new();
    for (quark_count, antiquark_count) in color_neutral_counts(max_constituents)? {
        let antiquark_choices = choices(&antiquarks, antiquark_count);
        for quark_choice in choices(&quarks, quark_count) {
            for antiquark_choice in &antiquark_choices {
                let content = [quark_choice.as_slice(), antiquark_choice.as_slice()].concat();
                combinations.push(FlavorCombination::new(content));
            }
        }
    }
    Ok(GeneratedCombinations {
        max_constituents,
        combinations,
    })
}

/// The quarks (or antiquarks) that form hadrons, read from the species table.
/// The top quark decays too rapidly to form bound states (DESIGN.md, section
/// 6.4): a species with topness is excluded.
pub fn hadron_quarks(is_anti: bool) -> Vec<Particle> {
    let mut quarks: Vec<Particle> = SPECIES
        .iter()
        .filter(|species| species.flavor.is_some_and(|flavor| flavor.topness == 0))
        // Quarks have a distinct antiparticle: none is refused.
        .filter_map(|species| create_particle(species, is_anti).ok())
        .collect();
    quarks.sort_by_key(|quark| {
        QUARK_ORDER
            .iter()
            .position(|symbol| *symbol == quark.species().symbol)
    });
    quarks
}

/// Numbers of quarks and antiquarks whose product contains a color singlet. The
/// combinations are counted first, so that nothing is generated above the cap.
fn color_neutral_counts(max_constituents: u8) -> Result<Vec<(u8, u8)>, GenerationError> {
    let mut counts = Vec::new();
    let mut total = 0;
    for constituents in MIN_CONSTITUENTS..=max_constituents {
        for antiquarks in 0..=constituents {
            let quarks = constituents - antiquarks;
            if !contains_color_singlet(quarks, antiquarks) {
                continue;
            }
            total += choice_count(quarks) * choice_count(antiquarks);
            if total > MAX_COMBINATIONS {
                return Err(GenerationError::TooManyCombinations { max_constituents });
            }
            counts.push((quarks, antiquarks));
        }
    }
    Ok(counts)
}

/// Number of ways to choose `size` quarks among 5 flavors, with repetition and
/// regardless of order: C(size + 4, 4).
fn choice_count(size: u8) -> u64 {
    let size = u64::from(size);
    (size + 1) * (size + 2) * (size + 3) * (size + 4) / 24
}

/// The choices counted by `choice_count`. A quark is never followed by a
/// previous one of the list, so that uud, udu and duu are produced only once.
fn choices(quarks: &[Particle], size: u8) -> Vec<Vec<Particle>> {
    if size == 0 {
        return vec![Vec::new()];
    }
    let mut result = Vec::new();
    for (index, quark) in quarks.iter().enumerate() {
        for rest in choices(&quarks[index..], size - 1) {
            result.push([&[*quark], rest.as_slice()].concat());
        }
    }
    result
}
