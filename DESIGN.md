# DESIGN.md: design

Living document. It is updated at each important decision.

## 1. Current goal

Display the fundamental particles and their raw parameters, in a polished and readable way, in a 2D window.

## 2. Scope

- 17 particles: 6 quarks, 6 leptons, photon, gluon, Z, W⁺, Higgs.
- One card per particle, in a grid. No button, no interaction (other than resizing, and scrolling if the window is too small).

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

- **Weak isospin T₃**: value of the left-handed chirality component for fermions (the right-handed one has T₃ = 0). Higgs: −1/2, neutral component of the doublet.
- **W⁺**: the card gives the values of the W⁺.
- **Mass**: stored in eV/c² with its uncertainty, and its scheme for quarks. Source: Particle Data Group, 2026 edition. Neutrinos: upper limits. Photon and gluon: 0 (theoretical), with the experimental limit for the photon.

## 4. Architecture

- `src/lib.rs` and `src/particles/`: the data, with no dependency on the user interface.
- `src/ui/`: the display. It reads the data, never the other way around.
- `src/main.rs`: opens the window.

## 5. Display

- 1400×900 window, resizable, dark theme.
- Card: symbol, name, statistics and type (e.g. "Fermion · Quark"), generation, electric charge, spin, mass, baryon and lepton numbers, weak isospin T₃. Terms and sources: `NOMENCLATURE.md`.
- One accent color per type: quarks, leptons, gauge bosons, scalar boson.

## 6. Decision log

- **eframe / egui**: native 2D user interface, the only dependency.
- **OpenGL rendering (`glow`)**: the Intel Vulkan driver of the development PC crashes at startup.
- **Integers for quantized quantities**: a floating-point number does not represent 1/3 exactly.
