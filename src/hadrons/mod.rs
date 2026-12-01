//! Combinations of quarks and antiquarks allowed by color neutrality. A
//! combination is a possibility of the model, not a claim that a hadron exists.

mod category;
mod color;
mod combination;
mod generator;

#[cfg(test)]
mod generator_tests;
#[cfg(test)]
mod tests;

pub use category::HadronCategory;
pub use color::contains_color_singlet;
pub use combination::FlavorCombination;
pub use generator::{
    DEFAULT_MAX_CONSTITUENTS, GeneratedCombinations, GenerationError, MAX_COMBINATIONS,
    MIN_CONSTITUENTS, generate, hadron_quarks,
};
