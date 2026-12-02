//! States with 4 constituents or more.
//!
//! Only symmetries are used: color singlet, Fermi statistics, spin, isospin and
//! orbital angular momentum. Nothing here depends on the internal structure
//! (compact, molecule…), so a state may as well be two separate hadrons. See
//! DESIGN.md, section 6.2.

use super::antisymmetric::{QuarkSystem, Representations};
use super::category::HadronCategory;
use super::combination::FlavorCombination;
use super::generator::GeneratedCombinations;
use super::limits::{ExcitationError, MAX_CANDIDATES, MAX_MULTIQUARK_L};
use super::quark_classes::{ClassCounts, IsospinGroup, StateMinimalContent};
use std::collections::BTreeMap;

/// Smallest number of constituents that is neither a meson qq̄ nor a baryon qqq.
const MIN_MULTIQUARK_CONSTITUENTS: usize = 4;

/// Quantum numbers of the states merged into one candidate. The net quark spin
/// is not kept: states that only differ by it have the same labels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Labels {
    isospin_halves: u8,
    l: u8,
    j_halves: u8,
    g_parity: Option<i8>,
}

/// Fields are private so that only the states allowed by the symmetries exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MultiquarkState {
    group: IsospinGroup,
    labels: Labels,
    multiplicity: u64,
}

impl MultiquarkState {
    /// I, in halves.
    pub fn isospin_halves(&self) -> u8 {
        self.labels.isospin_halves
    }

    /// L, orbital angular momentum: 0, or 1 for one quantum of excitation.
    pub fn l(&self) -> u8 {
        self.labels.l
    }

    /// J, in halves.
    pub fn j_halves(&self) -> u8 {
        self.labels.j_halves
    }

    /// P = (−1)^(number of antiquarks + L), as +1 or −1.
    pub fn parity(&self) -> i8 {
        sign(self.group.antiquarks.total() + self.labels.l)
    }

    /// Defined with as many quarks as antiquarks of each class.
    pub fn g_parity(&self) -> Option<i8> {
        self.labels.g_parity
    }

    /// C = G (−1)^I, only for I₃ = 0.
    pub fn c_parity(&self) -> Option<i8> {
        let isospin_sign = sign(self.labels.isospin_halves / 2);
        self.labels
            .g_parity
            .filter(|_| self.group.i3_halves == 0)
            .map(|g_parity| g_parity * isospin_sign)
    }

    /// Number of internal couplings (color, spin, and which coordinate is
    /// excited) with these labels.
    pub fn multiplicity(&self) -> u64 {
        self.multiplicity
    }

    pub fn minimal_content(&self) -> StateMinimalContent {
        self.group.minimal_content(self.labels.isospin_halves)
    }

    /// From the minimal content. `None` when it has 6 constituents or more.
    pub fn category(&self) -> Option<HadronCategory> {
        self.minimal_content().category()
    }
}

/// Combinations that mix through isospin, with their common states.
#[derive(Debug, Clone, PartialEq)]
pub struct MultiquarkGroup {
    group: IsospinGroup,
    combinations: Vec<FlavorCombination>,
    states: Vec<MultiquarkState>,
}

impl MultiquarkGroup {
    pub fn group(&self) -> IsospinGroup {
        self.group
    }

    pub fn combinations(&self) -> &[FlavorCombination] {
        &self.combinations
    }

    pub fn states(&self) -> &[MultiquarkState] {
        &self.states
    }
}

/// Every state with 4 constituents or more and L from 0 to `l_max`. The
/// generated combinations are only read.
pub fn multiquark_states(
    generated: &GeneratedCombinations,
    l_max: u8,
) -> Result<Vec<MultiquarkGroup>, ExcitationError> {
    if l_max > MAX_MULTIQUARK_L {
        return Err(ExcitationError::UnsupportedMultiquarkL { l_max });
    }
    let multiquarks = generated
        .combinations()
        .iter()
        .filter(|c| c.constituent_count() >= MIN_MULTIQUARK_CONSTITUENTS);
    groups(multiquarks, l_max)
}

/// Groups and their states, for any number of constituents.
pub(super) fn groups<'a>(
    combinations: impl Iterator<Item = &'a FlavorCombination>,
    l_max: u8,
) -> Result<Vec<MultiquarkGroup>, ExcitationError> {
    let mut by_group: BTreeMap<IsospinGroup, Vec<FlavorCombination>> = BTreeMap::new();
    for combination in combinations {
        let group = IsospinGroup::of(combination);
        by_group.entry(group).or_default().push(combination.clone());
    }

    // Many groups share the same quarks: their states are computed once.
    let mut systems: BTreeMap<ClassCounts, QuarkSystem> = BTreeMap::new();
    let mut count = 0;
    let mut result = Vec::new();
    for (group, combinations) in by_group {
        for counts in [group.quarks, group.antiquarks] {
            systems
                .entry(counts)
                .or_insert_with(|| QuarkSystem::new(counts));
        }
        let states = states_of(
            group,
            &systems[&group.quarks],
            &systems[&group.antiquarks],
            l_max,
        );
        count += states.len() as u64;
        if count > MAX_CANDIDATES {
            return Err(ExcitationError::TooManyCandidates { count });
        }
        result.push(MultiquarkGroup {
            group,
            combinations,
            states,
        });
    }
    Ok(result)
}

