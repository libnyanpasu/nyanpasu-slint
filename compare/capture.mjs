// Takes the pictures and measurements of the web interface that
// `nyanpasu-material-compare` holds the Slint components against.
//
//   node capture.mjs [specimen…]
//
// `NYANPASU_WEB_REPOSITORY` names a clone to take the web interface from
// instead of GitHub.
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import { pathToFileURL } from 'node:url'

const HERE = import.meta.dirname
const WEB = path.join(HERE, '../target/web-reference')
const GALLERY = path.join(WEB, 'frontend/gallery')
const OUT = path.join(HERE, 'reference')
const readJson = (file) => JSON.parse(readFileSync(file, 'utf8'))
const writeJson = (file, value) =>
  writeFileSync(file, `${JSON.stringify(value, null, 2)}\n`)

const { repository, rev, scale, guides } = readJson(path.join(HERE, 'reference.json'))
const specimens = readJson(path.join(HERE, 'specimens.json'))
const wanted = process.argv.slice(2)

function run(command, ...args) {
  execFileSync(command, args, { cwd: WEB, stdio: 'inherit' })
}

/** Puts the web interface at `rev` into `WEB` and installs what it needs. */
function checkOut() {
  const marker = path.join(WEB, 'REV')
  if (existsSync(marker) && readFileSync(marker, 'utf8').trim() === rev) return
  rmSync(WEB, { recursive: true, force: true })
  mkdirSync(WEB, { recursive: true })
  run('git', 'init', '--quiet')
  const from = process.env.NYANPASU_WEB_REPOSITORY ?? repository
  run('git', 'fetch', '--quiet', '--depth', '1', from, rev)
  run('git', 'checkout', '--quiet', 'FETCH_HEAD')
  run(
    'pnpm',
    'install',
    '--frozen-lockfile',
    '--filter',
    '@nyanpasu/gallery...',
    '--filter',
    '@nyanpasu/monorepo',
  )
  writeFileSync(marker, `${rev}\n`)
}

