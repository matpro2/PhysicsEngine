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

The display converts them into an exact fraction (e.g. +2/3).

- **Weak isospin T₃**: value of the left-handed chirality component for fermions (the right-handed one has T₃ = 0). Higgs: no value, the physical H boson is not a T₃ eigenstate.
- **Charge conjugation**: each species has a distinct antiparticle, is self-conjugate (photon, gluon, Z, Higgs) or is unknown (neutrinos: Dirac or Majorana).
- **Antiparticle**: Q, B, L and T₃ change sign; mass and spin are identical. It cannot be created for a self-conjugate species. T₃ of an antifermion is that of its right-handed chirality component.
- **Mass**: stored in eV/c² with its uncertainty, and its scheme for quarks. Source: Particle Data Group, 2026 edition. Neutrinos: upper limits. Photon and gluon: 0 (theoretical), with the experimental limit for the photon.

## 4. Architecture

- `src/lib.rs` and `src/particles/`: the data, with no dependency on the user interface.
- `src/ui/`: the display. It reads the data, never the other way around.
- `src/main.rs`: opens the window.

## 5. Display

- 1400×900 window, resizable, dark theme.
- Left panel: list of sections. To add a section, add a variant to `Section` in `src/ui/navigation.rs`.
- Filters above the grid: All (default), Particles, Antiparticles. Self-conjugate species appear in all three.
- Order: each antiparticle right after its particle.
- Index: square tiles of fixed size with the symbol, the name and, in the top left corner, three unlabeled lines: rounded mass, electric charge, spin (rounding rule in `NOMENCLATURE.md`); the number of columns follows the width. The layout is generic and does not reproduce the Standard Model table.
- Details: right panel with symbol, name, statistics and type (e.g. "Fermion · Quark"), generation, electric charge, spin, mass, charge conjugation, baryon and lepton numbers, weak isospin T₃, and a note if any. Closed by clicking the same tile, with the × button, or when a filter hides the selected tile. Terms and sources: `NOMENCLATURE.md`.
- Components: `tile.rs`, `index.rs`, `details.rs` and `selection.rs` know nothing about particles; `elementary_particles.rs` converts the data for them.
- One accent color per type: quarks, leptons, gauge bosons, scalar boson.

## 6. Decision log

- **eframe / egui**: native 2D user interface, the only dependency.
- **OpenGL rendering (`glow`)**: the Intel Vulkan driver of the development PC crashes at startup.
- **Integers for quantized quantities**: a floating-point number does not represent 1/3 exactly.
