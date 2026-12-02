// Every hadron and antihadron with its name and the number of copies the
// inventory allows, sorted from the most to the least numerous.

import { maxCopies, maxSpecialCopies } from './count.ts'
import { conjugateCombination, generateCombinations } from './generate.ts'
import { conjugateInventory, type Inventory } from './inventory.ts'
import { nameCombination, type HadronName } from './naming.ts'
import { SPECIAL_HADRONS } from './rules.ts'

export interface HadronRow extends HadronName {
  key: string // unique across the list
  count: number
}

export function listHadrons(inventory: Inventory, maxConstituents: number): HadronRow[] {
  const antiInventory = conjugateInventory(inventory)
  const rows: HadronRow[] = []

  for (const combination of generateCombinations(maxConstituents)) {
    rows.push({
      key: combination.key,
      count: maxCopies(combination, inventory),
      ...nameCombination(combination),
    })
    if (!combination.selfConjugate) {
      const anti = conjugateCombination(combination)
      rows.push({
        key: anti.key,
        // Same counting as the hadron, with particles and antiparticles swapped.
        count: maxCopies(combination, antiInventory),
        ...nameCombination(anti),
      })
    }
  }

  for (const special of SPECIAL_HADRONS) {
    rows.push({
      key: `special:${special.name}`,
      count: maxSpecialCopies(special, inventory),
      name: special.name,
      symbol: { letter: special.symbol, bar: false, subscript: '', superscript: '' },
      constituentsText: special.constituentCounts
        .map((size) => special.constituent.repeat(size))
        .join(' or '),
      chargeThirds: 0,
    })
  }

  // Most numerous first; equal counts keep a fixed order (by key).
  return rows.sort((a, b) => {
    if (a.count !== b.count) {
      return b.count - a.count
    }
    // Plain comparison: much faster than localeCompare, and the keys only
    // need a fixed order, not a language-aware one.
    return a.key < b.key ? -1 : a.key > b.key ? 1 : 0
  })
}
