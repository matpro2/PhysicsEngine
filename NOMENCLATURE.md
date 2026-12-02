# NOMENCLATURE.md: terms and sources

Every displayed label and every field of the code is listed here.

**Sources**
- **PDG**: Particle Data Group, *Review of Particle Physics*, 2026 edition, Int. J. Mod. Phys. A 41, 2630011 (2026). Listings read on pdglive.lbl.gov, identifier in parentheses. "Review N" is the review of that number (PDF files of pdg.lbl.gov/2026/reviews): 1 Physical Constants, 8 Naming Scheme for Hadrons, 9 Quantum Chromodynamics, 10 Electroweak Model, 11 Higgs Boson, 13 CP Violation, 14 Neutrino Masses, 15 Quark Model, 45 Monte Carlo Numbering, 48 SU(n) Multiplets, 60 Quark Masses, 61 Top Quark, 78 Heavy Non-qq̄ Mesons, 83 Pentaquarks, 92 Grand Unified Theories. *Tests of Conservation Laws* has no number.
- **CODATA**: CODATA 2022, physics.nist.gov.
- **Griffiths**: D. Griffiths, *Introduction to Elementary Particles*.
- **Halzen & Martin**: F. Halzen, A. D. Martin, *Quarks and Leptons*.

**Status**
- **Verified**: read in the stated source. Text in quotation marks is the source wording.
- **To be confirmed**: not found in the PDG 2026 documents, or found with a different wording. The alternative source is cited from memory and has not been re-read.
- **No source**: reported, to be decided.

## Displayed labels