/// Number of color singlets of each (net spin, isospin), both in halves.
type Couplings = BTreeMap<(u8, u8), i64>;

fn states_of(
    group: IsospinGroup,
    quarks: &QuarkSystem,
    antiquarks: &QuarkSystem,
    l_max: u8,
) -> Vec<MultiquarkState> {
    let ground = color_singlets(&quarks.ground, &antiquarks.ground);
    let ground_trace = group
        .is_self_conjugate()
        .then(|| g_parity_trace(group.quarks, &quarks.ground));

    let mut merged: BTreeMap<Labels, i64> = BTreeMap::new();
    for l in 0..=l_max {
        let couplings = if l == 0 {
            ground.clone()
        } else {
            excited_couplings(quarks, antiquarks, &ground)
        };
        for (&(spin_halves, isospin_halves), &count) in &couplings {
            if isospin_halves < group.i3_halves.unsigned_abs() {
                continue;
            }
            let trace = ground_trace.as_ref().map(|trace| {
                let trace = trace.get(&(spin_halves, isospin_halves)).copied();
                // G exchanges the excited quark and the excited antiquark, which
                // leaves no diagonal element. Only the motion of the center of
                // mass, which is removed, remains: hence the opposite sign.
                let l_sign = if l == 0 { 1 } else { -1 };
                l_sign * trace.unwrap_or(0)
            });
            for (g_parity, states) in split_by_g_parity(count, trace) {
                for j_halves in couple(2 * l, spin_halves) {
                    let labels = Labels {
                        isospin_halves,
                        l,
                        j_halves,
                        g_parity,
                    };
                    *merged.entry(labels).or_default() += states;
                }
            }
        }
    }
    merged
        .into_iter()
        .filter(|&(_, count)| count > 0)
        .map(|(labels, count)| MultiquarkState {
            group,
            labels,
            multiplicity: count.unsigned_abs(),
        })
        .collect()
}

/// A singlet needs a representation and its conjugate. The labels of the
/// antiquarks are computed as if they were quarks, so they must be equal.
fn color_singlets(quarks: &Representations, antiquarks: &Representations) -> Couplings {
    let mut couplings = Couplings::new();
    for (quark, &quark_count) in quarks {
        for (antiquark, &antiquark_count) in antiquarks {
            if quark.color != antiquark.color {
                continue;
            }
            for spin in couple(quark.spin_halves, antiquark.spin_halves) {
                for isospin in couple(quark.isospin_halves, antiquark.isospin_halves) {
                    *couplings.entry((spin, isospin)).or_default() += quark_count * antiquark_count;
                }
            }
        }
    }
    couplings
}

/// One quantum on any constituent, minus the motion of the center of mass (the
/// same internal state as without excitation).
fn excited_couplings(
    quarks: &QuarkSystem,
    antiquarks: &QuarkSystem,
    ground: &Couplings,
) -> Couplings {
    let mut couplings = color_singlets(&quarks.excited, &antiquarks.ground);
    for (key, count) in color_singlets(&quarks.ground, &antiquarks.excited) {
        *couplings.entry(key).or_default() += count;
    }
    for (key, count) in ground {
        *couplings.entry(*key).or_default() -= count;
    }
    couplings
}

/// Sum of the G-parities of the ground states of each (net spin, isospin). G
/// exchanges the quarks and the antiquarks, so only the states made of the same
/// representation on both sides contribute.
///
/// Each factor (−1) is a sign of this exchange: fermions, isospin doublets, spins
/// and isospins. For qq̄ it gives G = (−1)^(I+s), as in the review 15.
fn g_parity_trace(counts: ClassCounts, quarks: &Representations) -> Couplings {
    let exchange = sign(counts.total()) * sign(counts.nonstrange);
    let mut trace = Couplings::new();
    for (representation, &count) in quarks {
        let (spin, isospin) = (representation.spin_halves, representation.isospin_halves);
        for total_spin in couple(spin, spin) {
            for total_isospin in couple(isospin, isospin) {
                let sign =
                    exchange * sign(spin - total_spin / 2) * sign(isospin - total_isospin / 2);
                *trace.entry((total_spin, total_isospin)).or_default() += i64::from(sign) * count;
            }
        }
    }
    trace
}

/// From the number of states and the sum of their G-parities.
fn split_by_g_parity(count: i64, trace: Option<i64>) -> Vec<(Option<i8>, i64)> {
    match trace {
        None => vec![(None, count)],
        Some(trace) => vec![
            (Some(1), (count + trace) / 2),
            (Some(-1), (count - trace) / 2),
        ],
    }
}

/// |a − b| to a + b, in halves.
fn couple(a_halves: u8, b_halves: u8) -> impl Iterator<Item = u8> {
    (a_halves.abs_diff(b_halves)..=a_halves + b_halves).step_by(2)
}

/// (−1)^exponent.
fn sign(exponent: u8) -> i8 {
    if exponent.is_multiple_of(2) { 1 } else { -1 }
}
