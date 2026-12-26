# Design of native windows

The design language of Clash Nyanpasu is written down once, in the [design
language](https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/design-language.md)
of its web interface. It holds for native windows too. This document says only what differs in a
native window, and how to follow the rest with `nyanpasu-material`. Values that the code has, such
as radii, springs and colors, are not repeated here: they are in `ui/theme.slint`, and the tests of
`nyanpasu-material-compare` hold them against the web.

The links go to a fixed commit. `compare/capture.mjs` reports when a section that this document
builds on has changed.

Some rules name a component that is not in the library yet; [components.md](components.md) lists
what is.

## Colors

- Take every color from `Theme.colors`. It has all roles of the web under the same names, so
  `bg-surface-container-high` is `Theme.colors.surface-container-high`. Do not write a literal, and
  do not derive a color from another; a new role goes into `Tokens` first.
- `X` goes with `on-X`, as in [Color pairing, states, and
  borders][color-pairing-states-and-borders].
- The [surface ladder][standardized-a17-tonal-surface-ladder] has fewer steps here, because a native
  window has no navigation bars:

| Region | Color |
| --- | --- |
| The background of a window | `canvas`: `surface-container-low` in light mode, `background` in dark mode |
| Cards, rows of settings, tiles that are off | `card`: `surface-container-lowest`, and `surface-container` in dark mode |
| Menus, dialogs and popovers | `surface-container-high` |
| Tracks, filled inputs, neutral badges | `surface-container-highest` |
| Tooltips | `inverse-surface` with `inverse-on-surface` |

- `canvas` and `card` exist because the web picks another role in each mode there. Everything else
  is one role in both modes.
- The colors that do not follow the theme, such as `red-container`, `ok`, `series-1` and `syntax-*`,
  have the uses that the web [permits][permitted-non-dynamic-color-exceptions]. The [mistakes to
  avoid][must-not-anti-patterns] are the same as well.

### Disabled controls

The web gives a disabled control an opacity. Slint paints each element on its own, so with an
opacity the parts that lie on each other show through. A control here mixes its colors with
`surface`, the color behind it, instead. Set `surface` when a control is on anything but `canvas`.

Where nothing lies on anything else, as in a `Button`, the text and the icon are `on-surface` at 38%
and the background is `on-surface` at 12%, on whatever is behind.

## Shape

`Shape` has the [10 steps][m3e-10-step-shape-scale-and-tailwind-radius-utilities] of the web by
their names: `rounded-extra-large` is `Shape.extra-large`. The web draws the corners as
superellipses and Slint as circles. That is less than a pixel apart up to `large`, and about 1.6px
at `extra-large`.

## Text

- `configure_fonts(language)` registers the bundled Inter and chooses the CJK fallbacks by the
  language of the application. Without it Han characters may take the forms of another language.
- `apply_theme!` sets `Theme.font-family`. Give it to `default-font-family` of each window.
- Inter comes in the weights 400, 500 and 600. The web's 700 becomes 600.
- Leave room for translations: a text that may not wrap needs `overflow: elide`.

## Motion

- Take springs and durations from `Motion`. The spatial springs are for position, size and corners;
  the effects springs, which do not overshoot, are for color and opacity.
- A component with a duration of its own passes it through `Motion.unless-reduced`, so that nothing
  moves for people who turned animations off.
- Set `Theme.reduced-motion` from `platform::prefers_reduced_motion()` when a window is made. Slint
  itself reads that setting only on Windows, and does not stop what repeats.
- What repeats takes its time from `animation-tick()`. Do not store the tick in a property or give it
  to `mod`: both have 32 bits, and in a program that runs for days the animation starts to stutter.
- What follows the pointer or a scroll position does so directly, without an animation, as in
  [gesture- and scroll-driven motion][gesture--and-scroll-driven-motion].
- [Popups][popup-reveal-motion] fade and move by 6px, without the scaling of the web: the software
  renderer, which Windows and macOS use, cannot scale text.

## Input and accessibility

- Everything that a pointer can do, the keyboard can. Tab moves between controls; the arrow keys
  move inside one.
- The focus ring shows only after a key moved the focus. Give the reasons of the `FocusScope` to
  `FocusRing.focus-gained`.
- Being disabled does not take the focus away in Slint. A control checks `enabled` before it acts on
  a key.
- Set `accessible-role`, `accessible-label`, the state and the actions. A control whose name is
  beside it repeats the name in `label`.
- A field shows that it has the focus after a click too, since that is where the keys go.
- A window with a field needs `select_overlay_backend_with` and `text_input`, or the IME is off on
  Windows.

## Windows

- A window without a frame has no shadow and no blur. A shadow would have to be part of the window,
  where it takes clicks meant for what is behind. The [glass
  surfaces][android-17-frosted-translucency] of the web take their opaque fallback, which the web
  also has.
- Inside a normal window, dialogs, floating buttons and popovers may have a shadow.
- Windows place themselves only where the system lets them. Wayland does not: see
  `platform::is_wayland`.
- The [width tiers][adaptive-width-tiers] apply to a window that can be resized. A window of a fixed
  size is made for one of them.

## Menus

[Context menus][context-menus] look like on the web. A menu that belongs to the system, such as the
one of the tray icon, also behaves like one:

