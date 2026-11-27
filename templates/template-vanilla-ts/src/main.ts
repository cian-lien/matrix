import './style.css'
import { setupCounter } from './counter.ts'

document.querySelector<HTMLDivElement>('#app')!.innerHTML = `
  <div>
    <h1>Hello Vite + TypeScript!</h1>
    <div class="card">
      <button id="counter" type="button"></button>
    </div>
    <p class="read-the-docs">
      Click on the button to test HMR
    </p>
  </div>
`

setupCounter(document.querySelector<HTMLButtonElement>('#counter')!)
