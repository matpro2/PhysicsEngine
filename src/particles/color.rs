//! Color charge: the SU(3) color representation of a particle.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorRepresentation {
    Singlet,
    Triplet,
    Antitriplet,
    Octet,
}

impl ColorRepresentation {
    /// Representation of the antiparticle. Singlet and octet are unchanged.
    pub fn conjugate(self) -> Self {
        match self {
            ColorRepresentation::Triplet => ColorRepresentation::Antitriplet,
            ColorRepresentation::Antitriplet => ColorRepresentation::Triplet,
            ColorRepresentation::Singlet | ColorRepresentation::Octet => self,
        }
    }

    /// Dynkin labels (p, q). They are what the decomposition of a product of
    /// representations works on, to look for a color singlet.
    pub fn dynkin_labels(self) -> (u8, u8) {
        match self {
            ColorRepresentation::Singlet => (0, 0),
            ColorRepresentation::Triplet => (1, 0),
            ColorRepresentation::Antitriplet => (0, 1),
            ColorRepresentation::Octet => (1, 1),
        }
    }

    /// Number of color states.
    pub fn dimension(self) -> u32 {
        let (p, q) = self.dynkin_labels();
        let (p, q) = (u32::from(p), u32::from(q));
        (p + 1) * (q + 1) * (p + q + 2) / 2
    }
}
