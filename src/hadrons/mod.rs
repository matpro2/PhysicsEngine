//! Combinations of quarks and antiquarks allowed by color neutrality, and their
//! states in the quark model. They are possibilities of the model, not a claim
//! that a hadron exists.

mod baryon_flavor;
mod baryons;
mod category;
mod color;
mod combination;
mod generator;
mod limits;
mod mesons;
mod minimal_content;
mod permutation;

#[cfg(test)]
mod baryon_tests;
#[cfg(test)]
mod generator_tests;
#[cfg(test)]
mod meson_tests;
#[cfg(test)]
mod minimal_content_tests;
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
pub use limits::{ExcitationError, ExcitationLimits, MAX_BAND, MAX_CANDIDATES};
pub use mesons::{MesonComposition, MesonState, meson_states};
pub use minimal_content::MinimalContent;
