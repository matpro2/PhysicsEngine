// Loads the particle data. The `Particle[]` annotations make `npm run build`
// fail if a JSON block lacks a field or has a value of the wrong type.

import type { Particle } from './types.ts'
import quarksJson from '../../data/particles/quarks.json'
import leptonsJson from '../../data/particles/leptons.json'
import bosonsJson from '../../data/particles/bosons.json'

export const quarks: Particle[] = quarksJson
export const leptons: Particle[] = leptonsJson
export const bosons: Particle[] = bosonsJson
