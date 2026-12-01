//! Conversion of raw values into readable text.

use super::particle::Particle;
use super::types::{ChargeConjugation, Mass, MassScheme, MassUnit, ParticleType, Statistics};

impl Statistics {
    pub fn label(self) -> &'static str {
        match self {
            Statistics::Fermion => "Fermion",
            Statistics::Boson => "Boson",
        }
    }
}

impl ParticleType {
    pub fn label(self) -> &'static str {
        match self {
            ParticleType::Quark => "Quark",
            ParticleType::Lepton => "Lepton",
            ParticleType::GaugeBoson => "Gauge boson",
            ParticleType::ScalarParticle => "Scalar particle",
        }
    }
}

impl MassScheme {
    fn label(self) -> &'static str {
        match self {
            MassScheme::MsBar2Gev => "MS-bar, μ = 2 GeV",
            MassScheme::MsBarCharm => "m̄c(m̄c), MS-bar",
            MassScheme::MsBarBottom => "m̄b(m̄b), MS-bar",
            MassScheme::DirectMeasurement => "direct measurements",
        }
    }
}

impl MassUnit {
    fn label(self) -> &'static str {
        match self {
            MassUnit::Ev => "eV/c²",
            MassUnit::Mev => "MeV/c²",
            MassUnit::Gev => "GeV/c²",
        }
    }

    fn in_ev(self) -> f64 {
        match self {
            MassUnit::Ev => 1.0,
            MassUnit::Mev => 1e6,
            MassUnit::Gev => 1e9,
        }
    }
}

impl ChargeConjugation {
    pub fn label(self) -> &'static str {
        match self {
            ChargeConjugation::DistinctAntiparticle(_) => "distinct antiparticle",
            ChargeConjugation::SelfConjugate => "self-conjugate",
            ChargeConjugation::Unknown(_) => "unknown (Dirac or Majorana)",
        }
    }
}

impl Mass {
    pub fn label(&self) -> &'static str {
        match *self {
            Mass::UpperLimit { pdg_label, .. } => pdg_label,
            _ => "Mass",
        }
    }

    /// Short form for tiles. The rounding rule is stated in NOMENCLATURE.md.
    pub fn rounded_label(&self) -> String {
        match *self {
            Mass::Measured {
                value_ev,
                unit,
                decimals,
                ..
            } => format!("≈{}", format_rounded_mass(value_ev, unit, decimals)),
            Mass::UpperLimit {
                limit_ev,
                unit,
                decimals,
                ..
            } => format!("<{}", format_rounded_mass(limit_ev, unit, decimals)),
            Mass::TheoreticalZero { .. } => "0".to_string(),
        }
    }
}

impl Particle {
    /// Value, precision and remark. Unused lines are empty.
    pub fn mass_lines(&self) -> [String; 3] {
        match self.species().mass {
            Mass::Measured {
                value_ev,
                uncertainty_ev,
                confidence_level_percent,
                unit,
                decimals,
                scheme,
            } => {
                let uncertainty = format_mass(uncertainty_ev, unit, decimals);
                let confidence_level = confidence_level_percent
                    .map_or(String::new(), |percent| format!(", CL = {percent}%"));
                [
                    format_mass(value_ev, unit, decimals),
                    format!("± {uncertainty}{confidence_level}"),
                    scheme.map_or("", MassScheme::label).to_string(),
                ]
            }
            Mass::UpperLimit {
                limit_ev,
                confidence_level_percent,
                unit,
                decimals,
                measured_on_antiparticle,
                ..
            } => {
                let limit = format_mass(limit_ev, unit, decimals);
                // The limit was measured on the other state: say which one.
                let (measured_state, hypothesis) = if measured_on_antiparticle != self.is_anti() {
                    let state = self.symbol_of(measured_on_antiparticle);
                    (format!("{state} "), "assumption: CPT symmetry")
                } else {
                    (String::new(), "")
                };
                [
                    // The PDG label takes the whole first line.
                    String::new(),
                    format!("{measured_state}< {limit}, CL = {confidence_level_percent}%"),
                    hypothesis.to_string(),
                ]
            }
            Mass::TheoreticalZero {
                experimental_limit_ev,
            } => {
                let (limit, origin) = match experimental_limit_ev {
                    Some(limit_ev) => (
                        format!("< {} eV/c²", power_of_ten(limit_ev)),
                        "experimental limit",
                    ),
                    None => (String::new(), ""),
                };
                ["0 (theoretical)".to_string(), limit, origin.to_string()]
            }
        }
    }

