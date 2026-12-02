import { describe, expect, it } from 'vitest'
import { maxCopies } from './count.ts'
import { combinationOf, conjugateCombination, generateCombinations, type Combination } from './generate.ts'
import { conjugateInventory, inventoryFrom } from './inventory.ts'
import { listHadrons } from './list.ts'
import { nameCombination } from './naming.ts'

const RED = 0
const GREEN = 1
const BLUE = 2

// Shorthand: hadron('uud') is the proton, hadron('u', 'd') is u + d̄.
function hadron(quarks: string, antiquarks = ''): Combination {
  return combinationOf([...quarks], [...antiquarks])
}

describe('counting with the colour rule', () => {
  it('builds one proton from a red u, a green u and a blue d', () => {
    const inventory = inventoryFrom([
      ['u', false, RED, 1],
      ['u', false, GREEN, 1],
      ['d', false, BLUE, 1],
    ])
    expect(maxCopies(hadron('uud'), inventory)).toBe(1)
  })

  it('builds no proton from two red u and a blue d', () => {
    const inventory = inventoryFrom([
      ['u', false, RED, 2],
      ['d', false, BLUE, 1],
    ])
    expect(maxCopies(hadron('uud'), inventory)).toBe(0)
  })

  it('builds one pion from a red u and an antired ū', () => {
    const inventory = inventoryFrom([
      ['u', false, RED, 1],
      ['u', true, RED, 1],
    ])
    const pion = hadron('u', 'u')
    expect(maxCopies(pion, inventory)).toBe(1)
    expect(nameCombination(pion).symbol.letter).toBe('π')
  })
})

describe('naming', () => {
  // [quarks, antiquarks, letter, subscript, name]
  const cases: [string, string, string, string, string][] = [
    ['u', 'd', 'π', '', 'Pion'],
    ['u', 's', 'K', '', 'Kaon'],
    ['c', 'd', 'D', '', 'D meson'],
    ['c', 's', 'D', 's', 'Strange D meson'],
    ['u', 'b', 'B', '', 'B meson'],
    ['s', 's', 'η', '', 'Eta meson'],
    ['c', 'c', 'η', 'c', 'Eta c meson'],
    ['uud', '', 'p', '', 'Proton'],
    ['udd', '', 'n', '', 'Neutron'],
    ['uuu', '', 'Δ', '', 'Delta'],
    ['uds', '', 'Λ', '', 'Lambda'],
    ['uus', '', 'Σ', '', 'Sigma'],
    ['uss', '', 'Ξ', '', 'Xi'],
    ['sss', '', 'Ω', '', 'Omega'],
    ['udc', '', 'Λ', 'c', 'Lambda c'],
  ]
  for (const [quarks, antiquarks, letter, subscript, name] of cases) {
    it(`names ${quarks}|${antiquarks} as ${name}`, () => {
      const result = nameCombination(hadron(quarks, antiquarks))
      expect(result.symbol.letter).toBe(letter)
      expect(result.symbol.subscript).toBe(subscript)
      expect(result.name).toBe(name)
    })
  }

  it('names the antiproton with a bar', () => {
    const result = nameCombination(hadron('', 'uud'))
    expect(result.name).toBe('Antiproton')
    expect(result.symbol).toMatchObject({ letter: 'p', bar: true })
  })

  it('bars only the neutral antikaon, following the PDG convention', () => {
    expect(nameCombination(hadron('d', 's')).symbol.bar).toBe(false) // K⁰
    expect(nameCombination(hadron('s', 'd')).symbol.bar).toBe(true) // K̄⁰
    expect(nameCombination(hadron('c', 'u')).symbol.bar).toBe(false) // D⁰
  })

  it('names exotics with their constituents', () => {
    // ū is ū and d̄ is d̄.
    expect(nameCombination(hadron('cc', 'ud')).name).toBe('Tetraquark ccūd̄')
  })
})

