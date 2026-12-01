# NOMENCLATURE.md: terms and sources

Every displayed label and every field of the code is listed here.

**Sources**
- **PDG**: Particle Data Group, *Review of Particle Physics*, 2026 edition, Int. J. Mod. Phys. A 41, 2630011 (2026). Listings read on pdglive.lbl.gov, identifier in parentheses.
- **CODATA**: CODATA 2022, physics.nist.gov.
- **Griffiths**: D. Griffiths, *Introduction to Elementary Particles*.
- **Halzen & Martin**: F. Halzen, A. D. Martin, *Quarks and Leptons*.

**Status**
- **Verified**: read in the stated source. Text in quotation marks is the source wording.
- **To be confirmed**: usual term, cited from memory; the textbook has not been re-read, the page is still to be added.
- **No source**: reported, to be decided.

## Displayed labels

| Label | Definition | Source and wording | Status |
|---|---|---|---|
| Fermion | Particle with half-integer spin (Fermi-Dirac statistics). | Griffiths | To be confirmed |
| Boson | Particle with integer spin (Bose-Einstein statistics). | Griffiths | To be confirmed |
| Quark | Elementary fermion carrying color charge. | PDG (Q123, Q004, Q005, Q007); definition: Griffiths | To be confirmed (definition) |
| Lepton | Elementary fermion without color charge. | Griffiths | To be confirmed |
| Gauge boson | Spin-1 boson that carries an interaction (γ, g, Z, W). | Halzen & Martin | To be confirmed |
| Scalar boson | Spin-0 boson (H). | Halzen & Martin | To be confirmed |
| Generation | Rank (1 to 3) of a group of two quarks and two leptons; not applicable to bosons. | Griffiths | To be confirmed |
| Electric charge (Q) | Electric charge, in multiples of e. | Griffiths; e: CODATA | To be confirmed |
| Spin | Intrinsic angular momentum, in units of ħ. | Griffiths | To be confirmed |
| Mass | Mass of the particle, in eV/c² and multiples. | PDG (listings given in `constants.rs`) | Verified |
| ± (value) | Uncertainty published with the value. | PDG, same listings | Verified |
| MS-bar, μ = 2 GeV | Modified minimal subtraction scheme, at the renormalization scale 2 GeV. | PDG (Q123SM): "renormalization scale of μ = 2 GeV" | Verified |
| m̄c(m̄c), MS-bar | Running charm mass at the scale of its own mass. | PDG (Q004M): "'running' mass"; barred notation: usual | Verified (scheme), to be confirmed (notation) |
| m̄b(m̄b), MS-bar | Running bottom mass at the scale of its own mass. | PDG (Q005M); barred notation: usual | Verified (scheme), to be confirmed (notation) |
| direct measurements | Top mass obtained from direct measurements. | PDG (Q007, Q007TP) | Verified |
| ν̄ MASS (electron based) | Limit obtained on the electron antineutrino. | PDG (S066MAE): "ν̄ MASS (electron based)" | Verified |
| ν MASS (muon based) | Limit on the muon neutrino. | PDG (S066MNM): "ν MASS (muon based)" | Verified |
| ν MASS (tau based) | Limit on the tau neutrino. | PDG (S066MNT): "ν MASS (tau based)" | Verified |
| CL | Confidence level. | PDG (S066): "CL" | Verified |
| assumption: CPT symmetry | A particle and its antiparticle have the same mass; allows the ν̄e limit to be applied to νe. | Griffiths | To be confirmed |
| 0 (theoretical) | Zero mass according to theory. | PDG, gluon (G021): "Mass m = 0.", "Theoretical value." For the photon, the listing read (S000) only gives the limit. | Verified (gluon), to be confirmed (photon) |
| experimental limit | Measured upper bound on the photon mass; no CL in the listing. | PDG (S000M) | Verified (value), to be confirmed (wording) |
| Baryon number | +1/3 per quark, −1/3 per antiquark. | Griffiths | To be confirmed |
| Lepton number | +1 per lepton, −1 per antilepton; the flavor follows from the generation. | Griffiths | To be confirmed |
| Weak isospin T₃ | Third component of weak isospin. | Halzen & Martin | To be confirmed |
| (left-handed chirality) | T₃ of the left-handed component of a fermion; the right-handed component has T₃ = 0. Absent for bosons. | Halzen & Martin | To be confirmed |
| e, eV/c², MeV/c², GeV/c² | Elementary charge and mass units. | CODATA; PDG | Verified |

## Names and symbols

- Symbols: PDG listing headings for e, μ, τ, γ, g, Z, H (**verified**). u, d, c, s, t, b, νe, νμ, ντ: usual notation, listing headings not recorded (**to be confirmed**).
- **Exception: W⁺.** The PDG listing heading (S043) is "W". The card uses "W⁺ boson" and "W⁺", because the displayed values (Q = +1, T₃ = +1) are those of the W⁺. The W⁻ is its antiparticle.
- Names: "Photon" and "Gluon" are PDG headings, "γ (photon)" (S000) and "g (gluon)" (G021) (**verified**). Up quark, Down quark, Charm quark, Strange quark, Top quark, Bottom quark, Electron, Muon, Tau, Electron neutrino, Muon neutrino, Tau neutrino, Z boson, W⁺ boson, Higgs boson: standard English literature (Griffiths) (**to be confirmed**).

## Code fields

| Field or type | Scientific term | Reference |
|---|---|---|
| `Statistics` (`Fermion`, `Boson`) | Quantum statistics | Fermion, Boson |
| `ParticleType` (`Quark`, `Lepton`, `GaugeBoson`, `ScalarBoson`), `particle_type` | Quark, lepton, gauge boson, scalar boson. The word "type" itself has **no source**; it is not displayed. | Labels above |
| `generation` | Generation (0 = not applicable, storage convention) | Generation |
| `electric_charge_thirds` | Electric charge, in thirds of e | Electric charge (Q) |
| `spin_halves` | Spin, in halves | Spin |
| `weak_isospin_t3_halves` | T₃, in halves | Weak isospin T₃ |
| `baryon_number_thirds` | Baryon number, in thirds | Baryon number |
| `lepton_number` | Lepton number | Lepton number |
| `mass`, `Mass`, `value_ev` | Mass, in eV/c² | Mass |
| `Measured`, `uncertainty_ev` | Measured value and uncertainty | ± |
| `UpperLimit`, `limit_ev` | Upper limit | PDG limits (S066) |
| `confidence_level_percent` | Confidence level | CL |
| `cpt_assumed` | CPT symmetry assumed | assumption: CPT symmetry |
| `TheoreticalZero`, `experimental_limit_ev` | Theoretical zero mass, experimental limit | 0 (theoretical) |
| `MassScheme`, `scheme` (`MsBar2Gev`, `MsBarCharm`, `MsBarBottom`, `DirectMeasurement`) | Mass scheme. `DirectMeasurement` is a measurement method, not a scheme in the strict sense. | Schemes above |

Technical fields, with **no scientific source** because they do not describe physics: `name`, `symbol`, `symbol_subscript`, `unit` and `MassUnit`, `decimals`, `pdg_label`, `PARTICLES`, `Particle`.

## Reservations about values

- **Higgs T₃ (−1/2)**: value of the neutral component of the doublet; the physical H boson is not a T₃ eigenstate. **To be confirmed.**
- **Quark uncertainties**: those of the listings; their interpretation as 1 standard deviation is a deduction.
