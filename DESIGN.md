# DESIGN.md: design

Living document. It is updated at each important decision.

## 1. Current goal

Display the fundamental particles and their raw parameters, in a polished and readable way, in a 2D window.

## 2. Scope

- 17 particle species (6 quarks, 6 leptons, photon, gluon, Z, W⁺, Higgs) and their 13 antiparticles: 30 tiles.
- One tile per particle or antiparticle, in an index. Clicking a tile opens its details. Interactions: section list, filters, tile selection, resizing and scrolling.

## 3. Data

Quantized quantities are exact, so they are stored as integers:

| Quantity | Storage |
|---|---|
| Electric charge (Q) | thirds of e |
| Spin | halves |
| Weak isospin T₃ | halves |
| Baryon number | thirds |
| Lepton number | integer |
| Generation | 1 to 3, 0 for bosons |
| I₃ | halves, quarks only |
| Strangeness, charm, bottomness, topness | integers, quarks only |
| Color | representation: 1 (singlet), 3 (fundamental), 3̄ (its conjugate), 8 (octet) |

The display converts them into an exact fraction (e.g. +2/3). Flavor quantum numbers are stored but not displayed yet.

- **Weak isospin T₃**: value of the left-handed component for fermions (the right-handed one has T₃ = 0). Higgs: no value, the physical H boson is not a T₃ eigenstate.
- **Charge conjugation**: each species has a distinct antiparticle, is self-conjugate (photon, gluon, Z, Higgs) or is unknown (neutrinos: Dirac or Majorana).
- **Antiparticle**: electric charge, baryon number, lepton number, flavor quantum numbers and T₃ change sign; mass and spin are identical. It cannot be created for a self-conjugate species. T₃ of an antifermion is that of its right-handed component.
- **Mass**: stored in eV/c² with its uncertainty, and its scheme for quarks. Source: Particle Data Group, 2026 edition. Neutrinos: upper limits. Photon and gluon: 0 (theoretical), with the experimental limit for the photon.

## 4. Architecture

- `src/lib.rs`, `src/particles/` and `src/hadrons/`: the data and the generation of combinations, with no dependency on the user interface. `hadrons/` reads `particles/`, never the other way around.
- `src/ui/`: the display. It reads the data, never the other way around.
- `src/main.rs`: opens the window.

## 5. Display

- 1400×900 window, resizable, dark theme.
- Left panel: list of sections. To add a section, add a variant to `Section` in `src/ui/navigation.rs`.
- Filters above the grid: All (default), Particles, Antiparticles. Self-conjugate species appear in all three.
- Order: each antiparticle right after its particle.
- Index: square tiles of fixed size with the symbol, the name and, in the top left corner, three unlabeled lines: rounded mass, electric charge, spin (rounding rule in `NOMENCLATURE.md`); the number of columns follows the width. The layout is generic and does not reproduce the Standard Model table.
- Details: right panel with symbol, name, statistics and type (e.g. "Fermion · Quark"), generation, electric charge, spin, mass, charge conjugation, baryon and lepton numbers, weak isospin T₃, SU(3) color representation, and a note if any. Closed by clicking the same tile, with the × button, or when a filter hides the selected tile. Terms and sources: `NOMENCLATURE.md`.
- Components: `tile.rs`, `index.rs`, `details.rs` and `selection.rs` know nothing about particles; `elementary_particles.rs` converts the data for them.
- One accent color per type: quarks, leptons, gauge bosons, scalar particle.

## 6. Hadrons

Status: the flavor combinations and their states (mesons, baryons, multiquarks) are generated (`src/hadrons/`). No name or mass yet, and nothing is displayed.

Sources cited as "review N" are reviews of the Particle Data Group (PDG), 2026 edition: 8 *Naming Scheme for Hadrons*, 15 *Quark Model*, 60 *Quark Masses*, 61 *Top Quark*.

Notation: a symbol is used only when it is unambiguous. Baryon number, strangeness, charm, bottomness and topness are written in full, because the letters B, S, C and T also denote bottomness or baryon number, spin, C-parity, and weak isospin or tetraquarks. In J^PC, P is parity and C is C-parity, as in the PDG.

### 6.1 Generation and filtering

