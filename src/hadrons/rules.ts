// Loads the hadron data files with their types, so that `npm run build`
// fails if a field is missing or has the wrong type. The naming rules are
// applied in naming.ts.

import namingRulesJson from '../../data/hadrons/naming-rules.json'
import specialJson from '../../data/hadrons/special.json'

export interface MesonLabel {
  letter: string
  subscript: string // "" when there is none
  name: string
}

export interface BaryonLabel {
  letter: string
  name: string
}

export interface SpecialBaryonLabel extends BaryonLabel {
  hideCharge: boolean // p and n are written without their charge
}

export interface NamingRules {
  quarkOrder: string[] // flavours, from the lightest to the heaviest
  lightQuarks: string[]
  mesons: Record<string, Record<string, MesonLabel>> // heaviest flavour -> partner (or "default")
  unbarredWhenHeavyIsAntiquark: Record<string, boolean>
  baryons: {
    special: Record<string, SpecialBaryonLabel> // keyed by the sorted quarks, e.g. "uud"
    twoLight: Record<string, BaryonLabel> // keyed by the two light quarks
    oneLight: BaryonLabel
    zeroLight: BaryonLabel
    subscriptQuarks: string[]
  }
  exotics: Record<string, string> // number of constituents -> name
  antiPrefix: string
}

export interface SpecialHadron {
  name: string
  symbol: string
  constituent: string // symbol of the particle it is made of
  constituentCounts: number[] // allowed numbers of constituents
}

export const NAMING_RULES: NamingRules = namingRulesJson
export const SPECIAL_HADRONS: SpecialHadron[] = specialJson
