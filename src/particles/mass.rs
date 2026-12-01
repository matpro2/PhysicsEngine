//! Construction of the masses of the species table.

use super::types::{Mass, MassScheme, MassUnit};

pub(super) const fn mev(value_ev: f64, uncertainty_ev: f64, decimals: usize) -> Mass {
    measured(value_ev, uncertainty_ev, MassUnit::Mev, decimals)
}

pub(super) const fn gev(value_ev: f64, uncertainty_ev: f64, decimals: usize) -> Mass {
    measured(value_ev, uncertainty_ev, MassUnit::Gev, decimals)
}

const fn measured(value_ev: f64, uncertainty_ev: f64, unit: MassUnit, decimals: usize) -> Mass {
    Mass::Measured {
        value_ev,
        uncertainty_ev,
        confidence_level_percent: None,
        unit,
        decimals,
        scheme: None,
    }
}

impl Mass {
    /// No effect on a mass that is not measured, since it has no scheme.
    pub(super) const fn with_scheme(self, new_scheme: MassScheme) -> Mass {
        match self {
            Mass::Measured {
                value_ev,
                uncertainty_ev,
                confidence_level_percent,
                unit,
                decimals,
                ..
            } => Mass::Measured {
                value_ev,
                uncertainty_ev,
                confidence_level_percent,
                unit,
                decimals,
                scheme: Some(new_scheme),
            },
            other => other,
        }
    }

    /// No effect on a mass that is not measured: a limit has its own level.
    pub(super) const fn with_confidence_level(self, percent: u8) -> Mass {
        match self {
            Mass::Measured {
                value_ev,
                uncertainty_ev,
                unit,
                decimals,
                scheme,
                ..
            } => Mass::Measured {
                value_ev,
                uncertainty_ev,
                confidence_level_percent: Some(percent),
                unit,
                decimals,
                scheme,
            },
            other => other,
        }
    }
}
