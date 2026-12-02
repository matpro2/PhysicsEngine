// Checks what TypeScript cannot check in the JSON data: that the fields with a
// fixed set of values contain an allowed value, and that every symbol is
// unique. Run by `npm run build` (Node runs .ts files directly since v23.6).
// Exits with code 1 if any error is found, so the build stops.

import { readFileSync } from 'node:fs'
import { CATEGORIES, PARTICLE_TYPES, SPINS } from '../src/data/allowed-values.ts'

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
