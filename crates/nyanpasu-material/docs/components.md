# Components

What the library has, the feature that each component needs, and where it differs from the web
interface. The web's side is `frontend/ui/src` of
[Clash Nyanpasu](https://github.com/libnyanpasu/clash-nyanpasu/tree/369cd74b98850dad8f1ecb1008a6188625574319/frontend/ui/src).
[design.md](design.md) says how to use them together.

A component marked *not compared* is older than the comparison with the web, and gets its specimens
together with the changes that bring it in line.

| Component | Feature | On the web | Compared |
| --- | --- | --- | --- |
| `Button`, `IconButton` | `button` | `button` | *not compared* |
| `LinearProgress`, `CircularProgress` | `progress` | `progress` | yes |
| `Progress` | `progress` | `progress` | no: `LinearProgress` replaces it |
| `Segmented` | `segmented` | `segmented-button` | *not compared* |
| `Slider` | `slider` | `slider` | yes |
| `StatusShape` | `status-icon` | none | *not compared* |
| `StepMark` | `step-mark` | none | none to compare with |
| `Switch`, `SwitchItem` | `switch` | `switch` | yes |
| `ToggleTile` | `toggle-tile` | none | none to compare with |

`Theme`, `Motion`, `Shape`, `Icon`, `Icons`, `FocusRing`, `StateLayer` and `Ripple` are always
there, for components of your own.

## Switch

```slint
import { Switch, SwitchItem } from "@nyanpasu-material";

SwitchItem {
    text: "Start with the system";
    checked <=> root.auto-start;
    toggled => { root.save(); }
}
```

`Switch` is the control alone; give it a `label` for screen readers. `SwitchItem` is a row of a
settings list and takes the label from its `text`. More lines go inside it, below the name. Only the
switch reacts to a click, not the whole row, as on the web.

Space and Return toggle it. Set `surface` to the color behind it if that is not `canvas`. While
`loading` a ring turns in its thumb; it still toggles.

## Progress

```slint
import { CircularProgress, LinearProgress, ProgressSize } from "@nyanpasu-material";

LinearProgress { label: "Download"; value: root.received / root.total; size: ProgressSize.medium; }
CircularProgress { label: "Connecting"; indeterminate: true; width: 20px; }
```

`value` goes from 0 to 1, not to 100 as on the web. `variant` makes either of them wavy.
`LinearProgress` fills the width of its parent and has a dot at its end, which `stop-indicator`
turns off. `CircularProgress` takes a `thickness`, any `width`, and shows what is inside it in its
middle. `indicator-color` and `track-color` change the colors.

Without animations a flat ring that has no value is closed, as on the web, and a bar that has no
value stands in the middle. The web lets that bar run on.

## Slider

```slint
import { Slider, SliderSize } from "@nyanpasu-material";

Slider {
    label: "Font size";
    minimum: 10;
    maximum: 24;
    value <=> root.font-size;
    released(size) => { root.save(size); }
}
```

It fills the width of its parent. `changed` reports every value on the way, `released` the last one
after a drag or a held key, as `onValueChange` and `onValueCommit` do on the web. A `step` of 0
allows any value.

The arrow keys move by a step, Page Up and Page Down by a tenth of the range, Home and End to its
ends.

Differences:

- The gap inside the focus ring shows what is behind the slider. The web leaves it white in both
  modes, because the class names no offset color.
