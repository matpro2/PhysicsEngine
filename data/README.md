Masses : PDG 2026 / CODATA 2022, valeurs centrales converties en eV.

# Particle data

The files `particles/quarks.json`, `particles/leptons.json` and `particles/bosons.json` each hold an array with one block per particle. The fields always appear in this order:

- `name`: particle name.
- `symbol`: Unicode symbol, unique across the three files (for neutrinos, the letter after ν is the subscript).
- `category`: `Fermion` (half-integer spin) or `Boson` (integer spin).
- `type`: `Quark`, `Lepton`, `Gauge` (gauge boson) or `Scalar` (scalar particle, the Higgs boson).
- `generation`: 1, 2 or 3; `null` for bosons.
- `massEv`: mass in eV/c² (central value); `null` when unknown (neutrinos); 0 for the photon and the gluon.
- `chargeThirds`: electric charge in units of e/3, as an integer (up quark = 2).
- `spin`: spin in units of ħ: 0, 0.5 or 1.
- `weakIsospin`: third component of the weak isospin T₃ (left-handed component for fermions; W = the W⁺); `null` for the Higgs boson.
- `hasColor`: `true` if the particle carries color charge (quarks and gluon).
- `hasAntiparticle`: `false` if the particle is its own antiparticle (photon, gluon, Z, Higgs).

`npm run build` first runs `scripts/validate-data.ts`, which checks the allowed values (`src/data/allowed-values.ts`) and that symbols are unique. Then `tsc` checks that no field is missing and that each field has the right type.
