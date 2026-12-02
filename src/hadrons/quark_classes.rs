//! Classes of identical quarks, for which u and d are the same up to isospin.

use super::category::HadronCategory;
use super::combination::FlavorCombination;
use crate::particles::Particle;

/// Number of quarks (or of antiquarks) of each class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ClassCounts {
    /// u and d.
    pub nonstrange: u8,
    pub strange: u8,
    pub charm: u8,
    pub bottom: u8,
}

impl ClassCounts {
    const NONE: ClassCounts = ClassCounts {
        nonstrange: 0,
        strange: 0,
        charm: 0,
        bottom: 0,
    };

    pub fn total(self) -> u8 {
        self.nonstrange + self.strange + self.charm + self.bottom
    }

    fn of<'a>(particles: impl Iterator<Item = &'a Particle>) -> Self {
        let mut counts = Self::NONE;
        for flavor in particles.filter_map(Particle::flavor) {
            if flavor.isospin_3_halves != 0 {
                counts.nonstrange += 1;
            } else if flavor.strangeness != 0 {
                counts.strange += 1;
            } else if flavor.charm != 0 {
                counts.charm += 1;
            } else {
                counts.bottom += 1;
            }
        }
        counts
    }
}

/// What the combinations that mix through isospin have in common. For example
/// uū and dd̄, with I₃ = 0, share their states.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct IsospinGroup {
    /// First field, so that groups are sorted by number of constituents.
    constituents: u8,
    pub quarks: ClassCounts,
    pub antiquarks: ClassCounts,
    /// I₃, in halves.
    pub i3_halves: i8,
}

impl IsospinGroup {
    pub(super) fn of(combination: &FlavorCombination) -> Self {
        let content = combination.quark_content();
        let quarks = ClassCounts::of(content.iter().filter(|quark| !quark.is_anti()));
        let antiquarks = ClassCounts::of(content.iter().filter(|quark| quark.is_anti()));
        Self {
            constituents: quarks.total() + antiquarks.total(),
            quarks,
            antiquarks,
            i3_halves: combination.flavor().isospin_3_halves,
        }
    }

    /// As many quarks as antiquarks in each class: G-parity is defined.
    pub(super) fn is_self_conjugate(&self) -> bool {
        self.quarks == self.antiquarks
    }

    /// Minimal content of a state of isospin I. The light pairs are removed, but
    /// the u and d quarks needed to reach I are kept. cc̄ and bb̄ are kept.
    pub(super) fn minimal_content(&self, isospin_halves: u8) -> StateMinimalContent {
        let (mut quarks, mut antiquarks) = (self.quarks, self.antiquarks);
        let strange_pairs = quarks.strange.min(antiquarks.strange);
        quarks.strange -= strange_pairs;
        antiquarks.strange -= strange_pairs;
        // Removing a pair of u or d lowers the largest possible I by one.
        while quarks.nonstrange > 0
            && antiquarks.nonstrange > 0
            && quarks.nonstrange + antiquarks.nonstrange >= isospin_halves + 2
        {
            quarks.nonstrange -= 1;
            antiquarks.nonstrange -= 1;
        }

        let only_nonstrange_pair = ClassCounts {
            nonstrange: 1,
            ..ClassCounts::NONE
        };
        let is_light_unflavored =
            quarks == antiquarks && (quarks == ClassCounts::NONE || quarks == only_nonstrange_pair);
        if is_light_unflavored {
            StateMinimalContent::LightUnflavored
        } else {
            StateMinimalContent::Quarks { quarks, antiquarks }
        }
    }
}

/// Minimal quark content of a state (PDG 2026, review 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateMinimalContent {
    /// "qq̄" without strangeness, charm or bottomness.
    LightUnflavored,
    Quarks {
        quarks: ClassCounts,
        antiquarks: ClassCounts,
    },
}

impl StateMinimalContent {
    pub fn category(self) -> Option<HadronCategory> {
        match self {
            StateMinimalContent::LightUnflavored => HadronCategory::of((1, 1)),
            StateMinimalContent::Quarks { quarks, antiquarks } => {
                HadronCategory::of((usize::from(quarks.total()), usize::from(antiquarks.total())))
            }
        }
    }
}