- **Generation** computes every candidate for the parameters N (maximum number of constituents, from 2 to N), L_max (orbital) and n_max (radial) for mesons, and the largest band N (quanta of excitation) for baryons, which have no number n in the PDG. Its result is kept in memory and never modified.
- **Filtering** only chooses which generated candidates are displayed. It computes nothing again.
- **Candidate**: flavor content + J^P (and C-parity when it is defined) + orbital and radial label, with a **multiplicity** counting the internal spin and color couplings that lead to the same labels. Counting the couplings separately would give states that no rule can name.
- A candidate is a possibility of the model, not a claim that the hadron exists. Observed hadrons come from the PDG data (6.5).

### 6.2 Computed from the constituents

| Quantity | Rule | Source |
|---|---|---|
| Color neutrality | The product of the color representations must contain a singlet. For quarks only, this requires (number of quarks − number of antiquarks) divisible by 3. | Review 15: physical states are color singlets |
| Electric charge (Q), baryon number, strangeness, charm, bottomness, topness, I₃ | Sum over the constituents, with opposite signs for antiquarks | Review 15, Table 15.1 |
| Check | Q = I₃ + (baryon number + strangeness + charm + bottomness + topness) / 2 | Review 15, Eq. 15.1 (I₃ is printed I_z there and I₃ in review 8) |
| Mesons qq̄ | P = (−1)^(ℓ+1); C = (−1)^(ℓ+s), only for a quark and its own antiquark; G = (−1)^(I+ℓ+s); \|ℓ−s\| ≤ J ≤ ℓ+s, s = 0 or 1 | Review 15, section 15.3 |
| Forbidden for qq̄ | J^PC = 0⁻⁻, 0⁺⁻, 1⁻⁺, 2⁺⁻, 3⁻⁺… (allowed for tetraquarks, hybrids and glueballs) | Review 15, section 15.3; review 8, section 8.1 |
| Light baryons qqq | Flavor 3 ⊗ 3 ⊗ 3 = 10 ⊕ 8 ⊕ 8 ⊕ 1; spin-flavor 6 ⊗ 6 ⊗ 6 = 56 ⊕ 70 ⊕ 70 ⊕ 20; states in SU(6) ⊗ O(3). Fermi statistics removes combinations (e.g. the flavor singlet Λ in the ground state). | Review 15, Eq. 15.27 to 15.29 |
| Baryons, all flavors | The color part is an antisymmetric singlet, so space × spin × flavor is symmetric. Number of states: occurrences of the symmetric representation of the permutation group S₃ in the product. Spin 3/2 is symmetric, spin 1/2 mixed. Flavor aaa is symmetric; aab gives symmetric and mixed; abc gives symmetric, twice mixed, antisymmetric. | Fermi statistics: review 15, Eq. 15.25. The S₃ counting is deduced from it |
| Baryon bands | Supermultiplets (D, L_N^P): N = 0: (56, 0⁺); N = 1: (70, 1⁻); N = 2: (56, 0⁺), (70, 0⁺), (56, 2⁺), (70, 2⁺), (20, 1⁺). Above, the list is not in review 15: refused. D is given for u, d, s only; the spatial symmetries are also used with c and b | Review 15, section 15.5.1 |
| Baryon parity | P = (−1)^(number of antiquarks + N), so antibaryons have the opposite P. (−1)^L holds for N = 0 and 1, but not for (20, 1⁺). | Review 15, sections 15.2 and 15.5.1 |
| Flavor multiplets of baryons | Three light quarks: 10, 8, 1. One heavy quark: 6 or 3̄ for the light pair. Two or three heavy quarks: none. Conjugates for antibaryons. | Review 15, Eq. 15.27; Eq. 15.33 for c. The use for b is deduced (**to be confirmed**) |
| Multiquarks | Fermi statistics, exact: u and d are one class (isospin), s, c and b one class each, and likewise for antiquarks. Each class is antisymmetric in color × spin × isospin (× space). Color singlets keep every internal coupling. L = 0, or L = 1 with one quantum on any relative coordinate (one excited constituent, minus the motion of the center of mass). P = (−1)^(number of antiquarks + L) | Fermi statistics: review 15, Eq. 15.25; intrinsic parities: review 15, section 15.2. The counting and the parity formula are deduced (parity formula **to be confirmed**) |
| C and G of multiquarks | G if there are as many quarks as antiquarks of each class; C = G (−1)^I, only if I₃ = 0 as well. Their numbers come from the trace of the exchange of quarks and antiquarks | Review 8, section 8.1 (G = C (−1)^I for qq̄); the extension is deduced (**to be confirmed**) |

