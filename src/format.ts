// Turns raw particle values into short texts for the tile.
// Display only: the data files keep the raw values.

const MINUS = '−' // typographic minus sign, wider than the hyphen "-"

// Mass with the most readable unit and 3 significant digits, e.g. "≈ 2.16 MeV".
// Below 0.1 MeV, eV is used; below 1 GeV, MeV (so the electron reads 0.511 MeV).
export function formatMass(massEv: number | null): string {
  if (massEv === null) {
    return '?'
  }
  if (massEv === 0) {
    return '0 eV' // exact theoretical value, so no "≈"
  }
  let value = massEv
  let unit = 'eV'
  if (massEv >= 1e9) {
    value = massEv / 1e9
    unit = 'GeV'
  } else if (massEv >= 1e5) {
    value = massEv / 1e6
    unit = 'MeV'
  }
  // Number(...) removes trailing zeros that toPrecision keeps (4.70 -> 4.7).
  return `≈ ${Number(value.toPrecision(3))} ${unit}`
}

// Electric charge as a fraction of e, e.g. 2 -> "+2/3", -3 -> "−1", 0 -> "0".
export function formatCharge(chargeThirds: number): string {
  if (chargeThirds === 0) {
    return '0'
  }
  const sign = chargeThirds > 0 ? '+' : MINUS
  const size = Math.abs(chargeThirds)
  const magnitude = size % 3 === 0 ? String(size / 3) : `${size}/3`
  return sign + magnitude
}

// Spin, e.g. 0.5 -> "1/2", 1 -> "1", 0 -> "0".
export function formatSpin(spin: number): string {
  return Number.isInteger(spin) ? String(spin) : `${spin * 2}/2`
}
