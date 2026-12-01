//! Particle masses, in eV/c², and flavor quantum numbers of the quarks.
//!
//! Source, unless stated otherwise: Particle Data Group (PDG), Review of
//! Particle Physics, 2026 edition, Int. J. Mod. Phys. A 41, 2630011 (2026),
//! read on <https://pdglive.lbl.gov> (listing identifier given each time).
//!
//! u, d, s, c and b quarks: summary table "QUARKS" of the same edition
//! (<https://pdg.lbl.gov/2026/tables/rpp2026-sum-quarks.pdf>), where the
//! uncertainties are given at CL = 90%. The review 60 (Quark Masses), section
//! 60.4, states that one-standard-deviation errors are multiplied by 1.645.
use super::flavor::FlavorQuantumNumbers;

/// PDG 2026, summary table QUARKS; block Q123UM: 2.16 ± 0.07 MeV, CL = 90%.
/// MS-bar scheme, μ = 2 GeV.
pub const MASS_UP_EV: f64 = 2.16e6; // eV/c²
pub const MASS_UP_UNCERTAINTY_EV: f64 = 0.07e6; // eV/c², CL = 90%

/// PDG 2026, summary table QUARKS; block Q123DM: 4.70 ± 0.07 MeV, CL = 90%.
/// MS-bar scheme, μ = 2 GeV.
pub const MASS_DOWN_EV: f64 = 4.70e6; // eV/c²
pub const MASS_DOWN_UNCERTAINTY_EV: f64 = 0.07e6; // eV/c², CL = 90%

/// PDG 2026, summary table QUARKS; block Q123SM: 92.9 ± 0.7 MeV, CL = 90%.
/// MS-bar scheme, μ = 2 GeV.
pub const MASS_STRANGE_EV: f64 = 92.9e6; // eV/c²
pub const MASS_STRANGE_UNCERTAINTY_EV: f64 = 0.7e6; // eV/c², CL = 90%

/// PDG 2026, summary table QUARKS; block Q004M: 1.2729 ± 0.0045 GeV,
/// CL = 90%. MS-bar scheme, running mass m̄c(m̄c).
pub const MASS_CHARM_EV: f64 = 1.2729e9; // eV/c²
pub const MASS_CHARM_UNCERTAINTY_EV: f64 = 0.0045e9; // eV/c², CL = 90%

/// PDG 2026, summary table QUARKS; block Q005M: 4.186 ± 0.006 GeV, CL = 90%.
/// MS-bar scheme, running mass m̄b(m̄b).
pub const MASS_BOTTOM_EV: f64 = 4.186e9; // eV/c²
pub const MASS_BOTTOM_UNCERTAINTY_EV: f64 = 0.006e9; // eV/c², CL = 90%
/// PDG 2026, listing Q007, block Q007TP: 172.60 ± 0.27 GeV (S = 1.5). Direct
/// measurements: Monte Carlo generator mass, usually interpreted as the pole
/// mass, with a theoretical uncertainty that is hard to quantify.
pub const MASS_TOP_EV: f64 = 172.60e9; // eV/c²
pub const MASS_TOP_UNCERTAINTY_EV: f64 = 0.27e9; // eV/c²

/// PDG 2026, listing S003, block S003M: 0.51099895069 ± 0.00000000016 MeV.
/// CODATA 2022 (NIST, "mec2mev"): same value, same uncertainty.
pub const MASS_ELECTRON_EV: f64 = 0.51099895069e6; // eV/c²
pub const MASS_ELECTRON_UNCERTAINTY_EV: f64 = 0.00000000016e6; // eV/c²

/// PDG 2026, listing S004, block S004M: 105.6583755 ± 0.0000023 MeV.
/// CODATA 2022 (NIST, "mmuc2mev"): same value, same uncertainty.
pub const MASS_MUON_EV: f64 = 105.6583755e6; // eV/c²
pub const MASS_MUON_UNCERTAINTY_EV: f64 = 0.0000023e6; // eV/c²