**Minimal content**: "the smallest combination of quarks required to produce a color singlet with the required isospin, parities, strangeness, and open or hidden-heavy flavor" (review 8). Computed by removing the pairs uū, dd̄ and ss̄; cc̄ and bb̄ are kept, since they are hidden-heavy flavor. If nothing remains, the content is "qq̄" (light unflavored meson, review 8, 8.1).

**Category**, by minimal content: meson (one quark, one antiquark), baryon (three quarks or three antiquarks), tetraquark (two and two), pentaquark (four quarks and one antiquark, or the opposite). The sign of the baryon number tells the antiparticle. From 6 remaining constituents, no PDG term was found: no category. The category is not a claim that a state is exotic.

**By state**: isospin belongs to a state, not to a combination, so the content above is that of the smallest candidate. From 4 constituents, each state has its own minimal content: ss̄ is removed, the u and d pairs needed to reach I are kept. cc̄uū with I = 0 reduces to cc̄; with I = 1 it is a tetraquark (Tcc̄1(3900), review 8, 8.2). Parities are not used: the PDG gives unflavored mesons of exotic J^PC the same base symbols (review 8, 8.1).

**Isospin groups**: combinations with the same classes of quarks and the same I₃ mix through isospin when they have both u or d quarks and antiquarks (uuūū, udūd̄ and ddd̄d̄). Their states are common and listed once.

**What depends on a model is not computed**:

| From symmetries only (computed) | Depends on a model (not computed) |
|---|---|
| Color singlets, Fermi statistics, spin, L, P, C, G, J; isospin (approximate symmetry); number of couplings | Compact diquark-antidiquark systems, molecules, hadroquarkonia, triquarks (review 15, 15.4; review 78, *Heavy Non-qq̄ Mesons*; review 83, *Pentaquarks*) |
| Which J^PC are allowed | Which states are bound or resonant, their order, their mixing; the light scalar nonet as the most bound tetraquarks (review 15, 15.4.1) |

The multiplicity counts every color singlet, including two separate hadrons (1 ⊗ 1): an allowed state is not a resonance. Transitions between ss̄ and uū or dd̄ are not computed either: the states are a basis, not physical states.


### 6.3 Not computed, read from a database

Masses, widths and lifetimes, decay modes, observation status, usual names. No mass is ever estimated or invented: a candidate without a matching PDG entry has no mass.

### 6.4 Special cases

- **Top quark**: excluded. "Since the top quark is so heavy that it decays too rapidly to form bound states, no name is assigned to structures like tt̄" (review 8). An excess at the tt̄ threshold is measured (CMS above 5σ, ATLAS 7.7σ), "consistent with the production of a pseudo-bound color-singlet state", but a clear observation of the peak "cannot yet be claimed" (review 61, section 61.2.5.5). It is documented here and not generated.
- **Several hadrons for one combination**: spin states (π and ρ), orbital and radial excitations are separate candidates. uds gives both Λ (I = 0) and Σ⁰ (I = 1).
- **Flavor mixing of neutral mesons**: uū, dd̄ and ss̄ are not physical states. I = 1 (π⁰, ρ⁰) is the combination of uū and dd̄ (review 15, Table 15.2). The two I = 0 states (η and η′, ω and φ, f and f′) are mixtures whose angle is a measured value (review 15, Table 15.5), so it is read and not computed. Generation gives one I = 1 and two I = 0 candidates per nonet.
- **Other mixings**: K₁A with K₁B (¹P₁ and ³P₁) and the 2⁻ states of strange mesons (review 15, Table 15.2). The same ¹P₁ and ³P₁ mixing concerns mesons with charm or bottomness (D₁, Ds1, B₁, Bs1…), which have no C-parity to tell them apart; review 15 states it for open charm (Table 15.3: "The open flavor states in the 1⁺⁻ and 1⁺⁺ rows are mixtures of the 1⁺± states"). Generation gives two candidates; naming is handled at step 4d (6.8). ³D₁ and ³S₁ also mix (Tables 15.2 and 15.3). The flavor-singlet Λ mixes with the flavor-octet Λ, when spin and parity agree; baryons with the same J^P and different L, S can also mix, e.g. N(1535) and N(1650), N(1520) and N(1700) (review 15, Eq. 15.30 and 15.31). No baryon mixing is computed. A mixing of Λ and Σ⁰ was not found in the PDG 2026 documents read (review 15, listings Λ and Σ⁰, reviews *Λ and Σ Resonances* and *Baryon Semileptonic Decays*).
- **Glueballs**: J^PC and masses come from lattice QCD, not from the quark model. Quoted by review 15 for 0⁺⁺, 2⁺⁺ and 0⁻⁺: 1653 ± 26, 2376 ± 32 and 2561 ± 40 MeV. They mix with neighboring isoscalar mesons. No glueball is established; f₀(1500) and f₀(1710) have been proposed as candidates (review 15), and the X(2370), with J^PC = 0⁻⁺, is "consistent with the predictions of the lightest pseudoscalar glueball" (BESIII, arXiv:2312.05324).
- **Hybrids**: lattice QCD finds the lightest one to be an exotic 1⁻⁺ around 2 GeV (review 15), in a multiplet (0, 1, 2)⁻⁺, 1⁻⁻ (arXiv:1106.5515). Hybrid baryons: arXiv:1201.2349. Candidates to be compared with the data include the π₁(1600) and η₁(1855) (review 15).
- **Internal structure**: the PDG names do "not designate the internal structure of a state" (review 8). A compact tetraquark and a molecule with the same quantum numbers are one candidate.

