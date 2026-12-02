// Structure of one particle in data/particles/*.json.
// Meaning of each field: data/README.md.

import { CATEGORIES, PARTICLE_TYPES, SPINS } from './allowed-values.ts'

// Allowed values, for code that works with already validated data.
export type Category = (typeof CATEGORIES)[number]
export type ParticleType = (typeof PARTICLE_TYPES)[number]
export type Spin = (typeof SPINS)[number]

// TypeScript reads every JSON string as `string` and every JSON number as
// `number`, never as a literal such as "Quark" or 0.5. The fields below are
// therefore typed `string` or `number`; their allowed values are checked by
// scripts/validate-data.ts, which runs before `tsc`.

export interface Particle {
  name: string
  symbol: string
  category: string // Category
  type: string // ParticleType
  generation: number | null // null for bosons (not applicable)
  massEv: number | null // eV/c²; null when unknown (neutrinos)
  chargeThirds: number // electric charge in units of e/3
  spin: number // Spin, in units of ħ
  weakIsospin: number | null // T₃; null for the Higgs boson
  hasColor: boolean
  hasAntiparticle: boolean
}
