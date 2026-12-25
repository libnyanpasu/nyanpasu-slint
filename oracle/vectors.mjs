// Writes the vector files the Rust tests of `nyanpasu-color` and
// `nyanpasu-theme` read, from the official `@material/material-color-utilities`.
// CI runs it too: a difference means that the package changed, and then the
// port has to follow before the new files are committed.
import { writeFileSync } from 'node:fs'
import {
  argbFromHex,
  Blend,
  Contrast,
  Hct,
  hexFromArgb,
  QuantizerCelebi,
  Score,
  TonalPalette,
} from '@material/material-color-utilities'
import { oracleTheme, ROLES, VARIANTS } from './theme.mjs'

/** Writes `text` to the `crate/file` fixture. */
function write(path, text) {
  const [crate, file] = path.split('/')

  writeFileSync(
    new URL(`../crates/${crate}/tests/fixtures/${file}`, import.meta.url),
    text,
  )
}

/** A seeded generator, the same as the Rust quantizer's. */
function mulberry32(seed) {
  return () => {
    seed = (seed + 0x6d2b79f5) >>> 0
    let t = seed
    t = Math.imul(t ^ (t >>> 15), t | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}

const hex = (argb) => hexFromArgb(argb).slice(1)
// The Rust side names roles in PascalCase.
const pascal = (name) => name[0].toUpperCase() + name.slice(1)

const HUES = [
  ...Array.from({ length: 30 }, (_, index) => index * 12),
  105,
  110,
  115,
  124.9,
  359.9,
]
const CHROMAS = [0, 4, 16, 36, 48, 84, 120, 200]
const TONES = [0, 1, 5, 10, 25, 40, 50, 60, 75, 90, 95, 98, 99, 99.5, 100]
const CHANNELS = [0, 51, 102, 153, 204, 255]

// The other variants fall back to 2021, which the 2025 rows already cover.
const HAS_2025 = ['TonalSpot', 'Neutral', 'Vibrant', 'Expressive']
const SEEDS = [
  // The default, which is also a blue hue.
  '#1867c0',
  '#808080',
  '#000000',
  '#ffffff',
  '#ff0000',
  // Yellow, cyan and a disliked dark yellow-green.
  '#ffff00',
  '#00897b',
  '#7a6a00',
  // A hue that rounds to 360.
  '#ff008b',
]

// HCT vectors.
{
  const lines = []

  for (const hue of HUES) {
    for (const chroma of CHROMAS) {
      for (const tone of TONES) {
        const argb = Hct.from(hue, chroma, tone).toInt()

        lines.push(`solve ${hue} ${chroma} ${tone} ${hex(argb)}`)
      }
    }
  }

  for (const red of CHANNELS) {
    for (const green of CHANNELS) {
      for (const blue of CHANNELS) {
        const argb = (0xff000000 | (red << 16) | (green << 8) | blue) >>> 0
        const { hue, chroma, tone } = Hct.fromInt(argb)

        lines.push(`read ${hex(argb)} ${hue} ${chroma} ${tone}`)
      }
    }
  }

  write('nyanpasu-color/hct.txt', `${lines.join('\n')}\n`)
}

// Tonal palette, harmonize and contrast vectors.
{
  const lines = []

  // Tone 99 of a yellow palette is the average of its neighbors.
  for (const hue of [30, 104, 105, 115, 124, 125, 260]) {
    const palette = TonalPalette.fromHueAndChroma(hue, 40)

    for (const tone of [0, 40, 98, 99, 100]) {
      lines.push(`tone ${hue} 40 ${tone} ${hex(palette.tone(tone))}`)
    }
  }

  const colors = [
    '#4caf50',
    '#ff9800',
    '#3e64a7',
    '#a73e3e',
    '#808080',
    '#ff008b',
  ]

  for (const design of colors) {
    for (const source of colors) {
      const argb = Blend.harmonize(argbFromHex(design), argbFromHex(source))

      lines.push(`harmonize ${design.slice(1)} ${source.slice(1)} ${hex(argb)}`)
    }
  }

  for (const toneA of [-10, 0, 25, 49, 50, 75, 100, 110]) {
    for (const toneB of [0, 40, 60, 100]) {
      lines.push(
        `ratio ${toneA} ${toneB} ${Contrast.ratioOfTones(toneA, toneB)}`,
      )
    }
  }

  write('nyanpasu-color/primitives.txt', `${lines.join('\n')}\n`)
}

// Dynamic scheme vectors.
{
  const lines = [`roles ${ROLES.map(pascal).join(' ')}`]

  const add = (seed, contrasts) => {
    for (const variant of VARIANTS) {
      const specVersions = HAS_2025.includes(variant)
        ? ['2025', '2021']
        : ['2025']

      for (const specVersion of specVersions) {
        for (const contrastLevel of contrasts) {
          const { schemes } = oracleTheme({
            source: argbFromHex(seed),
            variant,
            specVersion,
            contrastLevel,
          })

          for (const mode of ['light', 'dark']) {
            const colors = ROLES.map((role) => hex(schemes[mode][role]))

            lines.push(
              `${seed.slice(1)} ${variant} ${pascal(mode)} ${specVersion} ${contrastLevel} ${colors.join(' ')}`,
            )
          }
        }
      }
    }
  }

  for (const seed of SEEDS) {
    add(seed, [0])
  }

  // The contrast curves depend on the variant far more than on the seed, so
  // the other levels, between and at the curves' points, take three seeds.
  for (const seed of ['#1867c0', '#ffff00', '#ff008b']) {
    add(seed, [-1, -0.5, 0.25, 0.5, 0.75, 1])
  }

  write('nyanpasu-color/scheme.txt', `${lines.join('\n')}\n`)
}

// The Rust quantizer replaces `Math.random` with `mulberry32`.
const argbText = (argb) => (argb >>> 0).toString(16).padStart(8, '0')

function quantize(pixels, maxColors) {
  const { random } = Math
  Math.random = mulberry32(0x42688)

  try {
    return QuantizerCelebi.quantize(pixels, maxColors)
  } finally {
    Math.random = random
  }
}

// Images as pixel lists, built from a generator of their own.
function images() {
  const random = mulberry32(1)
  const channel = () => Math.floor(random() * 256)
  const opaque = (red, green, blue) =>
    (0xff000000 | (red << 16) | (green << 8) | blue) >>> 0
  const repeat = (length, value) =>
    Array.from({ length }, (_, index) => value(index))

  const noise = repeat(900, () => opaque(channel(), channel(), channel()))
  const centers = [
    [200, 40, 40],
    [40, 200, 40],
    [40, 40, 200],
    [220, 200, 40],
    [128, 128, 128],
  ]
  const blobs = repeat(600, (index) => {
    const center = centers[index % centers.length]
    const [red, green, blue] = center.map(
      (value) => value + Math.floor(random() * 25) - 12,
    )
    return opaque(red, green, blue)
  })

  return [
    { pixels: repeat(40, (i) => [0xffff0000, 0xff00ff00, 0xff0000ff][i % 3]) },
    { pixels: repeat(20, () => 0xff3e64a7) },
    { pixels: repeat(64, (i) => opaque(i * 4, i * 4, i * 4)) },
    // More distinct colors than clusters.
    { pixels: noise },
    { pixels: blobs },
    // Translucent pixels seed no boxes but are still clustered.
    { pixels: repeat(30, (i) => (i % 2 ? 0x803e64a7 : 0xffa73e3e)) },
    // No opaque pixel: the clusters start at random.
    { pixels: repeat(30, (i) => (i % 3 ? 0x803e64a7 : 0x40a73e3e)) },
    { pixels: [] },
  ]
}

// Quantize and score vectors.
{
  const quantized = []
  const scored = []

  const addScore = (population, desired, fallback, filter) => {
    const colors = Score.score(population, {
      desired,
      fallbackColorARGB: fallback,
      filter,
    }).filter((color) => color !== undefined)

    scored.push(
      [
        'score',
        desired,
        fallback === undefined ? 'none' : argbText(fallback),
        filter,
        ...[...population].map(([argb, count]) => `${argbText(argb)}:${count}`),
        '=>',
        ...colors.map(argbText),
      ].join(' '),
    )
  }

  for (const { pixels } of images()) {
    for (const maxColors of [1, 4, 128]) {
      const result = quantize(pixels, maxColors)

      quantized.push(
        [
          'quantize',
          maxColors,
          ...pixels.map(argbText),
          '=>',
          ...[...result].map(([argb, count]) => `${argbText(argb)}:${count}`),
        ].join(' '),
      )
      addScore(result, 4, 0xff4285f4, true)
    }
  }

  // Hues close together, so that the required distance between them has to
  // shrink before enough colors are found.
  const crowded = new Map(
    Array.from({ length: 12 }, (_, i) => [
      Hct.from(20 + i * 9, 60, 50).toInt(),
      100 - i,
    ]),
  )
  const spread = new Map(
    Array.from({ length: 12 }, (_, i) => [
      Hct.from(i * 30, i * 10, 55).toInt(),
      i === 0 ? 1 : i * 7,
    ]),
  )
  const grays = new Map([
    [0xff101010, 5],
    [0xff808080, 9],
  ])

  for (const population of [crowded, spread, grays, new Map()]) {
    for (const desired of [1, 4, 7]) {
      addScore(population, desired, 0xff4285f4, true)
      addScore(population, desired, undefined, false)
    }
  }
  addScore(grays, 4, undefined, true)

  write(
    'nyanpasu-color/quantize.txt',
    `${[...quantized, ...scored].join('\n')}\n`,
  )
}

// Theme and syntax color vectors.
{
  // The object the web UI receives, to pin the Rust serialization to it.
  write('nyanpasu-theme/theme.txt', `${JSON.stringify(oracleTheme())}\n`)

  const lines = []

  for (const seed of SEEDS) {
    for (const variant of ['TonalSpot', 'Vibrant', 'Monochrome']) {
      const { syntax } = oracleTheme({ source: argbFromHex(seed), variant })

      for (const mode of ['light', 'dark']) {
        lines.push(
          [
            seed.slice(1),
            variant,
            pascal(mode),
            ...Object.values(syntax[mode]).map(hex),
          ].join(' '),
        )
      }
    }
  }

  write('nyanpasu-theme/syntax.txt', `${lines.join('\n')}\n`)
}