### 6.5 PDG data

- **Source**: official SQLite file `pdg-2026.0.sqlite` (pdg.lbl.gov/api). The REST API is not used: it is meant for incidental access, below 2 requests per second.
- **License**: CC BY 4.0. **Attribution in the application**, to be displayed as soon as PDG data is imported: the citation "F. Takahashi et al. (Particle Data Group), Int. J. Mod. Phys. A 41, 2630011 (2026)", the license name and link, and a statement that the data was converted.
- **Conversion**: once per edition, with the official `sqlite3.exe`, outside the project and only for this purpose (agreed). The result is text files (TSV) in `data/`, with the edition, the date and the citation. The application reads them with no dependency and no network access.
- **Update**: yearly edition, with possible errata versions. The conversion must be repeatable and its differences reviewed.
- **To be checked at that step** (not found in the documentation read): column names of the quantum numbers, presence of the status ("needs confirmation", stars of baryons), coverage of exotic hadrons. The PDG states that the data should not be used in publications "without careful checking of every single data item".
- **Fallback without any tool**: `mass_width_2026.txt` has masses and widths, but no J^PC, no decay mode and no status.

### 6.6 Names (review 8)

| Hadron | Rule |
|---|---|
| Unflavored mesons, I = 1 | J^PC 0⁻⁺, 2⁻⁺… π; 1⁺⁻, 3⁺⁻… b; 1⁻⁻, 2⁻⁻… ρ; 0⁺⁺, 1⁺⁺… a |
| Unflavored mesons, I = 0 (light quarks or gluons) | η, η′; h, h′; ω, φ; f, f′, in the same order of columns |
| cc̄, I = 0 | η_c; h_c; ψ (J/ψ excepted); χ_c |
| bb̄, I = 0 | η_b; h_b; Υ; χ_b |
| Mesons with strangeness, charm or bottomness | Symbol of the heavier quark: K, D, B. Subscript for the lighter quark unless it is u or d. Superscript * for natural spin-parity 0⁺, 1⁻, 2⁺… Subscript J except for pseudoscalars and vectors |
| Baryons qqq | By number of u and d quarks: three: N (I = 1/2), Δ (I = 3/2); two: Λ (I = 0), Σ (I = 1); one: Ξ (I = 1/2); none: Ω (I = 0). Subscripts for c and b quarks. Followed by J^P |
| Tetraquarks, pentaquarks | T with subscript quarks and J, P with subscript quarks and J^P. Listed content: b, c, s quarks and antiquarks, heaviest first, quarks before antiquarks |
| Antiparticles | Overline on the base symbol of baryons |

- The mass in parentheses is added by the PDG. Without a known mass, only the base symbol is given.
- Established exceptions are kept: J/ψ, p, n, Υ(1S).
- Glueballs and unflavored hybrid mesons take the unflavored meson symbol of their quantum numbers. No rule was found for hadrons with more than 5 quarks: they are shown by their quark content, without a name.