    pub fn classification_label(&self) -> String {
        format!(
            "{} · {}",
            self.species().particle_type.statistics().label(),
            self.species().particle_type.label()
        )
    }

    pub fn electric_charge_label(&self) -> String {
        format!("{} e", self.electric_charge_fraction())
    }

    /// Q in multiples of e, without the unit.
    pub fn electric_charge_fraction(&self) -> String {
        signed_fraction(self.electric_charge_thirds(), 3)
    }

    pub fn spin_label(&self) -> String {
        // Spin has no sign: "1/2", not "+1/2".
        fraction(self.spin_halves(), 2)
    }

    pub fn weak_isospin_t3_label(&self) -> String {
        match self.weak_isospin_t3_halves() {
            Some(value) => signed_fraction(value, 2),
            None => "—".to_string(),
        }
    }

    /// Detail below the T₃ label. Empty for bosons: chirality only applies
    /// to fermions. The antiparticle of a left-handed fermion is right-handed.
    pub fn chirality_label(&self) -> &'static str {
        match self.species().particle_type.statistics() {
            Statistics::Fermion if self.is_anti() => "(right-handed)",
            Statistics::Fermion => "(left-handed)",
            Statistics::Boson => "",
        }
    }

    pub fn baryon_number_label(&self) -> String {
        signed_fraction(self.baryon_number_thirds(), 3)
    }

    pub fn lepton_number_label(&self) -> String {
        signed_fraction(self.lepton_number(), 1)
    }

    pub fn generation_label(&self) -> String {
        match self.species().generation {
            0 => "—".to_string(),
            generation => generation.to_string(),
        }
    }
}

const ROUNDED_SIGNIFICANT_DIGITS: usize = 4;

/// Keeps the unit, and never shows more decimals than were published.
fn format_rounded_mass(value_ev: f64, unit: MassUnit, published_decimals: usize) -> String {
    let digits_after_first = ROUNDED_SIGNIFICANT_DIGITS - 1;
    // The exponent is read after rounding, so that 9.9999 counts as 10.00.
    let scientific = format!("{:.digits_after_first$e}", value_ev / unit.in_ev());
    let exponent = scientific
        .split_once('e')
        .and_then(|(_, exponent)| exponent.parse::<i32>().ok())
        .unwrap_or(0);
    let decimals = (digits_after_first as i32 - exponent).max(0) as usize;
    format_mass(value_ev, unit, decimals.min(published_decimals))
}

fn format_mass(value_ev: f64, unit: MassUnit, decimals: usize) -> String {
    let number = format!("{:.decimals$}", value_ev / unit.in_ev());
    format!("{number} {}", unit.label())
}

/// "1×10⁻¹⁸": the photon limit would be unreadable in decimal notation.
fn power_of_ten(value: f64) -> String {
    let scientific = format!("{value:e}");
    match scientific.split_once('e') {
        Some((mantissa, exponent)) => {
            let exponent: String = exponent.chars().map(superscript).collect();
            format!("{mantissa}×10{exponent}")
        }
        None => scientific,
    }
}

fn superscript(character: char) -> char {
    match character {
        '-' => '⁻',
        '0' => '⁰',
        '1' => '¹',
        '2' => '²',
        '3' => '³',
        '4' => '⁴',
        '5' => '⁵',
        '6' => '⁶',
        '7' => '⁷',
        '8' => '⁸',
        '9' => '⁹',
        other => other,
    }
}

/// Enough for our denominators (1, 2 or 3): since they have no proper divisor,
/// the fraction is either an integer or already irreducible.
fn fraction(numerator: u8, denominator: u8) -> String {
    if numerator.is_multiple_of(denominator) {
        (numerator / denominator).to_string()
    } else {
        format!("{numerator}/{denominator}")
    }
}

pub(super) fn signed_fraction(numerator: i8, denominator: u8) -> String {
    let sign = match numerator {
        0 => "",
        n if n > 0 => "+",
        _ => "−",
    };
    format!("{sign}{}", fraction(numerator.unsigned_abs(), denominator))
}
