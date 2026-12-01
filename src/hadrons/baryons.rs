//! States of the baryons qqq and of their antiparticles in the quark model (PDG
//! 2026, review 15, section 15.5).
//!
//! The color part is antisymmetric (singlet). Fermi statistics then requires the
//! product of the space, spin and flavor parts to be symmetric.

use super::baryon_flavor::{FlavorMultiplet, FlavorState, flavor_states};
use super::generator::GeneratedCombinations;
use super::limits::{ExcitationError, MAX_BAND, MAX_CANDIDATES};
use super::minimal_content::is_light;
use super::permutation::PermutationSymmetry::{self, Antisymmetric, Mixed, Symmetric};
use super::permutation::symmetric_count;
use crate::particles::Particle;

/// Spatial part: number N of quanta of excitation (band), total orbital angular
/// momentum L, and permutation symmetry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SpatialState {
    band: u8,
    l: u8,
    symmetry: PermutationSymmetry,
}

const fn spatial(band: u8, l: u8, symmetry: PermutationSymmetry) -> SpatialState {
    SpatialState { band, l, symmetry }
}

/// Supermultiplets listed by the review 15 up to N = 2. The symmetry is that of
/// the SU(6) multiplet: 56 is S, 70 is M, 20 is A (Eq. 15.28).
const SPATIAL_STATES: [SpatialState; 7] = [
    spatial(0, 0, Symmetric),     // (56, 0+)
    spatial(1, 1, Mixed),         // (70, 1−)
    spatial(2, 0, Symmetric),     // (56, 0+)
    spatial(2, 0, Mixed),         // (70, 0+)
    spatial(2, 2, Symmetric),     // (56, 2+)
    spatial(2, 2, Mixed),         // (70, 2+)
    spatial(2, 1, Antisymmetric), // (20, 1+)
];

/// Spin of three quarks, in halves: 3/2 is symmetric, 1/2 is mixed.
const SPIN_STATES: [(u8, PermutationSymmetry); 2] = [(1, Mixed), (3, Symmetric)];

/// Multiplet of the flavor-spin SU(6) of the quarks u, d and s.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Su6Multiplet {
    M56,
    M70,
    M20,
}

impl Su6Multiplet {
    fn of(symmetry: PermutationSymmetry) -> Self {
        match symmetry {
            Symmetric => Su6Multiplet::M56,
            Mixed => Su6Multiplet::M70,
            Antisymmetric => Su6Multiplet::M20,
        }
    }

    pub fn dimension(self) -> u8 {
        match self {
            Su6Multiplet::M56 => 56,
            Su6Multiplet::M70 => 70,
            Su6Multiplet::M20 => 20,
        }
    }
}

/// What identifies a state of a given content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Labels {
    isospin_halves: u8,
    flavor_multiplet: Option<FlavorMultiplet>,
    su6_multiplet: Option<Su6Multiplet>,
    band: u8,
    l: u8,
    spin_halves: u8,
    j_halves: u8,
}

/// States with the same content and labels are a single candidate, whose
/// multiplicity is their number. Fields are private so that only the states
/// allowed by the model exist.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BaryonState {
    quarks: [Particle; 3],
    labels: Labels,
    multiplicity: u16,
}

impl BaryonState {
    /// Three quarks, or three antiquarks.
    pub fn quarks(&self) -> [Particle; 3] {
        self.quarks
    }

    pub fn is_antibaryon(&self) -> bool {
        self.quarks[0].is_anti()
    }

    /// I, in halves.
    pub fn isospin_halves(&self) -> u8 {
        self.labels.isospin_halves
    }

    /// `None` with two or three heavy quarks.
    pub fn flavor_multiplet(&self) -> Option<FlavorMultiplet> {
        self.labels.flavor_multiplet
    }

