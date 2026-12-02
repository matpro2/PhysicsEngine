// Checks what TypeScript cannot check in the JSON data: that the fields with a
// fixed set of values contain an allowed value, that every symbol is unique,
// and that every particle with an antiparticle has its antiparticle name. Run by `npm run build` (Node runs .ts files directly since v23.6).
// Exits with code 1 if any error is found, so the build stops.

import { readFileSync } from 'node:fs'
import { CATEGORIES, PARTICLE_TYPES, SPINS } from '../src/data/allowed-values.ts'
import { ANTIPARTICLE_NAMES } from '../src/data/antiparticles.ts'

const FILES = ['quarks.json', 'leptons.json', 'bosons.json']

const errors: string[] = []
const seenSymbols = new Map<string, string>() // symbol -> file where it was first seen

function checkAllowed(
  file: string,
  particleName: string,
  field: string,
  value: unknown,
  allowed: readonly unknown[],
): void {
  if (!allowed.includes(value)) {
    errors.push(
      `${file}, ${particleName}: ${field} = ${JSON.stringify(value)}, expected one of ${allowed.join(', ')}`,
    )
  }
}

for (const file of FILES) {
  const url = new URL(`../data/particles/${file}`, import.meta.url)
  const particles = JSON.parse(readFileSync(url, 'utf8'))

  for (const particle of particles) {
    const name = particle.name ?? '(no name)'
    checkAllowed(file, name, 'category', particle.category, CATEGORIES)
    checkAllowed(file, name, 'type', particle.type, PARTICLE_TYPES)
    checkAllowed(file, name, 'spin', particle.spin, SPINS)

    // The generator needs the antiparticle name and symbol of these particles.
    if (particle.hasAntiparticle && !(particle.symbol in ANTIPARTICLE_NAMES)) {
      errors.push(`${file}, ${name}: hasAntiparticle is true but "${particle.symbol}" is missing in src/data/antiparticles.ts`)
    }

    const firstFile = seenSymbols.get(particle.symbol)
    if (firstFile !== undefined) {
      errors.push(`${file}, ${name}: symbol "${particle.symbol}" already used in ${firstFile}`)
    } else {
      seenSymbols.set(particle.symbol, file)
    }
  }
}

if (errors.length > 0) {
  console.error('Particle data validation failed:')
  for (const error of errors) {
    console.error(`  - ${error}`)
  }
  process.exit(1)
}

console.log(`Particle data valid: ${seenSymbols.size} particles.`)
