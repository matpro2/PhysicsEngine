//! Color charge: the SU(3) color representation of a particle.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorRepresentation {
    Singlet,
    /// Quarks.
    Fundamental,
    /// Antiquarks.
    ConjugateFundamental,
    Octet,
}

impl ColorRepresentation {
    /// Representation of the antiparticle. Singlet and octet are unchanged.
    pub fn conjugate(self) -> Self {
        match self {
            ColorRepresentation::Fundamental => ColorRepresentation::ConjugateFundamental,
            ColorRepresentation::ConjugateFundamental => ColorRepresentation::Fundamental,
            ColorRepresentation::Singlet | ColorRepresentation::Octet => self,
        }
    }

    /// Multiplet labels (α, β). They are what the decomposition of a product of
    /// representations works on, to look for a color singlet.
    pub fn multiplet_labels(self) -> (u8, u8) {
        match self {
            ColorRepresentation::Singlet => (0, 0),
            ColorRepresentation::Fundamental => (1, 0),
            ColorRepresentation::ConjugateFundamental => (0, 1),
            ColorRepresentation::Octet => (1, 1),
        }
    }

    /// Symbol, by number of color states. U+0304 is the bar of the conjugate.
    pub fn label(self) -> &'static str {
        match self {
            ColorRepresentation::Singlet => "1",
            ColorRepresentation::Fundamental => "3",
            ColorRepresentation::ConjugateFundamental => "3\u{304}",
            ColorRepresentation::Octet => "8",
        }
    }

    /// Number of color states.
    pub fn dimension(self) -> u32 {
        let (alpha, beta) = self.multiplet_labels();
        let (alpha, beta) = (u32::from(alpha), u32::from(beta));
        (alpha + 1) * (beta + 1) * (alpha + beta + 2) / 2
    }
}