| Label | Definition | Source and wording | Status |
|---|---|---|---|
| Fermion | Particle with half-integer spin (Fermi-Dirac statistics). | Review 11, 11.1: "all fermions (quarks and leptons)"; review 15, 15.2: "fermions with spin 1/2". The definition by half-integer spin was not found; alternative: Griffiths | Verified (term), to be confirmed (definition) |
| Boson | Particle with integer spin (Bose-Einstein statistics). | Review 15, 15.1: "bosons"; review 11, 11.1: "Higgs boson". The definition by integer spin was not found; alternative: Griffiths | Verified (term), to be confirmed (definition) |
| Quark | Elementary fermion carrying color charge. | Review 15, 15.2: "strongly interacting fermions with spin 1/2"; review 9, 9.1: "quarks come in three 'colors.'" | Verified |
| Lepton | Elementary fermion without color charge. | Review 11, 11.1: "quarks and leptons"; review 14, 14.1, for neutrinos: "fermions that do not have strong nor electromagnetic interactions". General definition not found; alternative: Griffiths | Verified (term), to be confirmed (definition) |
| Gauge boson | Spin-1 boson that carries an interaction (γ, g, Z, W). | Review 10, 10.1: "gauge bosons"; review 14, 14.1: "forces mediated by spin-1 particles"; summary table "GAUGE AND HIGGS BOSONS" | Verified |
| Scalar particle | Spin-0 elementary particle (H). Replaces "Scalar boson". | Review 11, 11.1: "fundamental scalar particle"; section 11.3.9: "spin-0" | Verified |
| Generation | Rank (1 to 3) of a group of two quarks and two leptons; not applicable to bosons. | Review 15, 15.2: "three generations of quarks"; review *Tests of Conservation Laws*, section 1: "three generations of fermions". The PDG also writes "family" (review 10, 10.1: "three sequential fermion families") | Verified |
| Electric charge (Q) | Electric charge, in multiples of e. | Review 15, Table 15.1: "Q – electric charge", "in units of the elementary charge e" (15.2) | Verified |
| Spin | Intrinsic angular momentum, in units of ħ. | Review 15, 15.2: "spin 1/2". The definition in units of ħ was not found; alternative: Griffiths | Verified (term), to be confirmed (definition) |
| Mass | Mass of the particle, in eV/c² and multiples. | PDG (listings given in `constants.rs`) | Verified |
| ± (value) | Uncertainty published with the value. | PDG, same listings; quarks u, d, s, c, b: summary table QUARKS, "CL = 90%" | Verified |
| ≈ (value) | Rounded mass on a tile, see the rounding rule below. | Review 10, 10.1: "v = […] ≈ 246 GeV" | Verified |
| < (value) | Upper limit on a mass. | PDG (S066, S000): "<" | Verified |
| MS-bar, μ = 2 GeV | Modified minimal subtraction scheme, at the renormalization scale 2 GeV. | PDG (Q123SM): "renormalization scale of μ = 2 GeV" | Verified |
| m̄c(m̄c), MS-bar | Running charm mass at the scale of its own mass. | Listing c quark (Q004M): "'running' mass m_c (µ = m_c) in the MS scheme"; review 60, 60.6.1 and 60.6.2: "m_c(m_c)". Text extraction shows no overline, neither on m nor on MS | Verified (scheme), to be confirmed (overline) |
| m̄b(m̄b), MS-bar | Running bottom mass at the scale of its own mass. | Listing b quark (Q005M): "'running mass' m_b(µ = m_b) in the MS scheme"; review 60, 60.6.1 and 60.6.2: "m_b(m_b)". Text extraction shows no overline, neither on m nor on MS | Verified (scheme), to be confirmed (overline) |
| direct measurements | Top mass obtained from direct measurements. | PDG (Q007, Q007TP) | Verified |
| ν̄ MASS (electron based) | Limit obtained on the electron antineutrino. | PDG (S066MAE): "ν̄ MASS (electron based)" | Verified |
| ν MASS (muon based) | Limit on the muon neutrino. | PDG (S066MNM): "ν MASS (muon based)" | Verified |
| ν MASS (tau based) | Limit on the tau neutrino. | PDG (S066MNT): "ν MASS (tau based)" | Verified |
| CL | Confidence level. | PDG (S066): "CL" | Verified |
| assumption: CPT symmetry | A particle and its antiparticle have the same mass; allows the ν̄e limit to be applied to νe. | Review *Tests of Conservation Laws*, section 3: "CPT symmetry implies the equality of the masses and widths of a particle and its antiparticle"; listing S066MNE: the masses "can be different for a Dirac neutrino in the absence of CPT invariance" | Verified |
| 0 (theoretical) | Zero mass according to theory. | Gluon (G021): "Mass m = 0. Theoretical value." Photon, review 11, 11.2.1: "the photon, remains massless" | Verified |
| experimental limit | Measured upper bound on the photon mass; no CL in the listing. | Value: S000M. Wording, review *Tests of Conservation Laws*, introduction: "experimental limits" | Verified |
| Baryon number | +1/3 per quark, −1/3 per antiquark. | Review 15, 15.2: "Quarks have the additive baryon number 1/3, antiquarks –1/3" | Verified |
| Lepton number | +1 per lepton, −1 per antilepton; the flavor follows from the generation. | Review *Tests of Conservation Laws*, section 6: "total lepton number L = L_e + L_µ + L_τ". The values +1 and −1 were not found; alternative: Griffiths | Verified (term), to be confirmed (values) |
| Weak isospin T₃ | Third component of weak isospin. | Review 10, 10.1, Eq. 10.7: "T_i^3 […] is the third component of the weak isospin of fermion i", with +1/2, −1/2 and "zero for right-handed fields" | Verified |
| (left-handed) | T₃ of the left-handed component of a fermion; the right-handed component has T₃ = 0. Absent for bosons. Replaces "(left-handed chirality)". | Values: review 10, 10.1, Eq. 10.7. Wording: "left-handed u_i" (10.1), "left-handed component of the fermion" (review 14, 14.1) | Verified |
| (right-handed) | T₃ of an antifermion: the antiparticle of a left-handed fermion is right-handed. Replaces "(right-handed chirality)". | Review 13, introduction: "a left-handed electron […] is transformed under CP into a right-handed positron" | Verified |
| SU(3) color representation | Representation of the particle under the SU(3) color group: 1, 3, 3̄ or 8. | Gluon (G021): "SU(3) color octet"; review 9, 9.1: "in the fundamental representation of the SU(3) color group". The whole expression was not found | Verified (terms), to be confirmed (whole expression) |
| Charge conjugation | Operation that turns a particle into its antiparticle. The row states whether the two differ. | Review 13, introduction: "Under C, particles and antiparticles are interchanged, by conjugating all internal quantum numbers"; *Tests of Conservation Laws*, section 1: "Charge conjugation (C)" | Verified |
| distinct antiparticle | The antiparticle differs from the particle. | Different wording and context, review 45 (Monte Carlo numbering), about hypothetical particles: "where there is a distinct new antiparticle" | No source |
| self-conjugate | The particle is its own antiparticle. | Review *Tests of Conservation Laws*, section 1: "neutral (self-conjugate) particles"; review 13: "their own antiparticles" | Verified |
| unknown (Dirac or Majorana) | It is not known whether the neutrino differs from its antiparticle (Dirac) or not (Majorana). | Review 14, 14.9: oscillations "give us no information on whether they are Dirac or Majorana particles". The word "unknown" was not found | Verified (statement), to be confirmed (wording) |
| Elementary particles | Particles with no known internal structure; title of the section. | Review 11, 11.1: "the known elementary particles" | Verified |
| Particles, Antiparticles | Filters. Self-conjugate species belong to both. | PDG (S044): "particle/antiparticle states" | Verified |
| All | Filter that keeps every tile. | User interface word | No source |
| e, eV/c², MeV/c², GeV/c² | Elementary charge and mass units. | CODATA; PDG | Verified |

