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

// Limits on how many particles can be generated at once.
export const MIN_COUNT = 1
export const MAX_COUNT = 1000

// Brings any requested count back within [MIN_COUNT, MAX_COUNT] as an integer.
// Anything that is not a number (e.g. an empty field) becomes MIN_COUNT.
export function clampCount(requested: number): number {
  if (Number.isNaN(requested)) {
    return MIN_COUNT
  }
  return Math.min(MAX_COUNT, Math.max(MIN_COUNT, Math.floor(requested)))
}

function generateParticle(): GeneratedParticle {
  const particle = pickRandom(ALL_PARTICLES)
  const color = particle.hasColor ? pickRandom(COLOR_CHARGES) : null
  return { particle, color }
}

// Generates `count` particles, each drawn independently.
export function generateParticles(count: number): GeneratedParticle[] {
  const total = clampCount(count)
  const particles: GeneratedParticle[] = []
  for (let i = 0; i < total; i++) {
    particles.push(generateParticle())
  }
  return particles
}