/// PDG 2026, listing S035, block S035M: 1776.93 ± 0.09 MeV.
pub const MASS_TAU_EV: f64 = 1776.93e6; // eV/c²
pub const MASS_TAU_UNCERTAINTY_EV: f64 = 0.09e6; // eV/c²

/// PDG 2026, listing S066, block S066MAE: < 0.45 eV, CL = 90%. Limit measured
/// on the antineutrino; the direct limit on the neutrino is < 27 eV (S066MNE).
pub const MASS_LIMIT_ELECTRON_NEUTRINO_EV: f64 = 0.45; // eV/c²

/// PDG 2026, listing S066, block S066MNM: < 0.19 MeV, CL = 90%. The limit
/// is on the square root of the effective m², a sum over mass eigenstates.
pub const MASS_LIMIT_MUON_NEUTRINO_EV: f64 = 0.19e6; // eV/c²

/// PDG 2026, listing S066, block S066MNT: < 18.2 MeV, CL = 95%. The limit
/// is on the square root of the effective m², a sum over mass eigenstates.
pub const MASS_LIMIT_TAU_NEUTRINO_EV: f64 = 18.2e6; // eV/c²

/// PDG 2026, listing S000, block S000M: < 1×10⁻¹⁸ eV. The listing gives no
/// confidence level.
pub const MASS_LIMIT_PHOTON_EV: f64 = 1e-18; // eV/c²

// Gluon: PDG 2026, listing G021, zero mass ("Theoretical value"). No constant:
// the listing has no numerical experimental limit (it states that a mass of a
// few MeV may not be precluded).

/// PDG 2026, listing S043, block S043M: 80.3625 ± 0.0077 GeV, average without
/// the CDF 2022 measurement. Breit-Wigner with mass-dependent width.
pub const MASS_W_EV: f64 = 80.3625e9; // eV/c²
pub const MASS_W_UNCERTAINTY_EV: f64 = 0.0077e9; // eV/c²

/// PDG 2026, listing S044, block S044M: 91.1879 ± 0.0020 GeV. Breit-Wigner with
/// mass-dependent width (34 MeV above the real part of the pole position).
pub const MASS_Z_EV: f64 = 91.1879e9; // eV/c²
pub const MASS_Z_UNCERTAINTY_EV: f64 = 0.0020e9; // eV/c²

/// PDG 2026, listing S126, block S126M: 125.13 ± 0.11 GeV (S = 1.5).
pub const MASS_HIGGS_EV: f64 = 125.13e9; // eV/c²
pub const MASS_HIGGS_UNCERTAINTY_EV: f64 = 0.11e9; // eV/c²

// Flavor quantum numbers: PDG 2026, review 15 (Quark Model), Table 15.1.

pub const FLAVOR_UP: FlavorQuantumNumbers = FlavorQuantumNumbers {
    isospin_3_halves: 1,
    ..FlavorQuantumNumbers::ZERO
};
pub const FLAVOR_DOWN: FlavorQuantumNumbers = FlavorQuantumNumbers {
    isospin_3_halves: -1,
    ..FlavorQuantumNumbers::ZERO
};
pub const FLAVOR_STRANGE: FlavorQuantumNumbers = FlavorQuantumNumbers {
    strangeness: -1,
    ..FlavorQuantumNumbers::ZERO
};
pub const FLAVOR_CHARM: FlavorQuantumNumbers = FlavorQuantumNumbers {
    charm: 1,
    ..FlavorQuantumNumbers::ZERO
};
pub const FLAVOR_BOTTOM: FlavorQuantumNumbers = FlavorQuantumNumbers {
    bottomness: -1,
    ..FlavorQuantumNumbers::ZERO
};
pub const FLAVOR_TOP: FlavorQuantumNumbers = FlavorQuantumNumbers {
    topness: 1,
    ..FlavorQuantumNumbers::ZERO
};
