//! One combination of quarks and antiquarks, with its quantum numbers.

use super::category::HadronCategory;
use super::minimal_content::MinimalContent;
use crate::particles::{FlavorQuantumNumbers, Particle};

/// Fields are private so that the quantum numbers always match the content.
#[derive(Debug, Clone, PartialEq)]
pub struct FlavorCombination {
    quark_content: Vec<Particle>,
    category: Option<HadronCategory>,
    electric_charge: i8,
    baryon_number: i8,
    flavor: FlavorQuantumNumbers,
}

impl FlavorCombination {
    /// The generator calls this only for color singlets made of quarks and
    /// antiquarks. Their electric charge and baryon number are whole numbers,
    /// so the divisions by 3 are exact.
    pub(super) fn new(quark_content: Vec<Particle>) -> Self {
        let charge_thirds: i8 = quark_content
            .iter()
            .map(Particle::electric_charge_thirds)
            .sum();
        let baryon_thirds: i8 = quark_content
            .iter()
            .map(Particle::baryon_number_thirds)
            .sum();
        assert_eq!(charge_thirds % 3, 0, "fractional electric charge");
        assert_eq!(baryon_thirds % 3, 0, "fractional baryon number");

        let flavor = quark_content
            .iter()
            .filter_map(Particle::flavor)
            .fold(FlavorQuantumNumbers::ZERO, FlavorQuantumNumbers::plus);

        Self {
            category: HadronCategory::of(MinimalContent::of(&quark_content).counts()),
            electric_charge: charge_thirds / 3,
            baryon_number: baryon_thirds / 3,
            flavor,
            quark_content,
        }
    }

    /// Quarks, then antiquarks, each in the order u, d, s, c, b.
    pub fn quark_content(&self) -> &[Particle] {
        &self.quark_content
    }

    pub fn constituent_count(&self) -> usize {
        self.quark_content.len()
    }

    pub fn minimal_content(&self) -> MinimalContent {
        MinimalContent::of(&self.quark_content)
    }

    /// From the minimal content. `None` when it has 6 constituents or more, for
    /// which no PDG term was found.
    pub fn category(&self) -> Option<HadronCategory> {
        self.category
    }

    /// Q, in multiples of e.
    pub fn electric_charge(&self) -> i8 {
        self.electric_charge
    }

    pub fn baryon_number(&self) -> i8 {
        self.baryon_number
    }

    /// I₃, strangeness, charm, bottomness and topness.
    pub fn flavor(&self) -> FlavorQuantumNumbers {
        self.flavor
    }

    /// Q = I₃ + (baryon number + flavors) / 2 (PDG 2026, Eq. 15.1), multiplied
    /// by 2. Q is the sum of the charges of the constituents, so this is an
    /// independent check.
    pub fn satisfies_gell_mann_nishijima(&self) -> bool {
        let flavors = self.flavor.strangeness
            + self.flavor.charm
            + self.flavor.bottomness
            + self.flavor.topness;
        2 * self.electric_charge == self.flavor.isospin_3_halves + self.baryon_number + flavors
    }
}
