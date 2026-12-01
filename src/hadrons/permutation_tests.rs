use super::permutation::PermutationSymmetry::{Antisymmetric, Mixed, Symmetric};
use super::permutation::symmetric_count;

#[test]
fn symmetric_parts_of_a_product() {
    // Only factors of the same symmetry give a symmetric product, when the third
    // one is symmetric.
    let all = [Symmetric, Mixed, Antisymmetric];
    for first in all {
        for second in all {
            let expected = u16::from(first == second);
            assert_eq!(symmetric_count([first, second, Symmetric]), expected);
        }
    }
    // M ⊗ M contains S, M and A once each.
    for third in all {
        assert_eq!(symmetric_count([Mixed, Mixed, third]), 1);
    }
    // A ⊗ A ⊗ A = A, and A ⊗ S ⊗ M = M.
    assert_eq!(symmetric_count([Antisymmetric; 3]), 0);
    assert_eq!(symmetric_count([Antisymmetric, Symmetric, Mixed]), 0);
}

#[test]
fn order_of_the_factors_does_not_matter() {
    let all = [Symmetric, Mixed, Antisymmetric];
    for a in all {
        for b in all {
            for c in all {
                let count = symmetric_count([a, b, c]);
                assert_eq!(count, symmetric_count([c, a, b]));
                assert_eq!(count, symmetric_count([b, a, c]));
            }
        }
    }
}
