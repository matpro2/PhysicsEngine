//! Antisymmetric states of identical quarks, sorted by color, spin and isospin.
//!
//! Identical quarks occupy different one-quark states (color, spin, isospin), as
//! in a Slater determinant. Adding the quantum numbers of the occupied states
//! gives the weights of the system, from which its representations are read.

use super::quark_classes::ClassCounts;
use std::collections::BTreeMap;

/// Additive quantum numbers of a state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Weight {
    /// Number of quarks of each color.
    color: [i8; 3],
    /// Spin projection, in halves.
    spin_halves: i8,
    /// I₃, in halves.
    i3_halves: i8,
}

impl Weight {
    const ZERO: Weight = Weight {
        color: [0; 3],
        spin_halves: 0,
        i3_halves: 0,
    };

    fn plus(self, other: Weight) -> Weight {
        Weight {
            color: [0, 1, 2].map(|index| self.color[index] + other.color[index]),
            spin_halves: self.spin_halves + other.spin_halves,
            i3_halves: self.i3_halves + other.i3_halves,
        }
    }
}

/// Number of states of each weight.
type Weights = BTreeMap<Weight, i64>;

/// A representation of color SU(3), spin and isospin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Representation {
    /// Multiplet labels (α, β).
    pub color: (u8, u8),
    pub spin_halves: u8,
    pub isospin_halves: u8,
}

/// Number of occurrences of each representation.
pub(super) type Representations = BTreeMap<Representation, i64>;

/// States of all the quarks of a hadron (or of all its antiquarks, where the
/// color representations are the conjugates).
#[derive(Debug, Clone)]
pub(super) struct QuarkSystem {
    /// Every quark in the lowest orbital.
    pub ground: Representations,
    /// Any one quark with one quantum of orbital excitation.
    pub excited: Representations,
}

impl QuarkSystem {
    pub fn new(counts: ClassCounts) -> Self {
        // u and d are one class with isospin 1/2; s, c and b have no isospin.
        let classes = [
            (counts.nonstrange, [1, -1].as_slice()),
            (counts.strange, [0].as_slice()),
            (counts.charm, [0].as_slice()),
            (counts.bottom, [0].as_slice()),
        ];
        let mut ground = Weights::from([(Weight::ZERO, 1)]);
        let mut excited = Weights::new();
        for (size, i3_values) in classes {
            let orbitals = one_quark_weights(i3_values);
            let class_ground = antisymmetric_weights(&orbitals, size);
            // The excited quark differs from the others: only these are identical.
            let class_excited = match size.checked_sub(1) {
                Some(others) => product(
                    &antisymmetric_weights(&orbitals, others),
                    &antisymmetric_weights(&orbitals, 1),
                ),
                None => Weights::new(),
            };
            // Either the new class or one of the previous ones is excited.
            excited = sum(
                product(&excited, &class_ground),
                product(&ground, &class_excited),
            );
            ground = product(&ground, &class_ground);
        }
        Self {
            ground: representations(&ground),
            excited: representations(&excited),
        }
    }
}

/// Three colors, two spin projections and the given values of I₃.
fn one_quark_weights(i3_values: &[i8]) -> Vec<Weight> {
    let mut weights = Vec::new();
    for color in [[1, 0, 0], [0, 1, 0], [0, 0, 1]] {
        for spin_halves in [1, -1] {
            for &i3_halves in i3_values {
                weights.push(Weight {
                    color,
                    spin_halves,
                    i3_halves,
                });
            }
        }
    }
    weights
}

/// Weights of every choice of `size` different one-quark states.
fn antisymmetric_weights(orbitals: &[Weight], size: u8) -> Weights {
    let size = usize::from(size);
    // by_size[k] holds the choices of k states among those already seen.
    let mut by_size = vec![Weights::new(); size + 1];
    by_size[0].insert(Weight::ZERO, 1);
    for &orbital in orbitals {
        // Downwards, so that each state is chosen once at most.
        for k in (1..=size).rev() {
            let with_orbital = product(&by_size[k - 1], &Weights::from([(orbital, 1)]));
            by_size[k] = sum(std::mem::take(&mut by_size[k]), with_orbital);
        }
    }
    by_size.swap_remove(size)
}

fn product(first: &Weights, second: &Weights) -> Weights {
    let mut result = Weights::new();
    for (&a, &count_a) in first {
        for (&b, &count_b) in second {
            *result.entry(a.plus(b)).or_default() += count_a * count_b;
        }
    }
    result
}

fn sum(mut first: Weights, second: Weights) -> Weights {
    for (weight, count) in second {
        *first.entry(weight).or_default() += count;
    }
    first
}

/// Permutations of (2, 1, 0) subtracted from (2, 1, 0), with their signs. They
/// isolate the highest weight of an SU(3) representation, as subtracting the
/// number of states with a projection larger by one does for a spin.
const COLOR_SHIFTS: [([i8; 3], i64); 6] = [
    ([0, 0, 0], 1),
    ([1, -1, 0], -1),
    ([0, 1, -1], -1),
    ([1, 1, -2], 1),
    ([2, -1, -1], 1),
    ([2, 0, -2], -1),
];

fn representations(weights: &Weights) -> Representations {
    let mut result = Representations::new();
    for weight in weights.keys() {
        let [first, second, third] = weight.color;
        let is_ordered = first >= second && second >= third;
        if !is_ordered || weight.spin_halves < 0 || weight.i3_halves < 0 {
            continue;
        }
        let count = occurrences(weights, *weight);
        if count != 0 {
            let representation = Representation {
                color: ((first - second) as u8, (second - third) as u8),
                spin_halves: weight.spin_halves as u8,
                isospin_halves: weight.i3_halves as u8,
            };
            *result.entry(representation).or_default() += count;
        }
    }
    result
}

/// Number of representations whose highest weight is this one.
fn occurrences(weights: &Weights, highest: Weight) -> i64 {
    let mut count = 0;
    for (color, color_sign) in COLOR_SHIFTS {
        for (spin_halves, spin_sign) in [(0, 1), (2, -1)] {
            for (i3_halves, isospin_sign) in [(0, 1), (2, -1)] {
                let shifted = highest.plus(Weight {
                    color,
                    spin_halves,
                    i3_halves,
                });
                let states = weights.get(&shifted).copied().unwrap_or(0);
                count += color_sign * spin_sign * isospin_sign * states;
            }
        }
    }
    count
}