### 6.7 Number of candidates

Flavor combinations of u, d, s, c, b with color neutrality, antiparticles included (exact: sum of C(q+4, 4) × C(q̄+4, 4), where q and q̄ are the numbers of quarks and antiquarks):

| N | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |
|---|---|---|---|---|---|---|---|---|
| Combinations | 25 | 70 | 225 | 700 | 1 645 | 3 780 | 8 200 | 16 130 |
| Cumulative | 25 | 95 | 320 | 1 020 | 2 665 | 6 445 | 14 645 | 30 775 |

States: exact counts of the generator. Multiquark candidates are counted per isospin group, with the J^P(C) of the same L merged.

| Type | L_max = 0 | L_max = 1 | L_max = 2 | Rule |
|---|---|---|---|---|
| Mesons, n_max = 2 | 100 | 300 | 500 | 25 × n_max × (2 + 4 L_max) |
| Baryons, band N ≤ L_max | 150 (144) | 730 (566) | 2 450 (1 612) | Fermi statistics, antibaryons included. In parentheses: candidates, after merging equal labels |
| 4 constituents, n = 1 | 717 | 1 764 | | 200 groups; with the multiplicities: 1 900 (L = 0) and 13 100 (L = 1) |
| 5 constituents, n = 1 | 2 340 | 5 564 | | 630 groups; with the multiplicities: 9 000 (L = 0) and 85 000 (L = 1) |
| 6 constituents, n = 1 | 7 490 | 17 392 | | same method |

The earlier baryon estimates (210, 1 190 and 3 570; 630, 3 570 and 10 710 with n_max = 2) were bounds without Fermi statistics. Their spatial states (ℓρ + ℓλ ≤ L_max, with radial excitations added separately) are not closed under permutations, so Fermi statistics could not be applied to them.

The earlier multiquark estimates (about 700 and 1 700; 2 100 and 4 900; about 6 600 for 6 constituents) ignored Fermi statistics, isospin and the grouping.

**Default limits**: N = 5 constituents; L_max = 2 and n_max = 2 for mesons; bands N ≤ 2 for baryons; L ≤ 1 and n = 1 from 4 constituents: 500 + 1 612 + 7 328 = 9 440 candidates. Safety cap: 200 000 candidates, reported to the user rather than silently cut.

The cap is already applied to the combinations, which are counted before being generated: each one gives at least one candidate. N = 11 (117 711 combinations) is accepted, N = 12 (215 501) is refused with an error.

### 6.8 Roadmap

1. **Foundations** (done): flavor quantum numbers, color representations, this design.
2. **Quark mass uncertainties** (done): values of the PDG summary table QUARKS, shown with "CL = 90%" for u, d, s, c and b.
3. **Combination generator** (done): color neutrality and flavor contents up to N. Tested against the counts of 6.7. uū, dd̄ and ss̄ are separate contents; their mixing (6.4) belongs to step 4.
4. **Excited states**, in four parts:
   - **4a. Mesons** (done): minimal content and category, qq̄ states, mixing of the neutral light mesons. Tested: S, P and D waves, no forbidden J^PC, counts of 6.7.
   - **4b. Baryons** (done): Fermi statistics for the 5 flavors, bands N ≤ 2. Tested: multiplets 56, 70, 20; octet and decuplet; uuu has no J = 1/2 state in the ground state; antibaryons; counts of 6.7.
   - **4c. Multiquarks** (done): J^P(C), multiplicities, exact Fermi statistics, minimal content by state. Tested: same states as 4a and 4b when applied to qq̄ and qqq; contents computed by hand; numbers of states computed independently.
   - **4d. Names** of 6.6, including the ¹P₁ and ³P₁ mixtures of 6.4.
5. **PDG import and matching**: conversion with `sqlite3.exe`, attribution, matching of observed hadrons with candidates. Test: every imported hadron is matched or listed as unmatched.
6. **Gluons**: glueballs and hybrids from lattice QCD data. Test: every state has a source.
7. **User interface and filters**: section, tiles, details. Test: a filter never changes the generated list.

## 7. Decision log

- **eframe / egui**: native 2D user interface, the only dependency.
- **OpenGL rendering (`glow`)**: the Intel Vulkan driver of the development PC crashes at startup.
- **Integers for quantized quantities**: a floating-point number does not represent 1/3 exactly.