## Flavor and color

These terms are in the data and in DESIGN.md. Only the color representation (1, 3, 3̄, 8) is displayed. "Review 15" is the PDG 2026 review *Quark Model*, "review 8" is *Naming Scheme for Hadrons*.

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
| Fundamental representation (3), its conjugate (3̄) | Color representations of quarks and antiquarks. Replaces "color triplet, antitriplet". | Review 9, 9.1: quarks are "in the fundamental representation of the SU(3) color group"; review 48, 48.1, for flavor SU(n): the quark and antiquark multiplets "are conjugate to one another". The exact phrase "conjugate of the fundamental representation" was not found | Verified (terms) |
| Multiplet labels (α, β) | Pair of nonnegative integers that identifies an SU(3) multiplet; the number of particles is (α+1)(β+1)(α+β+2)/2; conjugation swaps the labels. Replaces "Dynkin labels (p, q)". | Review 48, 48.1: "Multiplet labels"; Eq. 48.2 | Verified |
| 1, 3, 3̄, 8 | Symbols of the color representations, by number of states. | Review 15, Eq. 15.23 (3 ⊗ 3 = 6 ⊕ 3̄), 15.27 (10 ⊕ 8 ⊕ 8 ⊕ 1), for flavor SU(3) | Verified (notation) |

**Symbols.** The PDG uses S, C, B and T for strangeness, charm, bottomness and topness. These letters also denote spin, C-parity, baryon number and tetraquarks (T), and T₃ is the weak isospin. The project writes the full names instead and invents no symbol. Unambiguous PDG symbols are kept: Q, I₃, J, P, and C-parity inside J^PC.

## Combinations of quarks

Not displayed yet. Rules and reservations: DESIGN.md, section 6.2.

