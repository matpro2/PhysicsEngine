//! Flavor states of three quarks, or of three antiquarks.

use super::minimal_content::is_light;
use super::permutation::PermutationSymmetry::{self, Antisymmetric, Mixed, Symmetric};
use crate::particles::Particle;

/// Flavor SU(3) multiplet, of three light quarks (u, d, s) or of the light pair
/// when the third quark is c or b. The bar marks the conjugate, for antibaryons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlavorMultiplet {
    Decuplet,
    DecupletBar,
    Octet,
    Singlet,
    Sextet,
    SextetBar,
    Triplet,
    TripletBar,
}

impl FlavorMultiplet {
    pub fn conjugate(self) -> Self {
        match self {
            FlavorMultiplet::Decuplet => FlavorMultiplet::DecupletBar,
            FlavorMultiplet::DecupletBar => FlavorMultiplet::Decuplet,
            FlavorMultiplet::Octet => FlavorMultiplet::Octet,
            FlavorMultiplet::Singlet => FlavorMultiplet::Singlet,
            FlavorMultiplet::Sextet => FlavorMultiplet::SextetBar,
            FlavorMultiplet::SextetBar => FlavorMultiplet::Sextet,
            FlavorMultiplet::Triplet => FlavorMultiplet::TripletBar,
            FlavorMultiplet::TripletBar => FlavorMultiplet::Triplet,
        }
    }
}

/// One flavor state of a content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct FlavorState {
    pub symmetry: PermutationSymmetry,
    /// I, in halves.
    pub isospin_halves: u8,
    /// `None` if no multiplet of the PDG applies (two or three heavy quarks).
    pub multiplet: Option<FlavorMultiplet>,
}

/// Flavor states of three quarks (or three antiquarks), sorted so that equal
/// quarks are neighbors and light quarks come first, as the generator does.
pub(super) fn flavor_states(quarks: [Particle; 3]) -> Vec<FlavorState> {
    let light_count = quarks.iter().filter(|quark| is_light(quark)).count();
    let [first, second, third] = quarks;
    let pair_is_equal = first == second;

    // (symmetry of the three quarks, symmetry of the first two).
    let symmetries: &[(PermutationSymmetry, PermutationSymmetry)] =
        if pair_is_equal && second == third {
            &[(Symmetric, Symmetric)]
        } else if pair_is_equal || second == third {
            // With cc or bb at the end, the first two symmetries are not used.
            &[(Symmetric, Symmetric), (Mixed, Symmetric)]
        } else {
            &[
                (Symmetric, Symmetric),
                (Mixed, Symmetric),
                (Mixed, Antisymmetric),
                (Antisymmetric, Antisymmetric),
            ]
        };

    symmetries
        .iter()
        .map(|&(symmetry, pair)| {
            let multiplet = match light_count {
                3 => Some(light_multiplet(symmetry)),
                2 => Some(pair_multiplet(pair)),
                _ => None,
            };
            let conjugate_if_anti = |multiplet: FlavorMultiplet| {
                if first.is_anti() {
                    multiplet.conjugate()
                } else {
                    multiplet
                }
            };
            FlavorState {
                symmetry,
                isospin_halves: isospin_halves(quarks, symmetry, pair),
                multiplet: multiplet.map(conjugate_if_anti),
            }
        })
        .collect()
}

/// 3 ⊗ 3 ⊗ 3 = 10 (S) ⊕ 8 (M) ⊕ 8 (M) ⊕ 1 (A): PDG 2026, Eq. 15.27.
fn light_multiplet(symmetry: PermutationSymmetry) -> FlavorMultiplet {
    match symmetry {
        Symmetric => FlavorMultiplet::Decuplet,
        Mixed => FlavorMultiplet::Octet,
        Antisymmetric => FlavorMultiplet::Singlet,
    }
}

/// Light pair: 3 ⊗ 3 = 6 (S) ⊕ 3̄ (A), PDG 2026, Eq. 15.33. A pair is
/// never mixed.
fn pair_multiplet(pair: PermutationSymmetry) -> FlavorMultiplet {
    match pair {
        Symmetric | Mixed => FlavorMultiplet::Sextet,
        Antisymmetric => FlavorMultiplet::TripletBar,
    }
}

fn isospin_halves(
    quarks: [Particle; 3],
    symmetry: PermutationSymmetry,
    pair: PermutationSymmetry,
) -> u8 {
    let i3: Vec<i8> = quarks
        .iter()
        .filter_map(Particle::flavor)
        .map(|flavor| flavor.isospin_3_halves)
        .filter(|&value| value != 0)
        .collect();
    match i3.as_slice() {
        // Three u or d: Δ (symmetric) or N (mixed).
        [_, _, _] if symmetry == Symmetric => 3,
        [_, _, _] => 1,
        // Two u or d: I = 0 only for the antisymmetric pair ud.
        [_, _] if pair == Antisymmetric => 0,
        [_, _] => 2,
        [_] => 1,
        _ => 0,
    }
}
