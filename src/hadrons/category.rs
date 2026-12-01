//! Category of a combination, from its minimal quark content.

use super::minimal_content::MinimalContent;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HadronCategory {
    Meson,
    /// Three quarks, or three antiquarks: the sign of the baryon number tells
    /// the antiparticle.
    Baryon,
    Tetraquark,
    /// Four quarks and one antiquark, or the opposite.
    Pentaquark,
}

impl HadronCategory {
    /// `None` from 6 constituents, for which no PDG term was found.
    pub(super) fn of(minimal_content: &MinimalContent) -> Option<Self> {
        match minimal_content.counts() {
            (1, 1) => Some(HadronCategory::Meson),
            (3, 0) | (0, 3) => Some(HadronCategory::Baryon),
            (2, 2) => Some(HadronCategory::Tetraquark),
            (4, 1) | (1, 4) => Some(HadronCategory::Pentaquark),
            _ => None,
        }
    }
}
