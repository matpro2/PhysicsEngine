// Lists every quark combination that can form a hadron: 2 to N constituents
// taken from u, d, s, c, b and their antiquarks. The top quark is left out:
// it decays before it can form a hadron.

import { DEFAULT_MAX_CONSTITUENTS, MAX_CONSTITUENTS, MIN_CONSTITUENTS } from './limits.ts'
import { NAMING_RULES } from './rules.ts'

export { DEFAULT_MAX_CONSTITUENTS, MAX_CONSTITUENTS, MIN_CONSTITUENTS }

// A combination of quarks and antiquarks, each list sorted in quarkOrder.
export interface Combination {
  key: string // unique, e.g. "uud|" (proton) or "u|d" (u + d̄)
  quarks: readonly string[]
  antiquarks: readonly string[]
  selfConjugate: boolean // true when the antihadron is the same combination (e.g. uū)
}

// Brings any requested value back within [MIN_CONSTITUENTS, MAX_CONSTITUENTS].
// Anything that is not a number (e.g. an empty field) becomes the default.
export function clampMaxConstituents(requested: number): number {
  if (Number.isNaN(requested)) {
    return DEFAULT_MAX_CONSTITUENTS
  }
  return Math.min(MAX_CONSTITUENTS, Math.max(MIN_CONSTITUENTS, Math.floor(requested)))
}

const FLAVOURS = NAMING_RULES.quarkOrder

export function combinationKey(quarks: readonly string[], antiquarks: readonly string[]): string {
  return `${quarks.join('')}|${antiquarks.join('')}`
}

// Builds a combination from two lists already sorted in quarkOrder.
function makeCombination(quarks: string[], antiquarks: string[]): Combination {
  return {
    key: combinationKey(quarks, antiquarks),
    quarks,
    antiquarks,
    selfConjugate: combinationKey(quarks, antiquarks) === combinationKey(antiquarks, quarks),
  }
}

// Builds a combination from two lists in any order, e.g. combinationOf(['d', 'u', 'u'], []).
export function combinationOf(quarks: readonly string[], antiquarks: readonly string[]): Combination {
  const byMass = (a: string, b: string) => FLAVOURS.indexOf(a) - FLAVOURS.indexOf(b)
  return makeCombination([...quarks].sort(byMass), [...antiquarks].sort(byMass))
}

// The antihadron: every quark becomes its antiquark and the reverse.
export function conjugateCombination(combination: Combination): Combination {
  return makeCombination([...combination.antiquarks], [...combination.quarks])
}

// Every sorted list of `size` flavours, repetitions allowed (multisets).
// Example for size 2: uu, ud, us, …, bb.
function multisets(size: number, firstIndex = 0): string[][] {
  if (size === 0) {
    return [[]]
  }
  const result: string[][] = []
  for (let i = firstIndex; i < FLAVOURS.length; i++) {
    for (const rest of multisets(size - 1, i)) {
      result.push([FLAVOURS[i], ...rest])
    }
  }
  return result
}

// All valid combinations of 2 to maxConstituents constituents, matter version
// only. A combination is valid when (quarks − antiquarks) is a multiple of 3.
// The matter version is the one with more quarks than antiquarks; when both
// numbers are equal, it is the one with the smaller key of the pair.
export function generateCombinations(maxConstituents = DEFAULT_MAX_CONSTITUENTS): Combination[] {
  const combinations: Combination[] = []
  for (let quarkCount = 0; quarkCount <= maxConstituents; quarkCount++) {
    for (let antiquarkCount = 0; quarkCount + antiquarkCount <= maxConstituents; antiquarkCount++) {
      const isValid =
        quarkCount + antiquarkCount >= MIN_CONSTITUENTS &&
        (quarkCount - antiquarkCount) % 3 === 0 &&
        quarkCount >= antiquarkCount
      if (!isValid) {
        continue
      }
      for (const quarks of multisets(quarkCount)) {
        for (const antiquarks of multisets(antiquarkCount)) {
          const combination = makeCombination(quarks, antiquarks)
          const conjugateKey = combinationKey(antiquarks, quarks)
          if (quarkCount > antiquarkCount || combination.key <= conjugateKey) {
            combinations.push(combination)
          }
        }
      }
    }
  }
  return combinations
}
