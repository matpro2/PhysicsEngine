//! Category of a combination, from its minimal quark content.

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
    /// `None` from 6 constituents, for which no PDG term was found. Takes the
    /// numbers of quarks and of antiquarks of the minimal content.
    pub(super) fn of(quarks_and_antiquarks: (usize, usize)) -> Option<Self> {
        match quarks_and_antiquarks {
            (1, 1) => Some(HadronCategory::Meson),
            (3, 0) | (0, 3) => Some(HadronCategory::Baryon),
            (2, 2) => Some(HadronCategory::Tetraquark),
            (4, 1) | (1, 4) => Some(HadronCategory::Pentaquark),
            _ => None,
        }
    }
}
