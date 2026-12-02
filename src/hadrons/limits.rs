//! Limits of the generation.

use std::fmt;

/// Safety cap of DESIGN.md, section 6.7.
pub const MAX_CANDIDATES: u64 = 200_000;

/// Largest band N of the baryons, and default value (DESIGN.md, section 6.2).
pub const MAX_BAND: u8 = 2;

/// Largest L of the states with 4 constituents or more (DESIGN.md, section 6.7).
pub const MAX_MULTIQUARK_L: u8 = 1;

/// Excitations of the mesons. Defaults: DESIGN.md, section 6.7.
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
    /// The review 15 does not list the supermultiplets above `MAX_BAND`.
    UnsupportedBand {
        max_band: u8,
    },
    UnsupportedMultiquarkL {
        l_max: u8,
    },
    TooManyCandidates {
        count: u64,
    },
}

impl fmt::Display for ExcitationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExcitationError::NoRadialLevel => write!(formatter, "n_max must be at least 1"),
            ExcitationError::UnsupportedBand { max_band } => {
                write!(
                    formatter,
                    "N = {max_band}: baryon bands are listed up to {MAX_BAND}"
                )
            }
            ExcitationError::UnsupportedMultiquarkL { l_max } => write!(
                formatter,
                "L = {l_max}: multiquark states are computed up to L = {MAX_MULTIQUARK_L}"
            ),
            ExcitationError::TooManyCandidates { count } => write!(
                formatter,
                "{count} candidates: more than the cap of {MAX_CANDIDATES}"
            ),
        }
    }
}

impl std::error::Error for ExcitationError {}