| Term | Definition | Source and wording | Status |
|---|---|---|---|
| Constituent | Quark or antiquark of a combination. | Review 15, 15.2: "constituent quarks and antiquarks" | Verified |
| Quark content | Quarks and antiquarks of a combination, as generated. | Review 8, 8.5, rule 5: "quark content label" | Verified |
| Minimal quark content | Quark content without the pairs uū, dd̄, ss̄ that the isospin does not require (rule: DESIGN.md, 6.2). | Review 8, introduction: "minimal quark content—the smallest combination of quarks required to produce a color singlet […]" | Verified (term); the removal rule is deduced from it |
| Light unflavored | Meson whose minimal content is written qq̄. | Review 8, 8.1: "light unflavored"; "Their minimal quark content is denoted qq̄" | Verified |
| Meson | Minimal content of one quark and one antiquark. | Review 15, 15.3: "Mesons have baryon number B = 0. In the quark model, they are qq̄ bound states". The PDG also calls a tetraquark a meson (review 8, 8.5) | Verified |
| Baryon | Minimal content of three quarks, or three antiquarks (negative baryon number). | Review 15, 15.5: "Baryons are fermions with baryon number B = 1"; "Baryons: qqq states". The PDG also calls a pentaquark a baryon, and writes "antibaryons" (review 8, 8.5) | Verified |
| Tetraquark | Minimal content of two quarks and two antiquarks. | Review 8, 8.5, rule 1 | Verified |
| Pentaquark | Minimal content of four quarks and one antiquark, or the opposite. | Review 8, 8.5, rule 1. No separate term was found for the antiparticle | Verified |
| Category from 6 minimal constituents | None. | "hexaquark" and "dibaryon" were not found in reviews 8 and 15. Review 78 writes "six-quark, 'baryonium'" for qqqq̄q̄q̄ only | No source |
| Gell-Mann-Nishijima formula | Q = I₃ + (baryon number + strangeness + charm + bottomness + topness) / 2. | Review 15, 15.2, Eq. 15.1: "generalized Gell-Mann-Nishijima formula" | Verified |
| ℓ (L) | Orbital angular momentum of the qq̄ system. | Review 15, 15.3: "orbital angular momentum" | Verified |
| s (S) | Spin of the qq̄ system: 0 (antiparallel quark spins) or 1 (parallel). | Review 15, 15.3 | Verified |
| n | Principal quantum number, 1 without radial excitation. | Review 15, 15.3: "Radial excitations are denoted by the principal quantum number n" | Verified |
| J | Spin of the hadron. | Review 15, 15.3: "The meson spin J"; review 8, 8.4: "their spin J and parity P" | Verified |
| Parity (P), C-parity (C), G-parity (G) | Signs +1 or −1; rules in DESIGN.md, 6.2. | Review 15, 15.3: "parity P", "C-parity", "G-parity" | Verified |
| Isospin (I) | Isospin, in the data in halves. | Review 15, Table 15.1: "I – isospin" | Verified |
| f, f′ | The two I = 0 members of a light nonet, for any J^PC. | Review 15, after Table 15.4: "generic names […] for the I = 0 members of the light quark nonets"; Eq. 15.5 and 15.6. The text extraction drops the prime of f′ | Verified |
| Isovector | I = 1 member. | Review 15, 15.3: "For the isovector a" | Verified |
| Nonet | The nine light mesons with the same n, ℓ, s, J. | Review 15: "light quark nonets" | Verified |
| Band, N | Baryons with the same number N of quanta of excitation. Not the number of constituents, also written N in DESIGN.md. | Review 15, 15.5.1: "bands that have the same number N of quanta of excitation" | Verified |
| Supermultiplet (D, L_N^P) | SU(6) ⊗ O(3) multiplet: D is the dimension of the SU(6) representation, L the "total quark orbital angular momentum", P the "total parity". | Review 15, 15.5.1 | Verified |
| 56, 70, 20 | Multiplets of the flavor-spin SU(6). | Review 15, Eq. 15.28 and 15.29 | Verified |
| S (baryons) | "net spin S of the quarks". | Review 15, after Eq. 15.29 | Verified |
| 10, 8, 1 | Flavor SU(3) multiplets of three light quarks: decuplet, octet, singlet. | Review 15, Eq. 15.27; "octet", "decuplet", "singlet" in 15.5.1 | Verified |
| 6, 3̄ | Flavor multiplets of the light pair of a baryon with one heavy quark. "Sextet" and "antitriplet" were not found. | Review 15, Eq. 15.33, for c. The use for b is deduced | Verified for c, to be confirmed for b |
| 10 bar, 6 bar, 3 | Conjugates, for antibaryons. | Deduced from the rules of conjugation (review 48, 48.1) | To be confirmed |
| Symmetric (S), mixed (M), antisymmetric (A) | Symmetry under interchange of any two quarks. | Review 15, 15.5.1: "symmetric, mixed-symmetry, or antisymmetric states under interchange of any two quarks" | Verified |
| Multiquark | Combination of 4 constituents or more. | Review 15, 15.4: "multiquark states"; review 78: "Multiquark color singlet states" | Verified |
| Nonstrange | u or d. | Review 15, 15.8: "nonstrange and strange quark content" | Verified |
| Compact, molecule, hadroquarkonia, triquark | Models of internal structure, cited in DESIGN.md and not computed. | Review 15, 15.4; review 78; review 83 ("diquarks and triquarks as building blocks of a compact pentaquark") | Verified |
| Isospin group | Combinations of the same classes of quarks and the same I₃. Project term. | DESIGN.md, 6.2 | No source |

