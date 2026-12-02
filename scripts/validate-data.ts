// Checks what TypeScript cannot check in the JSON data: that the fields with a
// fixed set of values contain an allowed value, that every symbol is unique,
// and that every particle with an antiparticle has its antiparticle name.
// For the hadron data: that the naming rules cover every quark flavour and
// every number of constituents, and that special hadrons use known particles.
// Run by `npm run build` (Node runs .ts files directly since v23.6).
// Exits with code 1 if any error is found, so the build stops.

import { readFileSync } from 'node:fs'
import { CATEGORIES, PARTICLE_TYPES, SPINS } from '../src/data/allowed-values.ts'
import { ANTIPARTICLE_NAMES } from '../src/data/antiparticles.ts'
import { MAX_CONSTITUENTS } from '../src/hadrons/limits.ts'

function readJson(path: string) {
  return JSON.parse(readFileSync(new URL(`../data/${path}`, import.meta.url), 'utf8'))
}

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
  const particles = readJson(`particles/${file}`)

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

// Hadron data.
const rules = readJson('hadrons/naming-rules.json')
const quarkSymbols: string[] = readJson('particles/quarks.json').map((quark: { symbol: string }) => quark.symbol)

for (const flavour of rules.quarkOrder) {
  if (!quarkSymbols.includes(flavour)) {
    errors.push(`naming-rules.json: quarkOrder contains "${flavour}", which is not a quark of quarks.json`)
  }
  if (rules.mesons[flavour]?.default === undefined) {
    errors.push(`naming-rules.json: mesons has no "default" entry for "${flavour}"`)
  }
}
for (let size = 4; size <= MAX_CONSTITUENTS; size++) {
  if (rules.exotics[String(size)] === undefined) {
    errors.push(`naming-rules.json: exotics has no name for ${size} constituents`)
  }
}
for (const special of readJson('hadrons/special.json')) {
  if (!seenSymbols.has(special.constituent)) {
    errors.push(`special.json, ${special.name}: unknown constituent "${special.constituent}"`)
  }
}

if (errors.length > 0) {
  console.error('Data validation failed:')
  for (const error of errors) {
    console.error(`  - ${error}`)
  }
  process.exit(1)
}

console.log(`Data valid: ${seenSymbols.size} particles, hadron rules complete.`)
