//! Symmetry of three quarks under permutations (group S₃).

/// Symmetry under interchange of any two quarks, written S, M and A by the PDG.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermutationSymmetry {
    Symmetric,
    Mixed,
    Antisymmetric,
}

impl PermutationSymmetry {
    /// Characters of the representation: identity, exchange of two quarks, and
    /// cyclic permutation.
    fn characters(self) -> [i32; 3] {
        match self {
            PermutationSymmetry::Symmetric => [1, 1, 1],
            PermutationSymmetry::Mixed => [2, 0, -1],
            PermutationSymmetry::Antisymmetric => [1, -1, 1],
        }
    }
}

/// Number of elements of S₃ of each kind: 1 identity, 3 exchanges, 2 cycles.
const CLASS_SIZES: [i32; 3] = [1, 3, 2];
const GROUP_ORDER: i32 = 6;

/// Number of totally symmetric states in the product of the three symmetries:
/// average of the product of the characters over the group.
pub(super) fn symmetric_count(factors: [PermutationSymmetry; 3]) -> u16 {
    let total: i32 = (0..CLASS_SIZES.len())
        .map(|class| {
            let product: i32 = factors
                .map(|factor| factor.characters()[class])
                .iter()
                .product();
            CLASS_SIZES[class] * product
        })
        .sum();
    (total / GROUP_ORDER).unsigned_abs() as u16
}
