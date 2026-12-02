use super::antisymmetric::{QuarkSystem, Representation, Representations};
use super::quark_classes::ClassCounts;

const NONE: ClassCounts = ClassCounts {
    nonstrange: 0,
    strange: 0,
    charm: 0,
    bottom: 0,
};

fn representation(color: (u8, u8), spin_halves: u8, isospin_halves: u8) -> Representation {
    Representation {
        color,
        spin_halves,
        isospin_halves,
    }
}

/// Number of states: product of the dimensions.
fn dimension(representations: &Representations) -> i64 {
    representations
        .iter()
        .map(|(r, count)| {
            let (alpha, beta) = (i64::from(r.color.0), i64::from(r.color.1));
            let color = (alpha + 1) * (beta + 1) * (alpha + beta + 2) / 2;
            count * color * i64::from(r.spin_halves + 1) * i64::from(r.isospin_halves + 1)
        })
        .sum()
}

#[test]
fn two_identical_heavy_quarks() {
    // cc: color 3̄ with spin 1, color 6 with spin 0.
    let system = QuarkSystem::new(ClassCounts { charm: 2, ..NONE });
    let expected = [
        (representation((0, 1), 2, 0), 1),
        (representation((2, 0), 0, 0), 1),
    ];
    assert_eq!(system.ground, Representations::from(expected));
}

#[test]
fn two_nonstrange_quarks() {
    let system = QuarkSystem::new(ClassCounts {
        nonstrange: 2,
        ..NONE
    });
    let expected = [
        // Color 3̄ is antisymmetric: spin and isospin are equal.
        (representation((0, 1), 0, 0), 1),
        (representation((0, 1), 2, 2), 1),
        // Color 6 is symmetric: they differ.
        (representation((2, 0), 0, 2), 1),
        (representation((2, 0), 2, 0), 1),
    ];
    assert_eq!(system.ground, Representations::from(expected));
}

#[test]
fn no_quark() {
    let system = QuarkSystem::new(NONE);
    let expected = [(representation((0, 0), 0, 0), 1)];
    assert_eq!(system.ground, Representations::from(expected));
    assert!(system.excited.is_empty());
}

#[test]
fn every_state_is_counted_once() {
    // Choices of k states among 12 (u, d) or 6 (s, c, b): binomial coefficients.
    for (k, expected) in [(1, 12), (2, 66), (3, 220), (4, 495), (5, 792), (6, 924)] {
        let system = QuarkSystem::new(ClassCounts {
            nonstrange: k,
            ..NONE
        });
        assert_eq!(dimension(&system.ground), expected);
        assert!(system.ground.values().all(|&count| count > 0));
        assert!(system.excited.values().all(|&count| count > 0));
    }
    let mixed = QuarkSystem::new(ClassCounts {
        nonstrange: 2,
        strange: 1,
        charm: 1,
        bottom: 0,
    });
    assert_eq!(dimension(&mixed.ground), 66 * 6 * 6);
    // Excited u or d, then s, then c.
    let expected = 12 * 12 * 6 * 6 + 66 * 6 * 6 + 66 * 6 * 6;
    assert_eq!(dimension(&mixed.excited), expected);
}

#[test]
fn at_most_six_identical_heavy_quarks() {
    // The Pauli principle fills the 6 states (color, spin).
    let full = QuarkSystem::new(ClassCounts { charm: 6, ..NONE });
    let expected = [(representation((0, 0), 0, 0), 1)];
    assert_eq!(full.ground, Representations::from(expected));
    let impossible = QuarkSystem::new(ClassCounts { charm: 7, ..NONE });
    assert!(impossible.ground.is_empty());
}
