import './style.css'
import {
  clampCount,
  generateParticles,
  MAX_COUNT,
  MIN_COUNT,
  type GeneratedParticle,
} from './generator.ts'
import { formatCharge, formatMass, formatSpin } from './format.ts'
import { renderHadronList } from './hadron-panel.ts'
import {
  clampMaxConstituents,
  DEFAULT_MAX_CONSTITUENTS,
  MAX_CONSTITUENTS,
  MIN_CONSTITUENTS,
} from './hadrons/generate.ts'
import { buildInventory } from './hadrons/inventory.ts'
import { listHadrons, type HadronRow } from './hadrons/list.ts'

// The #app element is declared in index.html, so it always exists here.
const app = document.querySelector<HTMLDivElement>('#app')!

app.innerHTML = `
  <h1>PhysicsEngine</h1>
  <div class="controls">
    <button type="button" id="generate">Generate particle</button>
    <label>
      Number
      <input type="number" id="count" value="${MIN_COUNT}" min="${MIN_COUNT}" max="${MAX_COUNT}" step="1" />
    </label>
    <label>
      Max constituents
      <input type="number" id="max-constituents" value="${DEFAULT_MAX_CONSTITUENTS}" min="${MIN_CONSTITUENTS}" max="${MAX_CONSTITUENTS}" step="1" />
    </label>
  </div>
  <section class="hadrons" hidden>
    <div class="hadrons-header">
      <h2>Hadrons</h2>
      <label><input type="checkbox" id="show-all" /> Show all</label>
    </div>
    <ol id="hadron-list"></ol>
  </section>
  <div id="result"></div>
`

const button = app.querySelector<HTMLButtonElement>('#generate')!
const countInput = app.querySelector<HTMLInputElement>('#count')!
const maxConstituentsInput = app.querySelector<HTMLInputElement>('#max-constituents')!
const hadronPanel = app.querySelector<HTMLElement>('.hadrons')!
const showAllInput = app.querySelector<HTMLInputElement>('#show-all')!
const hadronList = app.querySelector<HTMLOListElement>('#hadron-list')!
const result = app.querySelector<HTMLDivElement>('#result')!

// Hadrons of the last draw, kept so that "Show all" can filter them again
// without a new draw.
let hadronRows: HadronRow[] = []

// Builds one element with a CSS class and a text. textContent (not innerHTML)
// is used so that data text is always shown as plain text.
function element(tag: string, className: string, text: string): HTMLElement {
  const node = document.createElement(tag)
  node.className = className
  node.textContent = text
  return node
}

// Builds one tile of the Standard Model table. The border color comes from
// data-type, the background color from data-color (style.css).
function createTile({ particle, color }: GeneratedParticle): HTMLElement {
  const tile = document.createElement('div')
  tile.className = 'tile'
  tile.dataset.type = particle.type
  if (color !== null) {
    tile.dataset.color = color
  }

  const info = document.createElement('div')
  info.className = 'info'
  info.append(
    element('div', '', formatMass(particle.massEv)),
    element('div', '', formatCharge(particle.chargeThirds)),
    element('div', '', formatSpin(particle.spin)),
  )

  tile.append(
    info,
    element('div', 'symbol', particle.symbol),
    element('div', 'name', particle.name),
  )
  return tile
}

button.addEventListener('click', () => {
  // valueAsNumber is NaN for an empty field; clampCount handles that case.
  const count = clampCount(countInput.valueAsNumber)
  countInput.value = String(count) // show the value actually used
  const maxConstituents = clampMaxConstituents(maxConstituentsInput.valueAsNumber)
  maxConstituentsInput.value = String(maxConstituents)

  const generated = generateParticles(count)
  result.replaceChildren(...generated.map(createTile))

  hadronRows = listHadrons(buildInventory(generated), maxConstituents)
  hadronPanel.hidden = false
  renderHadronList(hadronList, hadronRows, showAllInput.checked)
})

showAllInput.addEventListener('change', () => {
  renderHadronList(hadronList, hadronRows, showAllInput.checked)
})
