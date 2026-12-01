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
| ≈ (value) | Rounded mass on a tile, see the rounding rule below. | Usual mathematical sign | To be confirmed |
| < (value) | Upper limit on a mass. | PDG (S066, S000): "<" | Verified |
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
| (right-handed chirality) | T₃ of an antifermion: the antiparticle of a left-handed fermion is right-handed. | Halzen & Martin | To be confirmed |
| Charge conjugation | Operation that turns a particle into its antiparticle. The row states whether the two differ. | Griffiths; PDG (S004, S035, S043): "charge conjugates" | Verified ("charge conjugates"), to be confirmed (row label) |
| distinct antiparticle | The antiparticle differs from the particle. | None found; PDG (S044) only has "particle/antiparticle states" | No source |
| self-conjugate | The particle is its own antiparticle. | Griffiths; not found in the PDG listings read | To be confirmed |
| unknown (Dirac or Majorana) | It is not known whether the neutrino differs from its antiparticle (Dirac) or not (Majorana). | PDG (S066MNT): "Dirac or Majorana neutrinos"; "unknown": not found in the listings read | Verified (Dirac, Majorana), to be confirmed (unknown) |
| Elementary particles | Particles with no known internal structure; title of the section. | Griffiths (book title) | To be confirmed |
| Particles, Antiparticles | Filters. Self-conjugate species belong to both. | PDG (S044): "particle/antiparticle states" | Verified |
| All | Filter that keeps every tile. | User interface word | No source |
| e, eV/c², MeV/c², GeV/c² | Elementary charge and mass units. | CODATA; PDG | Verified |

## Flavor and color

These terms are in the data and in DESIGN.md, and are not displayed yet. "Review 15" is the PDG 2026 review *Quark Model*, "review 8" is *Naming Scheme for Hadrons*.

| Term | Definition | Source and wording | Status |
|---|---|---|---|
| Flavor quantum numbers | Additive quantum numbers of the quarks, with the sign of the electric charge of the quark; opposite for antiquarks. | Review 15: "The convention is that the quark flavor […] has the same sign as its charge" | Verified |
| I₃ | Third component of isospin: +1/2 for u, −1/2 for d, 0 for the others. Distinct from the weak isospin T₃. | Review 8: "I₃"; review 15, Table 15.1: "I_z – isospin z-component" | Verified |
| Strangeness | −1 for s, +1 for the strange antiquark, 0 for the other quarks. | Review 15, Table 15.1: "strangeness" | Verified |
| Charm | +1 for c, −1 for the charm antiquark, 0 for the other quarks. | Review 15, Table 15.1: "charm" | Verified |
| Bottomness | −1 for b, +1 for the bottom antiquark, 0 for the other quarks. | Review 15, Table 15.1: "bottomness" | Verified |
| Topness | +1 for t, −1 for the top antiquark, 0 for the other quarks. | Review 15, Table 15.1: "topness" | Verified |
| Color singlet | Representation without color charge; physical states are color singlets. | Review 15: "its physical states are color singlets" | Verified |
| Color octet | Representation of the gluon. | PDG, gluon (summary tables): "SU(3) color octet" | Verified |
| Color triplet, antitriplet | Representations of quarks and antiquarks. | Halzen & Martin | To be confirmed |
| Dynkin labels (p, q) | Pair of integers that identifies an SU(3) representation; its dimension is (p+1)(q+1)(p+q+2)/2. | Usual in group theory, no textbook read | To be confirmed |

**Symbols.** The PDG uses S, C, B and T for strangeness, charm, bottomness and topness. These letters also denote spin, C-parity, baryon number and tetraquarks (T), and T₃ is the weak isospin. The project writes the full names instead and invents no symbol. Unambiguous PDG symbols are kept: Q, I₃, J, P, and C-parity inside J^PC.

## Values on tiles

Three unlabeled lines, always in this order: mass, electric charge (Q) in multiples of e, spin. They come from the same data as the details panel.

**Mass rounding rule**, the same for every particle:
1. The unit is the one used in the details panel.
2. The value is rounded to 4 significant digits.
3. It never has more decimals than the published value, so a mass published with fewer digits is not extended (2.16 MeV/c², 92.9 MeV/c²).
4. Measured masses are preceded by "≈", upper limits by "<". A theoretical zero is written "0".

The full value, the uncertainty, the scheme, the confidence level and the CPT assumption are only in the details panel. On the electron neutrino, muon antineutrino and tau antineutrino tiles, the limit is the one measured on the other state.

## Names and symbols

- Symbols: PDG listing headings for e, μ, τ, γ, g, Z, H (**verified**). u, d, c, s, t, b, νe, νμ, ντ: usual notation, listing headings not recorded (**to be confirmed**).
- **Exception: W⁺.** The PDG listing heading (S043) is "W". The display uses "W⁺ boson" and "W⁺", because the displayed values (Q = +1, T₃ = +1) are those of the W⁺. The W⁻ is its antiparticle.
- Antiparticle symbols: ū, d̄, s̄, c̄, b̄ (S044), e⁺ (S003), μ⁺ (S004), τ⁺ (S035), W⁻ (S043) and ν̄ (S066) are printed by the PDG (**verified**). t̄ and the flavor subscripts of ν̄μ and ν̄τ were not found in the listings read (**to be confirmed**).
- Antiparticle names: Up antiquark, Down antiquark, Charm antiquark, Strange antiquark, Top antiquark, Bottom antiquark, Positron, Antimuon, Antitau, Electron antineutrino, Muon antineutrino, Tau antineutrino, W⁻ boson. None of these words was found in the PDG listings read; standard English literature (Griffiths) (**to be confirmed**).
- Names: "Photon" and "Gluon" are PDG headings, "γ (photon)" (S000) and "g (gluon)" (G021) (**verified**). Up quark, Down quark, Charm quark, Strange quark, Top quark, Bottom quark, Electron, Muon, Tau, Electron neutrino, Muon neutrino, Tau neutrino, Z boson, W⁺ boson, Higgs boson: standard English literature (Griffiths) (**to be confirmed**).