/** The values of the design that are numbers in the web's source. */
function tokens() {
  const source = (file) => readFileSync(path.join(WEB, 'frontend', file), 'utf8')
  const styles = 'theme/src/styles'

  const colors = { light: {}, dark: {} }
  for (const file of ['theme.css', 'tokens.css']) {
    let mode = 'light'
    for (const line of source(`${styles}/${file}`).split('\n')) {
      if (/^\S.*\{$/.test(line)) mode = line.includes('.dark') ? 'dark' : 'light'
      const color = /^\s*--color-(?:md-)?([a-z0-9-]+): #([0-9a-f]+);/.exec(line)
      if (!color) continue
      const [, name, hex] = color
      colors[mode][name] = `#${hex.length === 3 ? hex.replace(/./g, '$&$&') : hex}`
    }
  }

  const radii = {}
  for (const [, name, rem] of source(`${styles}/tokens.css`).matchAll(
    /--radius-([a-z-]+): ([\d.]+)rem;/g,
  )) {
    radii[name] = Number(rem) * 16
  }

  const springs = {}
  const spring = /(\w+)(?:: | = )\{\s*type: 'spring' as const,\s*stiffness: ([\d.]+),\s*damping: ([\d.]+),\s*mass: 1,/g
  for (const [file, ...groups] of [
    ['ui/src/m3e-motion.ts', 'expressive', 'standard'],
    ['ui/src/switch.tsx'],
  ]) {
    const text = source(file)
    const starts = groups.map((group) => [group, text.indexOf(`  ${group}: {`)])
    for (const { 1: name, 2: stiffness, 3: damping, index } of text.matchAll(spring)) {
      const group = starts.findLast(([, start]) => start < index)?.[0]
      springs[group ? `${group}.${name}` : name] = {
        stiffness: Number(stiffness),
        damping: Number(damping),
      }
    }
  }
  return { colors, radii, springs }
}

/**
 * Fails if a section that `docs/design.md` builds on is not what it was when
 * the document was written. After bringing the document up to date, put the
 * hash from the message into `reference.json`.
 */
function checkGuides() {
  const changed = []
  for (const [file, sections] of Object.entries(guides)) {
    const text = readFileSync(path.join(WEB, 'docs/development', file), 'utf8')
    const current = new Map(
      text.split(/^## /m).map((section) => {
        const end = section.indexOf('\n')
        const hash = createHash('sha256').update(section.slice(end + 1))
        return [section.slice(0, end), hash.digest('hex').slice(0, 16)]
      }),
    )
    for (const [title, hash] of Object.entries(sections)) {
      const now = current.get(title)
      if (now !== hash) changed.push(`${file}, "${title}": ${now ?? 'gone'}`)
    }
  }
  if (changed.length) {
    throw new Error(`docs/design.md may be out of date:\n${changed.join('\n')}`)
  }
}

/** Takes screenshots until nothing moves any more. */
async function settledScreenshot(page, clip) {
  // Some springs stand still for a moment before they move anything.
  await page.waitForTimeout(400)
  let last
  let same = 0
  for (let tries = 0; tries < 60; tries++) {
    const shot = await page.screenshot({ clip })
    same = last?.equals(shot) ? same + 1 : 0
    if (same === 3) return shot
    last = shot
    await page.waitForTimeout(30)
  }
  throw new Error('the specimen never comes to rest')
}

/** Where the component, its parts and its text are, in the canvas. */
function measure({ root, parts = {} }) {
  const bounds = ({ x, y, width, height }) =>
    [x, y, width, height].map((value) => Math.round(value * 1000) / 1000)
  const find = (selector) => {
    const element = document.querySelector(selector)
    if (!element) throw new Error(`no ${selector}`)
    return bounds(element.getBoundingClientRect())
  }
  const text = []
  const canvas = document.getElementById('canvas').getBoundingClientRect()
  const walker = document.createTreeWalker(
    document.getElementById('canvas'),
    NodeFilter.SHOW_TEXT,
  )
  while (walker.nextNode()) {
    const range = document.createRange()
    range.selectNodeContents(walker.currentNode)
    const rect = range.getBoundingClientRect()
    // An element without a box of its own counts as invisible.
    let box = walker.currentNode.parentElement
    while (getComputedStyle(box).display === 'contents') box = box.parentElement
    // Not the copies of a label that only make room for it, nor what a text
    // area starts with, nor what is folded away to the side.
    const visible = box.checkVisibility({ visibilityProperty: true })
    if (!visible || rect.width === 0 || box.getBoundingClientRect().width === 0) continue
    // Not the second copy of a marquee, before it moves into sight.
    if (rect.left < canvas.right) text.push(bounds(rect))
  }
  return {
    root: find(root),
    parts: Object.fromEntries(
      Object.entries(parts).map(([name, selector]) => [name, find(selector)]),
    ),
    text,
  }
}

/** Joins the pictures of a specimen: a column per state, light above dark. */
async function joined(page, shots, [width, height]) {
  const encoded = shots.map((row) => row.map((shot) => shot.toString('base64')))
  const url = await page.evaluate(
    async ([rows, width, height]) => {
      const canvas = document.createElement('canvas')
      canvas.width = width * rows[0].length
      canvas.height = height * rows.length
      const context = canvas.getContext('2d')
      for (const [y, row] of rows.entries()) {
        for (const [x, data] of row.entries()) {
          const image = new Image()
          image.src = `data:image/png;base64,${data}`
          await image.decode()
          context.drawImage(image, x * width, y * height)
        }
      }
      return canvas.toDataURL('image/png')
    },
    [encoded, width * scale, height * scale],
  )
  return Buffer.from(url.split(',')[1], 'base64')
}

checkOut()
checkGuides()
const site = path.join(GALLERY, 'compare')
rmSync(site, { recursive: true, force: true })
cpSync(path.join(HERE, 'web'), site, { recursive: true })
mkdirSync(OUT, { recursive: true })
writeJson(path.join(OUT, 'tokens.json'), tokens())

const load = (file) => import(pathToFileURL(path.join(WEB, file)))
const { createServer } = await load('frontend/gallery/node_modules/vite/dist/node/index.js')
const { chromium } = await load('node_modules/playwright/index.mjs')
// Vite and its plugins look for the web's files from here.
process.chdir(GALLERY)
const server = await createServer({
  configFile: path.join(GALLERY, 'vite.config.ts'),
  server: { port: 0 },
})
await server.listen()
// Without this the width of every letter is rounded to a whole pixel, which no
// browser with a window does.
const options = { args: ['--font-render-hinting=none'] }
const browser = await chromium.launch(options).catch(() => {
  run('pnpm', 'exec', 'playwright', 'install', 'chromium')
  return chromium.launch(options)
})

try {
  const context = await browser.newContext({
    deviceScaleFactor: scale,
    viewport: { width: 1000, height: 800 },
  })
  const page = await context.newPage()
  page.on('pageerror', (error) => console.error(String(error)))
  await page.goto(`${server.resolvedUrls.local[0]}compare/index.html`)
  await page.waitForFunction(() => window.show)
  const drawing = await context.newPage()

  const known = await page.evaluate(() => window.ids)
  const listed = specimens.map(({ id }) => id)
  if (known.join() !== listed.join()) {
    throw new Error(`specimens.tsx has ${known}, specimens.json has ${listed}`)
  }

  const file = path.join(OUT, 'measurements.json')
  const measurements = existsSync(file) ? readJson(file).specimens : {}
  for (const specimen of specimens) {
    const { id, size, states = ['default'] } = specimen
    if (wanted.length && !wanted.includes(id)) continue
    await page.emulateMedia({
      reducedMotion: specimen['reduced-motion'] ? 'reduce' : 'no-preference',
      contrast: specimen.contrast ? 'more' : 'no-preference',
    })
    const [width, height] = size
    const [x, y] = specimen.pointer ?? [width / 2, height / 2]
    const shots = []
    for (const dark of [false, true]) {
      const row = []
      for (const state of states) {
        await page.mouse.move(990, 790)
        await page.evaluate(
          ([specimen, disabled, dark]) => window.show(specimen, disabled, dark),
          [specimen, state === 'disabled', dark],
        )
        await page.evaluate(() => document.fonts.ready)
        if (state === 'hovered' || state === 'pressed') await page.mouse.move(x, y)
        if (state === 'pressed') await page.mouse.down()
        if (state === 'focused') {
          await page.locator('#before').focus()
          await page.keyboard.press('Tab')
        }
        const time = specimen.time ?? specimen['since-shown']
        if (time !== undefined) {
          await page.evaluate(async (time) => {
            // Some animations start only after the first frames.
            for (let frame = 0; frame < 5; frame++) await new Promise(requestAnimationFrame)
            for (const animation of document.getAnimations()) {
              animation.pause()
              animation.currentTime = time
            }
          }, time)
        }
        row.push(await settledScreenshot(page, { x: 0, y: 0, width, height }))
        const measured = await page.evaluate(measure, specimen)
        if (!dark) (measurements[id] ??= {})[state] = measured
        if (state === 'pressed') await page.mouse.up()
      }
      shots.push(row)
    }
    writeFileSync(path.join(OUT, `${id}.png`), await joined(drawing, shots, size))
    console.log(id)
  }
  writeJson(file, {
    browser: browser.version(),
    specimens: Object.fromEntries(listed.map((id) => [id, measurements[id]])),
  })
} finally {
  await browser.close()
  await server.close()
}