describe('charges', () => {
  it('gives +1 to the proton, 0 to the neutron, −1 to the antiproton', () => {
    expect(nameCombination(hadron('uud')).chargeThirds).toBe(3)
    expect(nameCombination(hadron('udd')).chargeThirds).toBe(0)
    expect(nameCombination(hadron('', 'uud')).chargeThirds).toBe(-3)
  })
})

describe('generation', () => {
  it('has no duplicate combination, hadron or antihadron', () => {
    const keys = listHadrons(inventoryFrom([]), 6).map((row) => row.key)
    expect(new Set(keys).size).toBe(keys.length)
  })

  it('stores only valid matter combinations', () => {
    for (const combination of generateCombinations(6)) {
      const quarks = combination.quarks.length
      const antiquarks = combination.antiquarks.length
      expect((quarks - antiquarks) % 3).toBe(0)
      expect(quarks).toBeGreaterThanOrEqual(antiquarks)
    }
  })
})

// Brute force: tries every colour assignment of every copy, one copy after the
// other. Only usable on tiny inventories, but obviously correct.
function bruteForceMaxCopies(combination: Combination, counts: Map<string, number>): number {
  const slots = [
    ...combination.quarks.map((flavour) => ({ flavour, anti: false })),
    ...combination.antiquarks.map((flavour) => ({ flavour, anti: true })),
  ]
  const kind = (flavour: string, anti: boolean, colour: number) => `${flavour}|${anti}|${colour}`
  const colours = new Array<number>(slots.length).fill(0)

  function best(): number {
    let result = 0
    function tryColours(index: number): void {
      if (index < slots.length) {
        for (let colour = 0; colour < 3; colour++) {
          colours[index] = colour
          tryColours(index + 1)
        }
        return
      }
      // Colour rule for this copy.
      const net = [0, 0, 0]
      slots.forEach((slot, i) => (net[colours[i]] += slot.anti ? -1 : 1))
      if (net[0] !== net[1] || net[1] !== net[2]) {
        return
      }
      // Take the particles if they are all there, go deeper, then put them back.
      const taken: string[] = []
      for (let i = 0; i < slots.length; i++) {
        const key = kind(slots[i].flavour, slots[i].anti, colours[i])
        const left = counts.get(key) ?? 0
        if (left === 0) {
          break
        }
        counts.set(key, left - 1)
        taken.push(key)
      }
      if (taken.length === slots.length) {
        result = Math.max(result, 1 + best())
      }
      for (const key of taken) {
        counts.set(key, counts.get(key)! + 1)
      }
    }
    tryColours(0)
    return result
  }
  return best()
}

describe('flow counting matches brute force', () => {
  // Small deterministic pseudo-random generator, so the test always draws the
  // same inventories.
  let seed = 12345
  function random(): number {
    seed = (seed * 1103515245 + 12345) % 2147483648
    return seed / 2147483648
  }

  const combinations = generateCombinations(4).filter((combination) =>
    [...combination.quarks, ...combination.antiquarks].every((flavour) => flavour === 'u' || flavour === 'd'),
  )

  it('gives the same counts on 60 random small inventories', () => {
    for (let trial = 0; trial < 60; trial++) {
      const entries: [string, boolean, number, number][] = []
      const size = 4 + Math.floor(random() * 5)
      for (let i = 0; i < size; i++) {
        entries.push([random() < 0.5 ? 'u' : 'd', random() < 0.4, Math.floor(random() * 3), 1])
      }
      const inventory = inventoryFrom(entries)
      const counts = new Map<string, number>()
      for (const [flavour, anti, colour] of entries) {
        const key = `${flavour}|${anti}|${colour}`
        counts.set(key, (counts.get(key) ?? 0) + 1)
      }

      for (const combination of combinations) {
        expect(maxCopies(combination, inventory)).toBe(bruteForceMaxCopies(combination, counts))
        const anti = conjugateCombination(combination)
        expect(maxCopies(combination, conjugateInventory(inventory))).toBe(bruteForceMaxCopies(anti, counts))
      }
    }
  })
})
