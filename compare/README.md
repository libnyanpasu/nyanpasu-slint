# compare

Pictures and measurements of the web interface, for holding `nyanpasu-material` against it.

| File | What it is |
| --- | --- |
| `reference.json` | The commit of the web interface, and the sections of its design guide that `docs/design.md` builds on |
| `specimens.json` | What to compare: the size, the states, points and areas to look at, and the known differences |
| `web/specimens.tsx` | The specimens on the web. Their Slint side is `crates/nyanpasu-material-compare/ui/specimens.slint` |
| `capture.mjs` | Builds the web interface at that commit and writes `reference/` |
| `reference/` | A picture of each specimen, with a column for each state and light above dark; where its parts are; the web's colors, radii and springs |

`cargo test -p nyanpasu-material-compare` needs only the files here. It renders each specimen
without a window, puts it in each state with real pointer and key events, and compares. The pictures
of both sides and their difference are then in `target/tmp/compare/index.html`.

After changing a specimen or the commit:

```sh
cd compare
pnpm capture            # or `node capture.mjs switch-on` for one
pnpm compare            # the same, then the test
```

This needs Git, Node and pnpm, and downloads the web interface and Chromium the first time.
`NYANPASU_WEB_REPOSITORY=<path>` takes the web interface from a clone.

## A new component

1. Add its specimens to `specimens.json`, `web/specimens.tsx` and `specimens.slint`, by the same id
   and in the same order.
2. `pnpm capture`, and look at the picture.
3. Run the test until it passes.
4. What has to stay different goes into `differences`, with the reason, the area and how much of it
   may differ. `docs/components.md` repeats the reason; a test checks that.

## Limits

| What | How far it may be off |
| --- | --- |
| The edges of the component and its parts | 1 physical pixel; 2 logical ones in a direction marked `loose`, where text decides the size |
| The color at a sample point | 2 of 255 in each channel |
| Pixels inside the component, without its text and without the pixels beside an edge | 0.5% may differ by more than 16, in pieces of at most 12 |
| Text | Its extent by 2 logical pixels, its color by 6, its weight by 15% |
| Small shapes, such as icons | Their color by 6, the area they cover by 10% |

The next heavier font is 15.1% to 17.8% heavier, so the limit for text tells weights apart; a test
holds that. Fonts other than Inter depend on the system and are not compared.