## Values on tiles

Three unlabeled lines, always in this order: mass, electric charge (Q) in multiples of e, spin. They come from the same data as the details panel.

**Mass rounding rule**, the same for every particle:
1. The unit is the one used in the details panel.
2. The value is rounded to 4 significant digits.
3. It never has more decimals than the published value, so a mass published with fewer digits is not extended (2.16 MeV/c², 92.9 MeV/c²).
4. Measured masses are preceded by "≈", upper limits by "<". A theoretical zero is written "0".

The full value, the uncertainty, the scheme, the confidence level and the CPT assumption are only in the details panel. On the electron neutrino, muon antineutrino and tau antineutrino tiles, the limit is the one measured on the other state.

## Names and symbols

- Symbols: listing headings for e, μ, τ, γ, g, Z, H; summary table QUARKS for u, d, s, c, b, t; review 14 and review 45 for νe, νμ, ντ (**verified**).
- **Exception: W⁺.** The PDG listing heading (S043) is "W". The display uses "W⁺ boson" and "W⁺", because the displayed values (Q = +1, T₃ = +1) are those of the W⁺. The W⁻ is its antiparticle.
- Antiparticle symbols: ū, d̄, s̄, c̄, b̄ (S044), e⁺ (S003), μ⁺ (S004), τ⁺ (S035), W⁻ (S043) and ν̄ (S066) are printed by the PDG (**verified**). t̄: review 61, 61.1. ν̄e and ν̄μ: review 14, 14.6.2.1. ν̄τ: review 14, 14.6.4.2 and 14.7 (**verified**).
- Antiparticle names:
  - Positron: review 13, introduction; antineutrino: review 14, 14.2, with "electron neutrino and antineutrino" in 14.8; top antiquark: review 61, 61.2.3.2, "top-antiquark" (the usual form there is "antitop quark"; "Top antiquark" is kept by decision); W⁻: listing S043 (**verified**).
  - Different wording: "up-type antiquark" (review 13). Up, Down, Charm, Strange and Bottom antiquark as such were not found; "antiquark" is **verified** (review 9, 9.1). "Muon antineutrino" and "Tau antineutrino" in full were not found (**to be confirmed**; Griffiths).
  - Antimuon, Antitau: not found; "positive muons" occurs in the PDG (review 34), and "antilepton" in *Tests of Conservation Laws*, section 3 (**to be confirmed**; Griffiths).
- Names: "Photon" and "Gluon" are PDG headings, "γ (photon)" (S000) and "g (gluon)" (G021) (**verified**). Up quark and Down quark: review 60, Figure 60.2; Strange quark: review 60, 60.5.1; Charm quark: review 60, 60.6.2; Bottom quark: review 15, 15.5.1; Top quark: review 61; Electron: review 1, "electron mass"; Muon: *Tests of Conservation Laws*, section 5; Tau: same section, "tau leptons"; Electron neutrino: review 14, 14.5.1; Muon neutrino and Tau neutrino: review 14, 14.6.2.2; Z boson: review 10, 10.1; Higgs boson: review 11 (**verified**). "W boson" is verified (review 10); "W⁺ boson" is the exception above.

## Code fields

