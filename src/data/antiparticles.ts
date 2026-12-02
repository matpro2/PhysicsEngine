// Name and symbol of the antiparticle of each particle that has one, keyed by
// the particle symbol. They follow the standard notation, which has no simple
// rule (e.g. Positron), so they are listed one by one. The other antiparticle
// values (charge, weak isospin…) are computed by the generator.
// U+0304 is the combining overline: "ū" is displayed as ū.

export interface AntiparticleName {
  name: string
  symbol: string
}

export const ANTIPARTICLE_NAMES: Readonly<Record<string, AntiparticleName>> = {
  u: { name: 'Up antiquark', symbol: 'ū' },
  d: { name: 'Down antiquark', symbol: 'd̄' },
  c: { name: 'Charm antiquark', symbol: 'c̄' },
  s: { name: 'Strange antiquark', symbol: 's̄' },
  t: { name: 'Top antiquark', symbol: 't̄' },
  b: { name: 'Bottom antiquark', symbol: 'b̄' },
  e: { name: 'Positron', symbol: 'e⁺' },
  νe: { name: 'Electron antineutrino', symbol: 'ν̄e' },
  μ: { name: 'Antimuon', symbol: 'μ⁺' },
  νμ: { name: 'Muon antineutrino', symbol: 'ν̄μ' },
  τ: { name: 'Antitau', symbol: 'τ⁺' },
  ντ: { name: 'Tau antineutrino', symbol: 'ν̄τ' },
  W: { name: 'W⁻ boson', symbol: 'W⁻' },
}
