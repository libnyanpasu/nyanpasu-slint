// Shows one specimen of `specimens.tsx` at a time. `capture.mjs` copies this
// directory into the gallery of the web interface and drives it.
import { StrictMode } from 'react'
import { flushSync } from 'react-dom'
import { createRoot } from 'react-dom/client'
import '@csstools/normalize.css/normalize.css'
import '@csstools/normalize.css/opinionated.css'
import '@fontsource-variable/inter'
import '@nyanpasu/theme/styles/theme.css'
import '../src/styles/gallery.css'
import { specimens } from './specimens'

/** The two colors behind components that are not Material roles. */
const CANVASES: Record<string, string> = {
  canvas:
    'bg-surface-container-low dark:bg-background absolute top-0 left-0 grid',
  card: 'bg-surface-container-lowest dark:bg-surface-container absolute top-0 left-0 grid',
}

type Specimen = {
  id: string
  size: [number, number]
  canvas?: string
}

const root = createRoot(document.getElementById('root')!)
let shown = 0

Object.assign(window, {
  ids: Object.keys(specimens),
  show(
    { id, size: [width, height], canvas = 'canvas' }: Specimen,
    disabled: boolean,
    dark: boolean,
  ) {
    document.documentElement.classList.toggle('dark', dark)
    const Component = specimens[id]
    shown += 1
    flushSync(() => {
      root.render(
        <StrictMode key={shown}>
          {/* Tab goes from here to the specimen. */}
          <button id="before" className="absolute -top-20" />
          <div
            id="canvas"
            className={CANVASES[canvas]}
            style={{
              width,
              height,
              padding: 8,
              gridTemplateColumns: '100%',
              placeItems: 'start',
            }}
          >
            <Component disabled={disabled} />
          </div>
        </StrictMode>,
      )
    })
  },
})
