import './style.css'
import {
  clampCount,
  generateParticles,
  MAX_COUNT,
  MIN_COUNT,
  type GeneratedParticle,
} from './generator.ts'
import { formatCharge, formatMass, formatSpin } from './format.ts'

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
  </div>
  <div id="result"></div>
`

const button = app.querySelector<HTMLButtonElement>('#generate')!
const countInput = app.querySelector<HTMLInputElement>('#count')!
const result = app.querySelector<HTMLDivElement>('#result')!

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
  result.replaceChildren(...generateParticles(count).map(createTile))
})