| Field or type | Scientific term | Reference |
|---|---|---|
| `Statistics` (`Fermion`, `Boson`) | Quantum statistics | Fermion, Boson |
| `ParticleType` (`Quark`, `Lepton`, `GaugeBoson`, `ScalarParticle`), `particle_type` | Quark, lepton, gauge boson, scalar particle. The word "type" itself has **no source**; it is not displayed. | Labels above |
| `generation` | Generation (0 = not applicable, storage convention) | Generation |
| `electric_charge_thirds` | Electric charge, in thirds of e | Electric charge (Q) |
| `spin_halves` | Spin, in halves | Spin |
| `weak_isospin_t3_halves` | T₃, in halves; no value if the species is not a T₃ eigenstate | Weak isospin T₃ |
| `baryon_number_thirds` | Baryon number, in thirds | Baryon number |
| `lepton_number` | Lepton number | Lepton number |
| `FlavorQuantumNumbers`, `flavor` | Flavor quantum numbers of a quark | Flavor and color above |
| `isospin_3_halves` | I₃, in halves | Flavor and color above |
| `strangeness`, `charm`, `bottomness`, `topness` | Strangeness, charm, bottomness, topness | Flavor and color above |
| `ColorRepresentation`, `color` (`Singlet`, `Fundamental`, `ConjugateFundamental`, `Octet`) | SU(3) color representation | Flavor and color above |
| `multiplet_labels`, `dimension`, `label` | Multiplet labels, number of states and symbol of a representation | Flavor and color above |
| `plus` | Sum of the flavor quantum numbers of the constituents | Flavor quantum numbers |
| `HadronCategory` (`Meson`, `Baryon`, `Tetraquark`, `Pentaquark`), `category` | Meson, baryon, tetraquark, pentaquark. The word "category" itself has **no source** | Combinations of quarks |
| `quark_content`, `constituent_count`, `max_constituents` (N) | Quark content, number of constituents and its maximum | Combinations of quarks |
| `satisfies_gell_mann_nishijima` | Gell-Mann-Nishijima formula | Combinations of quarks |
| `MinimalContent` (`LightUnflavored`, `Quarks`), `minimal_content` | Minimal quark content | Combinations of quarks |
| `MesonComposition` (`Quarks`, `NeutralIsovector`, `F`, `FPrime`), `composition` | Flavor composition of a meson: f, f′, isovector. The word "composition" itself has **no source** | Combinations of quarks |
| `MesonState`, `n`, `l`, `s`, `j`, `parity`, `c_parity`, `g_parity`, `isospin_halves` | n, ℓ, s, J, P, C, G, I | Combinations of quarks |
| `ExcitationLimits`, `l_max`, `n_max` | Largest ℓ and n | Combinations of quarks |
| `PermutationSymmetry` (`Symmetric`, `Mixed`, `Antisymmetric`) | Symmetry under interchange of two quarks | Combinations of quarks |
| `FlavorMultiplet` (`Decuplet`, `Octet`, `Singlet`, `Sextet`, `Triplet`, and `…Bar` for the conjugates) | 10, 8, 1, 6, 3 and conjugates. The names `Sextet` and `Triplet` have **no PDG source** for baryons; they are not displayed | Combinations of quarks |
| `Su6Multiplet` (`M56`, `M70`, `M20`) | 56, 70, 20 | Combinations of quarks |
| `BaryonState`, `band`, `spin_halves`, `j_halves`, `MAX_BAND` | N, S, J and the largest N | Combinations of quarks |
| `multiplicity` | Number of states with the same labels. Project term, **no source** | DESIGN.md, 6.1 |
| `ClassCounts` (`nonstrange`, `strange`, `charm`, `bottom`) | Numbers of quarks of each class. The word "class" has **no source** | DESIGN.md, 6.2 |
| `IsospinGroup`, `MultiquarkGroup` | Isospin group and its states | Combinations of quarks |
| `MultiquarkState`, `MAX_MULTIQUARK_L` | State with 4 constituents or more; largest L | Combinations of quarks |
| `StateMinimalContent` (`LightUnflavored`, `Quarks`) | Minimal quark content of a state | Combinations of quarks |
| `QuarkSystem` (`ground`, `excited`), `Representation`, `Weight` | Antisymmetric states of quarks, their representations and weights. "Representation": review 48 | DESIGN.md, 6.2 |
| `contains_color_singlet` | Color singlet | Flavor and color above |
| `electric_charge`, `baryon_number` (of a combination) | Electric charge and baryon number, as whole numbers | Labels above |
| `conjugate` | Antiparticle value: opposite flavor, conjugate representation | Antiparticles |
| `mass`, `Mass`, `value_ev` | Mass, in eV/c² | Mass |
| `Measured`, `uncertainty_ev` | Measured value and uncertainty | ± |
| `UpperLimit`, `limit_ev` | Upper limit | PDG limits (S066) |
| `confidence_level_percent` | Confidence level of a limit or of an uncertainty; no value if the source does not state it | CL |
| `measured_on_antiparticle` | State on which the limit was measured; CPT symmetry is assumed for the other one | assumption: CPT symmetry |
| `ChargeConjugation`, `charge_conjugation` (`DistinctAntiparticle`, `SelfConjugate`, `Unknown`) | Charge conjugation | Charge conjugation and its three values |
| `is_anti` | Antiparticle | Antiparticles |
| `SelfConjugateSpecies` (error) | Self-conjugate | self-conjugate |
| `ParticleSpecies` (former `Particle`), `SPECIES` | Particle species | No source for the exact type name |
| `TheoreticalZero`, `experimental_limit_ev` | Theoretical zero mass, experimental limit | 0 (theoretical) |
| `MassScheme`, `scheme` (`MsBar2Gev`, `MsBarCharm`, `MsBarBottom`, `DirectMeasurement`) | Mass scheme. `DirectMeasurement` is a measurement method, not a scheme in the strict sense. | Schemes above |

