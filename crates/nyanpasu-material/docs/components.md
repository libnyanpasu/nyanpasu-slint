# Components

What the library has, the feature that each component needs, and where it differs from the web
interface. The web's side is `frontend/ui/src` of
[Clash Nyanpasu](https://github.com/libnyanpasu/clash-nyanpasu/tree/369cd74b98850dad8f1ecb1008a6188625574319/frontend/ui/src).
[design.md](design.md) says how to use them together.

A component marked *not compared* is older than the comparison with the web, and gets its specimens
together with the changes that bring it in line.

| Component | Feature | On the web | Compared |
| --- | --- | --- | --- |
| `Alert` | `alert` | `alert` | yes |
| `Badge`, `BadgeDot` | `badge` | `badge` | yes |
| `Button`, `IconButton` | `button` | `button` | *not compared* |
| `Card`, `CardHeader`, `CardContent`, `CardFooter` | `card` | `card` | yes |
| `EmptyState` | `empty-state` | `empty-state` | yes |
| `FloatingSurface`, `GlassControlGroup` | `glass-surface` | `glass-surface`, `glass-control-group` | yes |
| `Kbd` | `kbd` | `kbd` | yes, in Inter |
| `LinearProgress`, `CircularProgress` | `progress` | `progress` | yes |
| `Progress` | `progress` | `progress` | no: `LinearProgress` replaces it |
| `Segmented` | `segmented` | `segmented-button` | *not compared* |
| `Separator`, `VerticalSeparator` | `separator` | `separator` | yes |
| `Skeleton` | `skeleton` | `skeleton` | yes |
| `Slider` | `slider` | `slider` | yes |
| `StatusShape` | `status-icon` | none | *not compared* |
| `StepMark` | `step-mark` | none | none to compare with |
| `Switch`, `SwitchItem` | `switch` | `switch` | yes |
| `ToggleTile` | `toggle-tile` | none | none to compare with |

`Theme`, `Motion`, `Shape`, `Icon`, `Icons`, `FocusRing`, `StateLayer` and `Ripple` are always
there, for components of your own.

Two differences are everywhere. The corners are arcs. The web's are superellipses, which Slint does
not have. And the web sets a line height, which Slint does not have. One line of text takes the
height it has on the web, but where a text wraps, its lines stand closer.

## Card

```slint
import { Button, Card, CardContent, CardFooter, CardHeader, GroupPosition } from "@nyanpasu-material";

Card {
    CardHeader { text: "Core"; divider: true; }
    CardContent { position: GroupPosition.last; Text { text: "Running"; } }
    CardFooter { Button { text: "Restart"; } }
}
```

The parts are optional and stand below each other. `CardContent` cannot see what is around it: say
`only`, `first` or `last` where it has no header above or no footer below, for the wider margin at
the edge. What is inside `CardHeader` comes after the text.

`variant` is `basic`, `raised` or `outline`. The web hands the `divider` of the card on to its
header and footer; here each of them has its own.

The buttons of `CardFooter` stand in the order they are written, and the last one is at the end. The
web reverses them.

## Alert and EmptyState

```slint
import { Alert, AlertTone, Button, EmptyState, Icons } from "@nyanpasu-material";

Alert {
    tone: AlertTone.warning;
    icon: Icons.warning;
    title: "The port is taken";
    description: "Another program listens on 7890.";
    Button { text: "Change"; }
}
EmptyState { message: "No connections"; description: "The core is not running."; }
```

What is inside an `Alert` stands at its end, and what is inside an `EmptyState` below its text. Both
tell a screen reader when they appear; an `error` interrupts it.

The web's `tone` of `EmptyState` is missing, because both of its values look the same.

## Badge and Kbd

```slint
import { Badge, BadgeDot, BadgeSize, BadgeVariant, Kbd } from "@nyanpasu-material";

Badge { text: "Beta"; variant: BadgeVariant.primary; }
Badge { text: "12"; size: BadgeSize.count; variant: BadgeVariant.error; label: "12 updates"; }
BadgeDot { label: "There is an update"; }
Kbd { text: "Ctrl"; }
```

None of them gets narrower than its text. The web's size `dot` is `BadgeDot` here. Screen readers
pass over a dot without a `label`.

`Kbd` is in `Theme.mono-font-family`, the first of the web's list that the system has.

## Skeleton and Separator

```slint
import { Separator, Skeleton, SkeletonVariant, VerticalSeparator } from "@nyanpasu-material";

Skeleton { variant: SkeletonVariant.circular; height: 32px; }
Skeleton { variant: SkeletonVariant.text; }
Separator { }
```

Both fill the width of their parent, and `VerticalSeparator` its height. Only a circle is as wide as
it is high. Without animations a `Skeleton` stands still.

## FloatingSurface and GlassControlGroup

```slint
import { FloatingSurface, GlassControlGroup, IconButton, Icons, Shape } from "@nyanpasu-material";

FloatingSurface { border-radius: Shape.large; Text { text: "Above the content"; } }
GlassControlGroup { IconButton { label: "Close"; } }
```

They are for what floats inside an ordinary window: a transparent window of its own has no shadow,
see [design.md](design.md). The renderers cannot blur what is behind, so `glass` is opaque, as the web
shows it to those who ask for more contrast.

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
