//! Color neutrality: does a product of SU(3) representations contain a singlet?

use crate::particles::ColorRepresentation;
use std::collections::BTreeSet;

/// Multiplet labels (α, β) of an SU(3) representation.
type MultipletLabels = (u8, u8);

/// Multiplies the representations 3 of the quarks and 3̄ of the antiquarks. How
/// many times each representation occurs is not kept: only its presence matters
/// here.
pub fn contains_color_singlet(quarks: u8, antiquarks: u8) -> bool {
    let singlet = ColorRepresentation::Singlet.multiplet_labels();
    let mut representations = BTreeSet::from([singlet]);
    for _ in 0..quarks {
        representations = multiply(&representations, times_fundamental);
    }
    for _ in 0..antiquarks {
        representations = multiply(&representations, times_conjugate_fundamental);
    }
    // Without any constituent, the product is a singlet but there is no hadron.
    let is_empty = quarks == 0 && antiquarks == 0;
    !is_empty && representations.contains(&singlet)
}

fn multiply(
    representations: &BTreeSet<MultipletLabels>,
    product: fn(MultipletLabels) -> Vec<MultipletLabels>,
) -> BTreeSet<MultipletLabels> {
    representations
        .iter()
        .flat_map(|&labels| product(labels))
        .collect()
}

/// (α, β) ⊗ 3 = (α+1, β) ⊕ (α−1, β+1) ⊕ (α, β−1), without negative labels.
fn times_fundamental((alpha, beta): MultipletLabels) -> Vec<MultipletLabels> {
    let mut product = vec![(alpha + 1, beta)];
    if alpha > 0 {
        product.push((alpha - 1, beta + 1));
    }
    if beta > 0 {
        product.push((alpha, beta - 1));
    }
    product
}

/// Conjugation swaps the labels, so the rule for 3̄ is the one for 3, swapped.
fn times_conjugate_fundamental((alpha, beta): MultipletLabels) -> Vec<MultipletLabels> {
    times_fundamental((beta, alpha))
        .into_iter()
        .map(|(beta, alpha)| (alpha, beta))
        .collect()
}
