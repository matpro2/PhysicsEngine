// How many copies of a hadron can be built from an inventory. Each hadron is
// counted on its own, as if no other hadron used the same particles.
//
// Colour rule: in each copy, (red − antired) = (green − antigreen) =
// (blue − antiblue). For a matter combination with q quarks and a antiquarks,
// each colour then has quarks − antiquarks = m = (q − a) / 3.
//
// Method: k copies are possible when the particles can be shared out so that
// the colour balance holds for the k copies together. That is a flow problem
// on a small network; its constraint matrix is totally unimodular, so a
// balanced total always splits into k copies that are each colour-neutral.

import { COLOR_CHARGES } from '../generator.ts'
import type { Combination } from './generate.ts'
import { countOf, type Inventory } from './inventory.ts'
import { maxFlow } from './max-flow.ts'
import type { SpecialHadron } from './rules.ts'

const COLOUR_COUNT = COLOR_CHARGES.length

// What a combination needs of one flavour: how many per copy, and how many
// particles of each colour the inventory holds. Read once per hadron, so the
// binary search below does not read the inventory again at each step.
interface FlavourNeed {
  perCopy: number
  byColour: number[] // index = colour (or anticolour for antiquarks)
}

function needsOf(flavours: readonly string[], inventory: Inventory, anti: boolean): FlavourNeed[] {
  const perCopy = new Map<string, number>()
  for (const flavour of flavours) {
    perCopy.set(flavour, (perCopy.get(flavour) ?? 0) + 1)
  }
  return [...perCopy].map(([flavour, count]) => ({
    perCopy: count,
    byColour: COLOR_CHARGES.map((_, colour) => countOf(inventory, flavour, anti, colour)),
  }))
}

// Network nodes: source, one per quark flavour, one per colour, one per
// antiquark flavour, sink. Edges:
//   source -> quark flavour f        k × (number of f in the combination)
//   quark flavour f -> colour c      number of f quarks of colour c
//   colour c -> sink                 k × m
//   colour c -> antiquark flavour g  number of g antiquarks of anticolour c̄
//   antiquark flavour g -> sink      k × (number of ḡ in the combination)
// An antiquark of anticolour c̄ cancels one quark of colour c; the m quarks of
// each colour left over form the colour-neutral triples.
// Only the flavours present in the combination get a node, which keeps the
// network small (at most 13 nodes) and the calculation fast.
function canBuild(quarks: FlavourNeed[], antiquarks: FlavourNeed[], m: number, copies: number): boolean {
  const source = 0
  const quarkNode = (i: number) => 1 + i
  const colourNode = (c: number) => 1 + quarks.length + c
  const antiquarkNode = (i: number) => 1 + quarks.length + COLOUR_COUNT + i
  const sink = 1 + quarks.length + COLOUR_COUNT + antiquarks.length
  const capacity = Array.from({ length: sink + 1 }, () => new Array<number>(sink + 1).fill(0))

  let quarksPerCopy = 0
  quarks.forEach((quark, i) => {
    quarksPerCopy += quark.perCopy
    capacity[source][quarkNode(i)] = copies * quark.perCopy
    for (let c = 0; c < COLOUR_COUNT; c++) {
      capacity[quarkNode(i)][colourNode(c)] = quark.byColour[c]
    }
  })
  antiquarks.forEach((antiquark, i) => {
    capacity[antiquarkNode(i)][sink] = copies * antiquark.perCopy
    for (let c = 0; c < COLOUR_COUNT; c++) {
      capacity[colourNode(c)][antiquarkNode(i)] = antiquark.byColour[c]
    }
  })
  for (let c = 0; c < COLOUR_COUNT; c++) {
    capacity[colourNode(c)][sink] = copies * m
  }

  // Every quark must find its place: the flow must use all source edges.
  return maxFlow(capacity, source, sink) === copies * quarksPerCopy
}

// Maximum number of copies of a matter combination (more quarks than
// antiquarks, or as many). For its antihadron, call it with
// conjugateInventory(inventory).
export function maxCopies(combination: Combination, inventory: Inventory): number {
  const quarks = needsOf(combination.quarks, inventory, false)
  const antiquarks = needsOf(combination.antiquarks, inventory, true)
  const m = (combination.quarks.length - combination.antiquarks.length) / 3

  // Upper bound from the flavour totals alone, ignoring colour.
  let high = Infinity
  for (const { perCopy, byColour } of [...quarks, ...antiquarks]) {
    const total = byColour.reduce((sum, count) => sum + count, 0)
    high = Math.min(high, Math.floor(total / perCopy))
  }

  // The bound is often reachable: checking it first saves the search.
  if (high === 0 || canBuild(quarks, antiquarks, m, high)) {
    return high
  }
  high -= 1

  // Binary search for the largest buildable number: if k copies can be
  // built, so can k − 1.
  let low = 0
  while (low < high) {
    const middle = Math.ceil((low + high) / 2)
    if (canBuild(quarks, antiquarks, m, middle)) {
      low = middle
    } else {
      high = middle - 1
    }
  }
  return low
}

// Special hadron made of one kind of particle (the glueball, from gluons).
// The same colour rule applies; gluons here carry a colour and no anticolour,
// so a version is neutral only with as many red as green as blue: its size
// must be a multiple of 3 (a 2-gluon glueball is never possible).
export function maxSpecialCopies(special: SpecialHadron, inventory: Inventory): number {
  let fewest = Infinity
  for (let c = 0; c < COLOUR_COUNT; c++) {
    fewest = Math.min(fewest, countOf(inventory, special.constituent, false, c))
  }
  let best = 0
  for (const size of special.constituentCounts) {
    if (size % COLOUR_COUNT === 0) {
      best = Math.max(best, Math.floor(fewest / (size / COLOUR_COUNT)))
    }
  }
  return best
}