    /// D of the supermultiplet (D, L_N^P). `None` with a quark c or b. For an
    /// antibaryon, the multiplet of the antiparticle.
    pub fn su6_multiplet(&self) -> Option<Su6Multiplet> {
        self.labels.su6_multiplet
    }

    /// N, number of quanta of excitation.
    pub fn band(&self) -> u8 {
        self.labels.band
    }

    /// L, total orbital angular momentum of the quarks.
    pub fn l(&self) -> u8 {
        self.labels.l
    }

    /// S, net spin of the quarks, in halves.
    pub fn spin_halves(&self) -> u8 {
        self.labels.spin_halves
    }

    /// J, in halves.
    pub fn j_halves(&self) -> u8 {
        self.labels.j_halves
    }

    /// P = (−1)^(number of antiquarks + N), as +1 or −1. (−1)^L would be wrong
    /// for (20, 1+), which has two quanta coupled to L = 1.
    pub fn parity(&self) -> i8 {
        let is_negative = self.is_antibaryon() != (self.labels.band % 2 == 1);
        if is_negative { -1 } else { 1 }
    }

    pub fn multiplicity(&self) -> u16 {
        self.multiplicity
    }
}

/// Every baryon and antibaryon state of the bands N = 0 to `max_band`. The
/// generated combinations are only read.
pub fn baryon_states(
    generated: &GeneratedCombinations,
    max_band: u8,
) -> Result<Vec<BaryonState>, ExcitationError> {
    if max_band > MAX_BAND {
        return Err(ExcitationError::UnsupportedBand { max_band });
    }
    let mut states = Vec::new();
    for combination in generated.combinations() {
        // Three constituents in a color singlet: three quarks or three antiquarks.
        if let [first, second, third] = *combination.quark_content() {
            states.extend(states_of([first, second, third], max_band));
        }
    }
    let count = states.len() as u64;
    if count > MAX_CANDIDATES {
        return Err(ExcitationError::TooManyCandidates { count });
    }
    Ok(states)
}

fn states_of(quarks: [Particle; 3], max_band: u8) -> Vec<BaryonState> {
    let is_all_light = quarks.iter().all(is_light);
    let flavors = flavor_states(quarks);
    let mut states: Vec<BaryonState> = Vec::new();
    for space in SPATIAL_STATES {
        if space.band > max_band {
            continue;
        }
        for (spin_halves, spin_symmetry) in SPIN_STATES {
            for &flavor in &flavors {
                let count = symmetric_count([space.symmetry, spin_symmetry, flavor.symmetry]);
                if count == 0 {
                    continue;
                }
                for j_halves in j_values(space.l, spin_halves) {
                    let labels = labels(space, spin_halves, j_halves, flavor, is_all_light);
                    add(&mut states, quarks, labels, count);
                }
            }
        }
    }
    states
}

/// |L − S| to L + S, in halves.
fn j_values(l: u8, spin_halves: u8) -> impl Iterator<Item = u8> {
    let l_halves = 2 * l;
    (l_halves.abs_diff(spin_halves)..=l_halves + spin_halves).step_by(2)
}

fn labels(
    space: SpatialState,
    spin_halves: u8,
    j_halves: u8,
    flavor: FlavorState,
    is_all_light: bool,
) -> Labels {
    Labels {
        isospin_halves: flavor.isospin_halves,
        flavor_multiplet: flavor.multiplet,
        // SU(6) only concerns the light quarks.
        su6_multiplet: is_all_light.then(|| Su6Multiplet::of(space.symmetry)),
        band: space.band,
        l: space.l,
        spin_halves,
        j_halves,
    }
}

/// Merges the states that have the same labels.
fn add(states: &mut Vec<BaryonState>, quarks: [Particle; 3], labels: Labels, count: u16) {
    match states.iter_mut().find(|state| state.labels == labels) {
        Some(state) => state.multiplicity += count,
        None => states.push(BaryonState {
            quarks,
            labels,
            multiplicity: count,
        }),
    }
}
