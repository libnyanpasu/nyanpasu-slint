// What `nyanpasu-theme` has to compute, written on the official
// `@material/material-color-utilities` package.
import {
  argbFromHex,
  Blend,
  Hct,
  SchemeContent,
  SchemeExpressive,
  SchemeFidelity,
  SchemeFruitSalad,
  SchemeMonochrome,
  SchemeNeutral,
  SchemeRainbow,
  SchemeTonalSpot,
  SchemeVibrant,
} from '@material/material-color-utilities'

/** `DEFAULT_SOURCE` of `nyanpasu-theme`. */
const DEFAULT_SOURCE = argbFromHex('#1867c0')

const SCHEMES = {
  TonalSpot: SchemeTonalSpot,
  Expressive: SchemeExpressive,
  Fidelity: SchemeFidelity,
  Content: SchemeContent,
  Neutral: SchemeNeutral,
  Monochrome: SchemeMonochrome,
  Vibrant: SchemeVibrant,
  Rainbow: SchemeRainbow,
  FruitSalad: SchemeFruitSalad,
}

/** The variants by the names of the Rust `ThemeVariant`. */
export const VARIANTS = Object.keys(SCHEMES)

/** The roles in the order of the Rust `Role`. */
export const ROLES = [
  'primary',
  'onPrimary',
  'primaryContainer',
  'onPrimaryContainer',
  'secondary',
  'onSecondary',
  'secondaryContainer',
  'onSecondaryContainer',
  'tertiary',
  'onTertiary',
  'tertiaryContainer',
  'onTertiaryContainer',
  'error',
  'onError',
  'errorContainer',
  'onErrorContainer',
  'background',
  'onBackground',
  'surface',
  'onSurface',
  'surfaceDim',
  'surfaceBright',
  'surfaceContainerLowest',
  'surfaceContainerLow',
  'surfaceContainer',
  'surfaceContainerHigh',
  'surfaceContainerHighest',
  'surfaceVariant',
  'onSurfaceVariant',
  'surfaceTint',
  'outline',
  'outlineVariant',
  'shadow',
  'scrim',
  'inverseSurface',
  'inverseOnSurface',
  'inversePrimary',
  'primaryFixed',
  'primaryFixedDim',
  'onPrimaryFixed',
  'onPrimaryFixedVariant',
  'secondaryFixed',
  'secondaryFixedDim',
  'onSecondaryFixed',
  'onSecondaryFixedVariant',
  'tertiaryFixed',
  'tertiaryFixedDim',
  'onTertiaryFixed',
  'onTertiaryFixedVariant',
]

// The hues the Material roles lack, at the tones of the `primary` role.
function syntax(source, scheme, tone) {
  const harmonized = (color) => {
    const { hue, chroma } = Hct.fromInt(
      Blend.harmonize(argbFromHex(color), source),
    )

    return Hct.from(hue, Math.min(chroma, 48), tone).toInt()
  }

  const green = harmonized('#4caf50')
  const orange = harmonized('#ff9800')

  return {
    foreground: scheme.onSurface,
    comment: scheme.outline,
    keyword: scheme.primary,
    function: scheme.tertiary,
    constant: orange,
    string: green,
    stringExpression: green,
    parameter: scheme.secondary,
    punctuation: scheme.onSurfaceVariant,
    link: scheme.primary,
    inserted: green,
    deleted: scheme.error,
    changed: orange,
  }
}

/** The JSON of the Rust `Theme` for these settings. */
export function oracleTheme({
  source = DEFAULT_SOURCE,
  variant = 'TonalSpot',
  contrastLevel = 0,
  specVersion = '2025',
} = {}) {
  const hct = Hct.fromInt(source)
  const scheme = (isDark) => {
    const colors = new SCHEMES[variant](hct, isDark, contrastLevel, specVersion)

    return Object.fromEntries(ROLES.map((role) => [role, colors[role]]))
  }
  const schemes = { light: scheme(false), dark: scheme(true) }

  return {
    source,
    schemes,
    syntax: {
      light: syntax(source, schemes.light, 40),
      dark: syntax(source, schemes.dark, 80),
    },
  }
}
