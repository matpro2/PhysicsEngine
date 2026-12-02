// Displays the list of hadrons. Display only: the rows come from listHadrons.

import { formatCharge } from './format.ts'
import type { HadronRow } from './hadrons/list.ts'
import type { HadronSymbol } from './hadrons/naming.ts'

const OVERLINE = '̄'

function element(tag: string, className: string, text: string): HTMLElement {
  const node = document.createElement(tag)
  node.className = className
  node.textContent = text
  return node
}

// Symbol with its bar, subscript and charge superscript, e.g. Λ̄c⁻.
function symbolElement(symbol: HadronSymbol): HTMLElement {
  const node = element('span', 'hadron-symbol', symbol.letter + (symbol.bar ? OVERLINE : ''))
  if (symbol.subscript !== '') {
    node.append(element('sub', '', symbol.subscript))
  }
  if (symbol.superscript !== '') {
    node.append(element('sup', '', symbol.superscript))
  }
  return node
}

// Fills the list with the rows; without showAll, only the rows with count > 0.
export function renderHadronList(list: HTMLElement, rows: readonly HadronRow[], showAll: boolean): void {
  const visible = showAll ? rows : rows.filter((row) => row.count > 0)
  list.replaceChildren(
    ...visible.map((row) => {
      const item = document.createElement('li')
      item.className = row.count > 0 ? 'hadron' : 'hadron none'
      item.append(
        symbolElement(row.symbol),
        element('span', 'hadron-name', row.name),
        element('span', 'hadron-constituents', row.constituentsText),
        element('span', 'hadron-charge', formatCharge(row.chargeThirds)),
        element('span', 'hadron-count', `×${row.count}`),
      )
      return item
    }),
  )
  if (visible.length === 0) {
    list.append(element('li', 'hadron-empty', 'No hadron can be built.'))
  }
}
