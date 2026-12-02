// The drawn particles turned into counts by kind: (flavour, anti or not,
// colour) -> number. All hadron calculations read these counts, never the list
// of particles.

import { ANTICOLOR_CHARGES, COLOR_CHARGES, type GeneratedParticle } from '../generator.ts'

// Counts by kind. A colour is stored as its index in COLOR_CHARGES
// (0 = red, 1 = green, 2 = blue); for an antiparticle, the same index means
// the matching anticolour (0 = antired…). null means "no colour charge".
export type Inventory = ReadonlyMap<string, number>

function kindKey(symbol: string, anti: boolean, colourIndex: number | null): string {
  return `${symbol}|${anti ? 'anti' : 'matter'}|${colourIndex ?? 'none'}`
}

function colourIndexOf(color: GeneratedParticle['color']): number | null {
  if (color === null) {
    return null
  }
  // Typed as plain string lists so that indexOf accepts any colour name.
  const colours: readonly string[] = COLOR_CHARGES
  const anticolours: readonly string[] = ANTICOLOR_CHARGES
  return colours.includes(color) ? colours.indexOf(color) : anticolours.indexOf(color)
}

export function buildInventory(generated: readonly GeneratedParticle[]): Inventory {
  const counts = new Map<string, number>()
  for (const { base, isAntiparticle, color } of generated) {
    const key = kindKey(base.symbol, isAntiparticle, colourIndexOf(color))
    counts.set(key, (counts.get(key) ?? 0) + 1)
  }
  return counts
}

// Builds an inventory directly from counts, e.g. for tests:
// inventoryFrom([['u', false, 0, 2]]) means two red u quarks.
export function inventoryFrom(
  entries: readonly (readonly [string, boolean, number | null, number])[],
): Inventory {
  const counts = new Map<string, number>()
  for (const [symbol, anti, colourIndex, count] of entries) {
    const key = kindKey(symbol, anti, colourIndex)
    counts.set(key, (counts.get(key) ?? 0) + count)
  }
  return counts
}

export function countOf(
  inventory: Inventory,
  symbol: string,
  anti: boolean,
  colourIndex: number | null,
): number {
  return inventory.get(kindKey(symbol, anti, colourIndex)) ?? 0
}

// Swaps particles and antiparticles (and colours with anticolours). Counting
// an antihadron in an inventory is the same as counting its hadron in the
// conjugate inventory.
export function conjugateInventory(inventory: Inventory): Inventory {
  const counts = new Map<string, number>()
  for (const [key, count] of inventory) {
    const [symbol, matter, colour] = key.split('|')
    counts.set(`${symbol}|${matter === 'anti' ? 'matter' : 'anti'}|${colour}`, count)
  }
  return counts
}