Technical fields, with **no scientific source** because they do not describe physics: `name`, `symbol`, `symbol_subscript`, `unit` and `MassUnit`, `decimals`, `pdg_label`, `note`, `Particle` (one state of a species), `AntiparticleName`, `ParticleFilter`, `ParticleError`, `FlavorCombination`, `GeneratedCombinations`, `GenerationError`, `ExcitationError`, `generate`, `meson_states`, `baryon_states`, `multiquark_states`, `hadron_quarks`; in the display: `TileContent`, `DetailsContent`, `DetailRow`, `Selection`, `accent`, `rows`, `lines`, `corner_lines`.

## Reservations about values

- **Higgs T₃ (—)**: no value is given. Review 11, 11.2.1, Eq. 11.3 to 11.5: the neutral part of the doublet is φ⁰ + ia⁰ and the physical Higgs field is the "real component (H)" (quotation **verified**). "Formed from the neutral component of the doublet and its conjugate" and "not a T₃ eigenstate" are deduced from it and are not written there (**to be confirmed**).
- **Quark uncertainties**: summary table QUARKS, "CL = 90%", for u, d, s, c and b. The top uncertainty has no confidence level there. Review 60, 60.4: the one-standard-deviation errors are multiplied by 1.645 for a 90% confidence interval (**verified**).
- **Antiparticle masses**: taken equal to the particle masses (CPT symmetry). PDG tests: (m_e+ − m_e−)/m_average < 8×10⁻⁹, CL = 90% (S003DM); (m_τ+ − m_τ−)/m_average < 2.8×10⁻⁴, CL = 90% (S035MDF); m_W+ − m_W− = −0.029 ± 0.028 GeV (S043MD). No mass test was found for the muon; the quark listings were not checked.
- **Neutrino limits**: the PDG states that each limit is on the square root of an effective m², a sum over mass eigenstates (S066MAE, S066MNM, S066MNT: "m² (eff)"; review *Neutrino Properties*). The muon-based value comes from π⁺ decay at rest, which produces a neutrino. The tau-based one uses τ decays. The PDG adds that "the possible distinction between ν and ν̄ properties is usually ignored elsewhere in these Listings" (S066MNE). The footnotes about Dirac neutrinos are attached to limits that the PDG does not use; an earlier version of this file applied them to the displayed limits by mistake.
- **Lepton number of neutrinos**: a Majorana mass term "breaks lepton number by two units" (review 14, 14.2), so ±1 is then a convention (**verified**).
- **Gluon**: self-conjugate as a species, not for an individual color state. Not found in the PDG (**to be confirmed**).
- **Charge conjugation of chiral fermions**: charge conjugation alone does not change chirality; the operation relating a left-handed fermion to its right-handed antifermion is CP (review 13, introduction, **verified**). The row uses the usual particle-antiparticle meaning.
