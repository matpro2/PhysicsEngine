//! Combinations of quarks and antiquarks allowed by color neutrality, and their
//! states in the quark model. They are possibilities of the model, not a claim
//! that a hadron exists.

mod antisymmetric;
mod baryon_flavor;
mod baryons;
mod category;
mod color;
mod combination;
mod generator;
mod limits;
mod mesons;
mod minimal_content;
mod multiquarks;
mod permutation;
mod quark_classes;

#[cfg(test)]
mod antisymmetric_tests;
#[cfg(test)]
mod baryon_tests;
#[cfg(test)]
mod generator_tests;
#[cfg(test)]
mod meson_tests;
#[cfg(test)]
mod minimal_content_tests;
#[cfg(test)]
mod multiquark_cases_tests;
#[cfg(test)]
mod multiquark_tests;
#[cfg(test)]
mod permutation_tests;
#[cfg(test)]
mod tests;

pub use baryon_flavor::FlavorMultiplet;
pub use baryons::{BaryonState, Su6Multiplet, baryon_states};
pub use category::HadronCategory;
pub use color::contains_color_singlet;
pub use combination::FlavorCombination;
pub use generator::{
    DEFAULT_MAX_CONSTITUENTS, GeneratedCombinations, GenerationError, MIN_CONSTITUENTS, generate,
    hadron_quarks,
};
pub use limits::{ExcitationError, ExcitationLimits, MAX_BAND, MAX_CANDIDATES, MAX_MULTIQUARK_L};
pub use mesons::{MesonComposition, MesonState, meson_states};
pub use minimal_content::MinimalContent;
pub use multiquarks::{MultiquarkGroup, MultiquarkState, multiquark_states};
pub use quark_classes::{ClassCounts, IsospinGroup, StateMinimalContent};
