// Picks a random elementary particle and, if it carries color, a random color
// charge. This module only reads the data: it never modifies it.

import { bosons, leptons, quarks } from './data/particles.ts'
import type { Particle } from './data/types.ts'

export const COLOR_CHARGES = ['Red', 'Green', 'Blue'] as const
export type ColorCharge = (typeof COLOR_CHARGES)[number]

export interface GeneratedParticle {
  particle: Readonly<Particle>
  color: ColorCharge | null // null when the particle has no color charge
}

// The 17 particles, in the order of the data files.
const ALL_PARTICLES: readonly Particle[] = [...quarks, ...leptons, ...bosons]

// Returns a random element of a non-empty list.
function pickRandom<T>(items: readonly T[]): T {
  return items[Math.floor(Math.random() * items.length)]
}

export function generateParticle(): GeneratedParticle {
  const particle = pickRandom(ALL_PARTICLES)
  const color = particle.hasColor ? pickRandom(COLOR_CHARGES) : null
  return { particle, color }
}