- Each level is a window of its own, beside the row that opened it. A submenu never replaces its
  parent, and there is no row to go back.
- Hovering opens a submenu, and so does the arrow key that points to it. The other one closes it.
- The parents stay visible, with the row that leads to the open submenu highlighted.
- Labels are at the start of the row. A value that belongs to the row, such as a delay, is at its
  end.

Use `menu::Menu` for these. A menu inside a window is a component.

## Dialogs

- The [actions][dialog-and-modal-actions] are as on the web: the confirming one is filled and last,
  the one before it is a text button, and anything else is at the other end of the row.
- A dialog that is a window of its own has the same distances inside, and no scrim.
- An overlay inside a window [stays below the title
  bar][keep-floating-overlays-clear-of-window-chrome], so the window can still be moved and closed.
- What closes a dialog, and when its content goes away, follows [the
  web][compose-modals-and-preserve-their-lifecycle].

## Settings

[The control follows from the value][choose-the-control-for-a-setting-value]: a `Switch` for on and
off, a `Select` for one of a fixed set, a `Slider` only where the exact number does not matter.
A `SegmentedButton` changes what a view shows and is not for editing a setting. The tray menu is the
exception, where a `Segmented` picks the proxy mode, as there is no room for a `Select`.

Use `released` of a slider to save its value and `changed` to preview it.

## Messages

- [A message is one sentence][transient-feedback-hierarchy-unified-toast-pill-vs-noticecard] without
  a title, and only for what the user cannot see otherwise.
- `toast::Toast` is a window at the bottom of the screen. It is for what happens while no window of
  the application is open, such as a hotkey that turned the proxy on. In a window the message
  belongs inside it.
- What failed, or waits for an answer, is a `NoticeCard` that stays until it is closed. The button
  that did something tells of it itself where it can: a `CopyButton` needs no message.

## Layers and scrolling

- Slint paints in the order of declaration. Declare the
  [layers][floating-layer-stacking-and-automatic-bottom-clearance] from bottom to top: content, bar,
  floating buttons, dock, dialog, message. Nothing uses `z`.
- [Floating buttons][floating-actions-and-fab-hierarchy] keep the web's sizes and order. Leave the
  height of what floats free at the end of the content.
- [Scrolling content][scrollable-regions] fades at an edge only while there is more in that
  direction.
- [Widgets][dashboard-widgets-and-android-home-screen-widgets] never scroll. Their
  [charts][data-overview-grids-and-filter-docks] fill the background of the card, behind the text.

## Components first

[Look for a component][build-ui-from-project-components] before drawing something. Text fields are
`outlined` unless their surroundings are not. Whenever a component is added or changed (including
new variants, states, icons or tokens), update its specimen in both `crates/nyanpasu-gallery`
(`ui/pages/`) and `crates/nyanpasu-material/ui/gallery.slint` in the same change.

[adaptive-width-tiers]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/design-language.md#adaptive-width-tiers
[android-17-frosted-translucency]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/design-language.md#android-17-frosted-translucency
[build-ui-from-project-components]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/typescript.md#build-ui-from-project-components
[choose-the-control-for-a-setting-value]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/typescript.md#choose-the-control-for-a-setting-value
[color-pairing-states-and-borders]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/design-language.md#color-pairing-states-and-borders
[compose-modals-and-preserve-their-lifecycle]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/typescript.md#compose-modals-and-preserve-their-lifecycle
[context-menus]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/design-language.md#context-menus
[dashboard-widgets-and-android-home-screen-widgets]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/design-language.md#dashboard-widgets-and-android-home-screen-widgets
[data-overview-grids-and-filter-docks]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/design-language.md#data-overview-grids-and-filter-docks
[dialog-and-modal-actions]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/design-language.md#dialog-and-modal-actions
[floating-actions-and-fab-hierarchy]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/design-language.md#floating-actions-and-fab-hierarchy
[floating-layer-stacking-and-automatic-bottom-clearance]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/design-language.md#floating-layer-stacking-and-automatic-bottom-clearance
[gesture--and-scroll-driven-motion]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/design-language.md#gesture--and-scroll-driven-motion
[keep-floating-overlays-clear-of-window-chrome]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/typescript.md#keep-floating-overlays-clear-of-window-chrome
[m3e-10-step-shape-scale-and-tailwind-radius-utilities]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/design-language.md#m3e-10-step-shape-scale-and-tailwind-radius-utilities
[must-not-anti-patterns]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/design-language.md#must-not-anti-patterns
[permitted-non-dynamic-color-exceptions]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/design-language.md#permitted-non-dynamic-color-exceptions
[popup-reveal-motion]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/design-language.md#popup-reveal-motion
[scrollable-regions]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/design-language.md#scrollable-regions
[standardized-a17-tonal-surface-ladder]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/design-language.md#standardized-a17-tonal-surface-ladder
[transient-feedback-hierarchy-unified-toast-pill-vs-noticecard]: https://github.com/libnyanpasu/clash-nyanpasu/blob/369cd74b98850dad8f1ecb1008a6188625574319/docs/development/design-language.md#transient-feedback-hierarchy-unified-toast-pill-vs-noticecard
