// `@material/material-color-utilities` 0.4.0 leaves the extension off some of
// its imports, which only bundlers accept.
import { registerHooks } from 'node:module'

registerHooks({
  resolve(specifier, context, nextResolve) {
    const isShort = specifier.startsWith('.') && !specifier.endsWith('.js')

    return nextResolve(isShort ? `${specifier}.js` : specifier, context)
  },
})
