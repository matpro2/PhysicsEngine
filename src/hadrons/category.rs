//! Category of a combination, from its numbers of quarks and antiquarks.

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
    ///
    /// The generated content decides, whereas the PDG uses the minimal quark
    /// content. See the reservation in DESIGN.md, section 6.2.
    pub(super) fn of(quarks: usize, antiquarks: usize) -> Option<Self> {
        match (quarks, antiquarks) {
            (1, 1) => Some(HadronCategory::Meson),
            (3, 0) | (0, 3) => Some(HadronCategory::Baryon),
            (2, 2) => Some(HadronCategory::Tetraquark),
            (4, 1) | (1, 4) => Some(HadronCategory::Pentaquark),
            _ => None,
        }
    }
}