## Code fields

| Field or type | Scientific term | Reference |
|---|---|---|
| `Statistics` (`Fermion`, `Boson`) | Quantum statistics | Fermion, Boson |
| `ParticleType` (`Quark`, `Lepton`, `GaugeBoson`, `ScalarBoson`), `particle_type` | Quark, lepton, gauge boson, scalar boson. The word "type" itself has **no source**; it is not displayed. | Labels above |
| `generation` | Generation (0 = not applicable, storage convention) | Generation |
| `electric_charge_thirds` | Electric charge, in thirds of e | Electric charge (Q) |
| `spin_halves` | Spin, in halves | Spin |
| `weak_isospin_t3_halves` | T₃, in halves; no value if the species is not a T₃ eigenstate | Weak isospin T₃ |
| `baryon_number_thirds` | Baryon number, in thirds | Baryon number |
| `lepton_number` | Lepton number | Lepton number |
| `FlavorQuantumNumbers`, `flavor` | Flavor quantum numbers of a quark | Flavor and color below |
| `isospin_3_halves` | I₃, in halves | Flavor and color below |
| `strangeness`, `charm`, `bottomness`, `topness` | Strangeness, charm, bottomness, topness | Flavor and color below |
| `ColorRepresentation`, `color` (`Singlet`, `Triplet`, `Antitriplet`, `Octet`) | SU(3) color representation | Flavor and color below |
| `dynkin_labels`, `dimension` | Dynkin labels and dimension of a representation | Flavor and color below |
| `conjugate` | Antiparticle value: opposite flavor, conjugate representation | Antiparticles |
| `mass`, `Mass`, `value_ev` | Mass, in eV/c² | Mass |
| `Measured`, `uncertainty_ev` | Measured value and uncertainty | ± |
| `UpperLimit`, `limit_ev` | Upper limit | PDG limits (S066) |
| `confidence_level_percent` | Confidence level | CL |
| `measured_on_antiparticle` | State on which the limit was measured; CPT symmetry is assumed for the other one | assumption: CPT symmetry |
| `ChargeConjugation`, `charge_conjugation` (`DistinctAntiparticle`, `SelfConjugate`, `Unknown`) | Charge conjugation | Charge conjugation and its three values |
| `is_anti` | Antiparticle | Antiparticles |
| `SelfConjugateSpecies` (error) | Self-conjugate | self-conjugate |
| `ParticleSpecies` (former `Particle`), `SPECIES` | Particle species | No source for the exact type name |
| `TheoreticalZero`, `experimental_limit_ev` | Theoretical zero mass, experimental limit | 0 (theoretical) |
| `MassScheme`, `scheme` (`MsBar2Gev`, `MsBarCharm`, `MsBarBottom`, `DirectMeasurement`) | Mass scheme. `DirectMeasurement` is a measurement method, not a scheme in the strict sense. | Schemes above |

Technical fields, with **no scientific source** because they do not describe physics: `name`, `symbol`, `symbol_subscript`, `unit` and `MassUnit`, `decimals`, `pdg_label`, `note`, `Particle` (one state of a species), `AntiparticleName`, `ParticleFilter`, `ParticleError`; in the display: `TileContent`, `DetailsContent`, `DetailRow`, `Selection`, `accent`, `rows`, `lines`, `corner_lines`.

## Reservations about values

- **Higgs T₃ (—)**: no value is given. The physical H boson is not a T₃ eigenstate: it is formed from the neutral component of the doublet and its conjugate. Halzen & Martin, **to be confirmed**.
- **Quark uncertainties**: those of the listings; their interpretation as 1 standard deviation is a deduction.
- **Antiparticle masses**: taken equal to the particle masses (CPT symmetry). PDG tests: (m_e+ − m_e−)/m_average < 8×10⁻⁹, CL = 90% (S003DM); (m_τ+ − m_τ−)/m_average < 2.8×10⁻⁴, CL = 90% (S035MDF); m_W+ − m_W− = −0.029 ± 0.028 GeV (S043MD). No mass test was found for the muon; the quark listings were not checked.
- **Neutrino limits**: the PDG does not state whether the muon-based and tau-based limits apply to ν, ν̄ or both; the display follows the printed label "ν MASS". Footnotes restrict limits to Dirac neutrinos (S066MNM: "For Dirac neutrinos only."; S066MNT: "limit for a Dirac neutrino").
- **Lepton number of neutrinos**: if neutrinos are Majorana particles, lepton number is not conserved and ±1 is a convention.
- **Gluon**: self-conjugate as a species, not for an individual color state.
- **Charge conjugation of chiral fermions**: charge conjugation alone does not change chirality; the operation relating a left-handed fermion to its right-handed antifermion is CP. The row uses the usual particle-antiparticle meaning.
