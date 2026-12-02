// Picks random elementary particles, possibly as their antiparticle, with a
// random color charge (or anticolor) when they carry color. This module only
// reads the data: it never modifies it, antiparticles are new objects.

import { ANTIPARTICLE_NAMES } from './data/antiparticles.ts'
import { bosons, leptons, quarks } from './data/particles.ts'
import type { Particle } from './data/types.ts'

// Probability that a particle with hasAntiparticle = true is generated as its
// antiparticle.
export const ANTIPARTICLE_PROBABILITY = 0.5

export const COLOR_CHARGES = ['Red', 'Green', 'Blue'] as const
export const ANTICOLOR_CHARGES = ['AntiRed', 'AntiGreen', 'AntiBlue'] as const
export type ColorCharge = (typeof COLOR_CHARGES)[number] | (typeof ANTICOLOR_CHARGES)[number]

export interface GeneratedParticle {
  base: Readonly<Particle> // the particle as stored in the data files
  particle: Readonly<Particle> // already the antiparticle when isAntiparticle is true
  isAntiparticle: boolean
  color: ColorCharge | null // null when the particle has no color charge
}

// The 17 particles, in the order of the data files.
const ALL_PARTICLES: readonly Particle[] = [...quarks, ...leptons, ...bosons]

// Returns a random element of a non-empty list.
function pickRandom<T>(items: readonly T[]): T {
  return items[Math.floor(Math.random() * items.length)]
}

// Opposite sign, but 0 stays 0 (plain negation would give -0).
function opposite(value: number): number {
  return value === 0 ? 0 : -value
}

// Builds the antiparticle: opposite charge and weak isospin, same mass and
// spin, standard name and symbol. A new object, so the data stays unchanged.
function toAntiparticle(particle: Particle): Particle {
  const names = ANTIPARTICLE_NAMES[particle.symbol]
  if (names === undefined) {
    throw new Error(`No antiparticle name for "${particle.symbol}" in antiparticles.ts`)
  }
  return {
    ...particle,
    name: names.name,
    symbol: names.symbol,
    chargeThirds: opposite(particle.chargeThirds),
    weakIsospin: particle.weakIsospin === null ? null : opposite(particle.weakIsospin),
  }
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
  const base = pickRandom(ALL_PARTICLES)
  const isAntiparticle = base.hasAntiparticle && Math.random() < ANTIPARTICLE_PROBABILITY
  const particle = isAntiparticle ? toAntiparticle(base) : base

  let color: ColorCharge | null = null
  if (particle.hasColor) {
    color = pickRandom(isAntiparticle ? ANTICOLOR_CHARGES : COLOR_CHARGES)
  }
  return { base, particle, isAntiparticle, color }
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
