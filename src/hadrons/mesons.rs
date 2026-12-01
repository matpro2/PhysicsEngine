//! States of the qq̄ mesons in the quark model (PDG 2026, review 15, section 15.3).

use super::combination::FlavorCombination;
use super::generator::GeneratedCombinations;
use super::limits::{ExcitationError, ExcitationLimits, MAX_CANDIDATES};
use super::minimal_content::is_light_pair;
use crate::particles::Particle;

/// Flavor composition of a meson. uū, dd̄ and ss̄ are not states: they mix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MesonComposition {
    /// A quark and an antiquark, without flavor mixing.
    Quarks {
        quark: Particle,
        antiquark: Particle,
    },
    /// I = 1 and I₃ = 0, made of uū and dd̄ (π⁰, ρ⁰).
    NeutralIsovector,
    /// f and f′ of the review 15 (Eq. 15.5 and 15.6): the two I = 0 mixtures of
    /// uū, dd̄ and ss̄. Their mixing angle is measured, so it is not given here.
    F,
    FPrime,
}

impl MesonComposition {
    const MIXED: [MesonComposition; 3] = [
        MesonComposition::NeutralIsovector,
        MesonComposition::F,
        MesonComposition::FPrime,
    ];

    /// I, in halves.
    pub fn isospin_halves(self) -> u8 {
        match self {
            MesonComposition::NeutralIsovector => 2,
            MesonComposition::F | MesonComposition::FPrime => 0,
            // Each u or d has I = 1/2. Here they only occur together as ud̄ and
            // dū, whose I₃ = ±1 leaves I = 1 alone.
            MesonComposition::Quarks { quark, antiquark } => [quark, antiquark]
                .iter()
                .filter_map(Particle::flavor)
                .map(|flavor| flavor.isospin_3_halves.unsigned_abs())
                .sum(),
        }
    }

    /// Made of quarks and their own antiquarks: C-parity is defined.
    fn is_self_conjugate(self) -> bool {
        match self {
            MesonComposition::Quarks { quark, antiquark } => quark.species() == antiquark.species(),
            _ => true,
        }
    }
}

/// Fields are private so that only the states allowed by the model exist.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MesonState {
    composition: MesonComposition,
    n: u16,
    l: u16,
    s: u16,
    j: u16,
}

impl MesonState {
    pub fn composition(&self) -> MesonComposition {
        self.composition
    }

    /// n, principal quantum number: 1 without radial excitation.
    pub fn n(&self) -> u16 {
        self.n
    }

    /// ℓ, orbital angular momentum.
    pub fn l(&self) -> u16 {
        self.l
    }

    /// s, sum of the quark spins: 0 (antiparallel) or 1 (parallel).
    pub fn s(&self) -> u16 {
        self.s
    }

    /// J, spin of the meson.
    pub fn j(&self) -> u16 {
        self.j
    }

    /// P = (−1)^(ℓ+1), as +1 or −1.
    pub fn parity(&self) -> i8 {
        sign(self.l + 1)
    }

    /// C = (−1)^(ℓ+s), only for a quark and its own antiquark.
    pub fn c_parity(&self) -> Option<i8> {
        let is_defined = self.composition.is_self_conjugate();
        is_defined.then(|| sign(self.l + self.s))
    }

    /// G = (−1)^(I+ℓ+s), for the mesons that have a C-parity and for ud̄ and dū.
    pub fn g_parity(&self) -> Option<i8> {
        let isospin_halves = self.composition.isospin_halves();
        let is_defined = self.composition.is_self_conjugate() || isospin_halves == 2;
        is_defined.then(|| sign(u16::from(isospin_halves / 2) + self.l + self.s))
    }
}

/// (−1)^exponent.
fn sign(exponent: u16) -> i8 {
    if exponent.is_multiple_of(2) { 1 } else { -1 }
}

/// Every qq̄ state within the limits, with an internal multiplicity of 1. The
/// generated combinations are only read. The forbidden J^PC are not filtered
/// out: the rules cannot produce them.
pub fn meson_states(
    generated: &GeneratedCombinations,
    limits: ExcitationLimits,
) -> Result<Vec<MesonState>, ExcitationError> {
    if limits.n_max == 0 {
        return Err(ExcitationError::NoRadialLevel);
    }
    let compositions = compositions(generated.combinations());
    // Per level n: 2 states for ℓ = 0 and 4 for each larger ℓ.
    let per_level = 2 + 4 * u64::from(limits.l_max);
    let count = compositions.len() as u64 * u64::from(limits.n_max) * per_level;
    if count > MAX_CANDIDATES {
        return Err(ExcitationError::TooManyCandidates { count });
    }

    let mut states = Vec::new();
    for composition in compositions {
        for n in 1..=u16::from(limits.n_max) {
            for l in 0..=u16::from(limits.l_max) {
                for s in 0..=1 {
                    for j in l.abs_diff(s)..=l + s {
                        states.push(MesonState {
                            composition,
                            n,
                            l,
                            s,
                            j,
                        });
                    }
                }
            }
        }
    }
    Ok(states)
}

/// uū, dd̄ and ss̄ are replaced by the three states they mix into.
fn compositions(combinations: &[FlavorCombination]) -> Vec<MesonComposition> {
    let mut compositions = MesonComposition::MIXED.to_vec();
    for combination in combinations {
        if let [quark, antiquark] = *combination.quark_content()
            && !is_light_pair(&quark, &antiquark)
        {
            compositions.push(MesonComposition::Quarks { quark, antiquark });
        }
    }
    compositions
}
