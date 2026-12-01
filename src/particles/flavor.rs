//! Flavor quantum numbers of the quarks.

/// Additive flavor quantum numbers, as exact integers. PDG convention: the
/// flavor of a quark has the same sign as its electric charge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlavorQuantumNumbers {
    /// I₃, in halves. This is the isospin of the strong interaction, not the
    /// weak isospin T₃.
    pub isospin_3_halves: i8,
    pub strangeness: i8,
    pub charm: i8,
    pub bottomness: i8,
    pub topness: i8,
}

impl FlavorQuantumNumbers {
    pub const ZERO: FlavorQuantumNumbers = FlavorQuantumNumbers {
        isospin_3_halves: 0,
        strangeness: 0,
        charm: 0,
        bottomness: 0,
        topness: 0,
    };

    /// Flavor quantum numbers of the antiquark.
    pub fn conjugate(self) -> Self {
        Self {
            isospin_3_halves: -self.isospin_3_halves,
            strangeness: -self.strangeness,
            charm: -self.charm,
            bottomness: -self.bottomness,
            topness: -self.topness,
        }
    }

    /// Sum, for the constituents of a hadron.
    pub fn plus(self, other: Self) -> Self {
        Self {
            isospin_3_halves: self.isospin_3_halves + other.isospin_3_halves,
            strangeness: self.strangeness + other.strangeness,
            charm: self.charm + other.charm,
            bottomness: self.bottomness + other.bottomness,
            topness: self.topness + other.topness,
        }
    }
}
