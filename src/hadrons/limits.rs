//! Limits of the generation.

use std::fmt;

/// Safety cap of DESIGN.md, section 6.7.
pub const MAX_CANDIDATES: u64 = 200_000;

/// Excitations to generate. Defaults: DESIGN.md, section 6.7.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExcitationLimits {
    /// L_max, largest orbital angular momentum.
    pub l_max: u8,
    /// n_max, largest principal quantum number. It starts at 1.
    pub n_max: u8,
}

impl Default for ExcitationLimits {
    fn default() -> Self {
        Self { l_max: 2, n_max: 2 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExcitationError {
    /// n_max = 0 would give no state at all.
    NoRadialLevel,
    TooManyCandidates {
        count: u64,
    },
}

impl fmt::Display for ExcitationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExcitationError::NoRadialLevel => write!(formatter, "n_max must be at least 1"),
            ExcitationError::TooManyCandidates { count } => write!(
                formatter,
                "{count} candidates: more than the cap of {MAX_CANDIDATES}"
            ),
        }
    }
}

impl std::error::Error for ExcitationError {}
