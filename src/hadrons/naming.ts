// Names a quark combination after its lightest state, using the rules in
// data/hadrons/naming-rules.json. Works for matter and antimatter versions.

import { quarks as quarkData } from '../data/particles.ts'
import { conjugateCombination, type Combination } from './generate.ts'
import { NAMING_RULES, type BaryonLabel } from './rules.ts'

const OVERLINE = '̄' // combining overline: "u" + OVERLINE is displayed as ū
const MINUS = '−'

export interface HadronSymbol {
  letter: string
  bar: boolean // overline on the letter (antiparticle notation, e.g. p̄, K̄⁰)
  subscript: string // e.g. "c" in Λc, "" when there is none
  superscript: string // charge, e.g. "+", "++", "0", "−"; "" when not written
}

export interface HadronName {
  name: string
  symbol: HadronSymbol
  constituentsText: string // e.g. "ccūd̄"
  chargeThirds: number // electric charge in units of e/3
}

const RULES = NAMING_RULES

// Electric charge of each quark flavour, in thirds of e, from the particle data.
const QUARK_CHARGE_THIRDS = new Map(quarkData.map((quark) => [quark.symbol, quark.chargeThirds]))

function chargeThirdsOf(combination: Combination): number {
  let total = 0
  for (const flavour of combination.quarks) {
    total += QUARK_CHARGE_THIRDS.get(flavour) ?? 0
  }
  for (const flavour of combination.antiquarks) {
    total -= QUARK_CHARGE_THIRDS.get(flavour) ?? 0
  }
  return total
}

// Charge written as a superscript: +1 -> "+", +2 -> "++", 0 -> "0", −1 -> "−".
function chargeSuperscript(chargeThirds: number): string {
  const charge = chargeThirds / 3
  if (charge === 0) {
    return '0'
  }
  return (charge > 0 ? '+' : MINUS).repeat(Math.abs(charge))
}

export function constituentsText(combination: Combination): string {
  const antiquarks = combination.antiquarks.map((flavour) => flavour + OVERLINE)
  return [...combination.quarks, ...antiquarks].join('')
}

// Position of a flavour from the lightest (u) to the heaviest (b).
function massRank(flavour: string): number {
  return RULES.quarkOrder.indexOf(flavour)
}

// Meson (one quark, one antiquark): named after the heaviest flavour.
function nameMeson(combination: Combination, chargeThirds: number): HadronName {
  const quark = combination.quarks[0]
  const antiquark = combination.antiquarks[0]
  const heavy = massRank(quark) >= massRank(antiquark) ? quark : antiquark
  const partner = heavy === quark ? antiquark : quark
  const labels = RULES.mesons[heavy]
  const label = labels[partner] ?? labels['default']

  // Only a neutral meson that is not its own antiparticle gets a bar (K̄⁰);
  // a charged antimeson is told apart by its charge (K⁻). Which one is barred
  // follows the PDG sign convention stored in the rules.
  let bar = false
  if (chargeThirds === 0 && quark !== antiquark) {
    const heavyIsAntiquark = heavy === antiquark
    bar = (RULES.unbarredWhenHeavyIsAntiquark[heavy] ?? false) !== heavyIsAntiquark
  }

  return {
    name: label.name,
    symbol: {
      letter: label.letter,
      bar,
      subscript: label.subscript,
      superscript: chargeSuperscript(chargeThirds),
    },
    constituentsText: constituentsText(combination),
    chargeThirds,
  }
}

// Baryon (three quarks): special cases, then by the number of light quarks,
// with the c and b quarks as subscript.
function nameBaryon(combination: Combination, chargeThirds: number): HadronName {
  const quarks = combination.quarks
  const key = quarks.join('')
  const special = RULES.baryons.special[key]
  const light = quarks.filter((flavour) => RULES.lightQuarks.includes(flavour))
  const subscript = quarks.filter((flavour) => RULES.baryons.subscriptQuarks.includes(flavour)).join('')

  let label: BaryonLabel
  if (special !== undefined) {
    label = special
  } else if (light.length === 2) {
    label = RULES.baryons.twoLight[light.join('')]
  } else if (light.length === 1) {
    label = RULES.baryons.oneLight
  } else {
    label = RULES.baryons.zeroLight
  }

  const hideCharge = special?.hideCharge ?? false
  return {
    name: subscript === '' ? label.name : `${label.name} ${subscript}`,
    symbol: {
      letter: label.letter,
      bar: false,
      subscript,
      superscript: hideCharge ? '' : chargeSuperscript(chargeThirds),
    },
    constituentsText: constituentsText(combination),
    chargeThirds,
  }
}

// "Anti" + the name in lower case, e.g. Proton -> Antiproton.
function antiName(name: string): string {
  return RULES.antiPrefix + name.charAt(0).toLowerCase() + name.slice(1)
}

export function nameCombination(combination: Combination): HadronName {
  const chargeThirds = chargeThirdsOf(combination)
  const quarkCount = combination.quarks.length
  const antiquarkCount = combination.antiquarks.length

  if (quarkCount === 1 && antiquarkCount === 1) {
    return nameMeson(combination, chargeThirds)
  }
  if (quarkCount === 3 && antiquarkCount === 0) {
    return nameBaryon(combination, chargeThirds)
  }
  if (quarkCount === 0 && antiquarkCount === 3) {
    // Antibaryon: the baryon's name and symbol, with "Anti" and a bar.
    const baryon = nameBaryon(conjugateCombination(combination), -chargeThirds)
    return {
      name: antiName(baryon.name),
      symbol: {
        ...baryon.symbol,
        bar: true,
        superscript: baryon.symbol.superscript === '' ? '' : chargeSuperscript(chargeThirds),
      },
      constituentsText: constituentsText(combination),
      chargeThirds,
    }
  }

  // Exotic: name from the number of constituents, symbol = the constituents.
  const size = quarkCount + antiquarkCount
  const text = constituentsText(combination)
  const baseName = RULES.exotics[String(size)] ?? `${size}-quark state`
  return {
    name: `${antiquarkCount > quarkCount ? antiName(baseName) : baseName} ${text}`,
    symbol: { letter: text, bar: false, subscript: '', superscript: '' },
    constituentsText: text,
    chargeThirds,
  }
}
