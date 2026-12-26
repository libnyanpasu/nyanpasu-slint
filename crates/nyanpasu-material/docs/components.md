# Components

What the library has, the feature that each component needs, and where it differs from the web
interface. The web's side is `frontend/ui/src` of
[Clash Nyanpasu](https://github.com/libnyanpasu/clash-nyanpasu/tree/369cd74b98850dad8f1ecb1008a6188625574319/frontend/ui/src).
[design.md](design.md) says how to use them together.

A component marked *not compared* is older than the comparison with the web, and gets its specimens
together with the changes that bring it in line. Whenever a component is added or changed (including
new variants, states or icons), update its specimen in both
[`nyanpasu-gallery`](../../nyanpasu-gallery/README.md) and `ui/gallery.slint` in the same change.

| Component | Feature | On the web | Compared |
| --- | --- | --- | --- |
| `Accordion`, `AccordionItem` | `accordion` | `accordion` | yes |
| `ActionSwapText`, `ActionSwap` | `action-swap-text` | `action-swap-text` | yes |
| `Alert` | `alert` | `alert` | yes |
| `AnimatedTabs` | `animated-tabs` | `animated-tabs` | yes |
| `AppBar` | `app-bar` | `app-bar` | yes |
| `Badge`, `BadgeDot` | `badge` | `badge` | yes |
| `BottomNavigation` | `bottom-navigation` | `bottom-navigation` | yes |
| `Breadcrumb` | `breadcrumb` | `breadcrumb` | yes |
| `Button`, `IconButton` | `button` | `button` | yes |
| `ConnectedButtonGroup`, `StandardButtonGroup` | `button-group` | `button-group` | yes |
| `Card`, `CardHeader`, `CardContent`, `CardFooter` | `card` | `card` | yes |
| `Checkbox` | `checkbox` | `checkbox` | yes |
| `FilterChip`, `AssistChip`, `SuggestionChip`, `InputChip`, `ChipGroup` | `chip` | `chip` | yes |
| `CodeBlock`, `InlineCode` | `code-block` | `code-block` | yes, in Inter |
| `Collapsible`, `CollapsibleContent`, `Chevron` | `collapsible` | `collapsible` | yes |
| `CopyButton` | `copy-button` | `copy-button` | yes |
| `EmptyState` | `empty-state` | `empty-state` | yes |
| `Field`, `FieldControl`, `Label` | `field` | `field` | yes |
| `FloatingToolbar`, `FloatingToolbarContainer` | `floating-toolbar` | `floating-toolbar` | yes |
| `FloatingSurface`, `GlassControlGroup` | `glass-surface` | `glass-surface`, `glass-control-group` | yes |
| `OverlaySurface`, `PopupReveal` | `glass-surface` | none | none to compare with |
| `HighlightText` | `highlight-text` | `highlight-text` | yes |
| `Input`, `PasswordInput`, `NumericInput`, `Textarea` | `input` | `input` | yes |
| `ItemGroup`, `ItemSection`, `Item`, `ItemAction`, `ItemSwitch`, `ItemSplitSwitch` | `item-group` | `item-group` | yes |
| `Kbd` | `kbd` | `kbd` | yes, in Inter |
| `MaterialShape` | `material-shape` | `material-shape` | yes |
| `NavigationList`, `NavigationListGroup`, `NavigationListItem` | `navigation-list` | `navigation-list` | yes |
| `NavigationSidebar` | `navigation-sidebar` | `navigation-sidebar` | yes |
| `NoticeCard`, `NoticeActions`, `NoticeStack` | `notice-card` | `notice-card`, `notice-stack` | yes |
| `NumberStepper` | `number-stepper` | `number-stepper` | yes |
| `LinearProgress`, `CircularProgress` | `progress` | `progress` | yes |
| `RadioGroup`, `RadioCard` | `radio-group` | `radio-group` | yes |
| `ScrollArea` | `scroll-area` | `scroll-area` | yes |
| `SearchField` | `search-field` | `search-field` | yes |
| `Segmented` | `segmented` | `segmented-button` | *not compared* |
| `SegmentedButton` | `segmented-button` | `segmented-button` | yes |
| `Separator`, `VerticalSeparator` | `separator` | `separator` | yes |
| `Sidebar` | `sidebar` | `sidebar` | yes |
| `Skeleton` | `skeleton` | `skeleton` | yes |
| `Slider` | `slider` | `slider` | yes |
| `SliderSidebar`, `SliderSidebarLabel`, `SliderSidebarToggle` | `slider-sidebar` | `slider-sidebar` | yes |
| `StatusIcon` | `status-icon` | none | *not compared* |
| `StepMark` | `step-mark` | none | none to compare with |
| `StorageBar` | `storage-bar` | `storage-bar` | yes |
| `Switch`, `SwitchItem` | `switch` | `switch` | yes |
| `TextMarquee` | `text-marquee` | `text-marquee` | yes |
| `ToggleTile` | `toggle-tile` | none | none to compare with |

`Theme`, `Motion`, `Shape`, `Icons`, `FocusRing`, `StateLayer`, `TextLine`, `Pressable` and
`Ripple` are always there, for components of your own. `TextLine` is a line of text to write with
nothing around it. A `Pressable` is a surface that the pointer, Space and Return press, with the
ripple and the focus ring; its background, its corners and what a screen reader says are up to you.

Four differences are everywhere. The corners are arcs. The web's are superellipses, which Slint does
not have. The web sets a line height, which Slint does not have. One line of text takes the height
it has on the web, but where a text wraps, its lines stand closer. Slint rounds the width of a text
up to a whole pixel, so what stands after some texts in a row is up to a pixel further away for each
of them. And figures differ in width, because Slint cannot ask a font for the ones that do not: the
numbers of a `Badge` and a `StorageBar` move their neighbors as they change.

## Button and IconButton

```slint
import { Button, ButtonKind, IconButton, Icons } from "@nyanpasu-material";

Button { text: "Save"; clicked => { root.save(); } }
Button { text: "Delete"; kind: ButtonKind.tonal; destructive: true; }
IconButton { label: "Settings"; icon: Icons.tune; clicked => { root.open-settings(); } }
```

`kind` says how much a button stands out: `flat`, `tonal`, `fab`, `raised`, `stroked`, `basic` or
`glass`. A `Button` is `flat` unless you say otherwise, and an `IconButton` `basic`. On the web both
are `basic`. `destructive` gives the kinds `flat`, `tonal`, `stroked` and `basic` the colors that the
web has only in an alert dialog.

`size` goes from `extra-small` to `extra-large`. `compact` is 36px high, for a `GlassControlGroup`
or a toolbar, where the web writes `size-9`. An `IconButton` is `compact` unless you say otherwise.

While `loading`, a ring takes the place of the content. The button can still be clicked, as on the
web: set `enabled` as well if it must not be. With `checkable` a click toggles `checked`, which
swaps the corners of the `round` and the `square` shape. It does not change the color, so change
the `kind` too.

A `basic` `IconButton` has the color `on-surface-variant`, as most of them have on the web. The
keyboard shows a ring around the focused button. The web means to, but its `focus:outline-hidden`
hides it.

## ConnectedButtonGroup and StandardButtonGroup

```slint
import { ConnectedButtonGroup, Icons, StandardButtonGroup } from "@nyanpasu-material";

ConnectedButtonGroup {
    options: [{ text: "Rule" }, { text: "Global" }, { text: "Direct" }];
    selected <=> root.mode;
}
StandardButtonGroup {
    actions: [{ text: "Connect", primary: true }, { icon: Icons.tune, label: "Settings" }];
    clicked(index) => { root.run(index); }
}
```

`ConnectedButtonGroup` is for one of a few choices, or with `multiple` for any number of them; then
each option has its own `checked`. Tab goes to the option that is on. The arrow keys move the focus
and pass those that are disabled, and Space or Return picks. It has the sizes `extra-small`, `small`
and `medium`.

An option that is on keeps its colors while it is disabled, so that it can still be told apart.

The inner corners of the first and the last option of a `round` group are rounded like those in the
middle. On the web they are sharp, because a browser shrinks them along with the full radius of the
other side.

A `StandardButtonGroup` holds actions. While one of them is held, it grows and the others make room.
With `checkable` a click toggles the `checked` of the action. The web lets every button have its own
variant; here those that are not `primary` share the `kind` of the group.

## SegmentedButton

```slint
import { SegmentedButton, SegmentedButtonVariant } from "@nyanpasu-material";

SegmentedButton {
    variant: SegmentedButtonVariant.tabs;
    options: [{ text: "Proxies" }, { text: "Rules" }];
    selected <=> root.page;
}
```

`filled` has a border and marks the option that is on with a check mark, unless you turn off
`indicator`. `tabs` and `glass` have a pill that slides to it. `glass` has no surface of its own, for
a `GlassControlGroup`, which the size `small` fits. The options are equally wide, but as wide as their text in `glass`.

The keys are those of a `ConnectedButtonGroup`. The keyboard shows a ring inside the focused option.
The web only tints it, and not at all if it is the one that is on.

When it is disabled it fades into `surface`, see [design.md](design.md).

## Chips

```slint
import { ChipGroup, FilterChip, InputChip } from "@nyanpasu-material";

ChipGroup {
    label: "Filters";
    FilterChip { text: "Running"; checked <=> root.only-running; }
    InputChip { text: "example.com"; clickable: false; removable: true; removed => { root.remove(); } }
}
```

`FilterChip` narrows down a list, `AssistChip` helps with what is on the page, `SuggestionChip` is
something to say or to look for, and `InputChip` is something the user has entered. A `ChipGroup`
puts them on as many lines as they need.

Backspace and Delete remove an `InputChip` that is `removable`, as its button does. Set `clickable`
to false if the chip itself does nothing. A click toggles the `checked` of a `FilterChip`, but not of
an `InputChip`, where that is up to `clicked`.

The keyboard shows a ring around the focused chip. The web means to, but its `outline-none` hides
it. The ring is around the whole `InputChip`, also where the web has it around its text.

## FloatingToolbar

```slint
import { ButtonKind, FloatingToolbar, FloatingToolbarContainer, IconButton, Icons } from "@nyanpasu-material";

FloatingToolbarContainer {
    FloatingToolbar {
        label: "Log";
        items: [
            { icon: Icons.check, label: "Follow", checkable: true, checked: true },
            { separator: true },
            { text: "Clear" },
        ];
        clicked(index) => { root.run(index); }
    }
    IconButton { label: "Save"; icon: Icons.check; kind: ButtonKind.fab; }
}
```

It lies above the content of an ordinary window: put it last, and leave room for its shadow. The
arrow keys along it move between the tools, and Tab leaves it. `vertical` stands it up, and `vibrant`
gives it the color `primary-container`. The renderers cannot blur what is behind, so the web's glass
surface is missing.

## CopyButton

```slint
import { CopyButton } from "@nyanpasu-material";

CopyButton { copy => { root.copy-address() } }
```

Slint has no clipboard for components, so `copy` puts the text there and returns whether that worked.
If so, a check mark takes the place of the icon for `copied-duration`. `text` gives it a label.

## ActionSwapText

```slint
import { ActionSwapText } from "@nyanpasu-material";

ActionSwapText { text: root.done ? "Saved" : "Save"; }
```

When `text` changes, the new one rolls in from below while the old one rolls out. `ActionSwap` does
the same for whatever is inside when its `key` changes, but Slint has only one copy of that: the old
content is gone at once. The web also blurs both, which Slint cannot.

## NoticeCard

```slint
import { AlertTone, Button, ButtonSize, Icons, NoticeActions, NoticeCard } from "@nyanpasu-material";

NoticeCard {
    tone: AlertTone.error;
    icon: Icons.warning;
    title: "Update failed";
    body: "The network did not answer.";
    closed => { root.dismiss(); }
    NoticeActions { Button { text: "Retry"; size: ButtonSize.extra-small; } }
}
```

It tells of something that happened while a window is open. For a message outside of any window use
a toast, see [design.md](design.md). What is inside comes below the text: `NoticeActions` for the
buttons, or a `LinearProgress`. From 2 on, `count` shows how often it happened. Escape closes it while
the focus is inside. An `error` interrupts a screen reader.

`NoticeStack` puts notices below each other. It neither animates them nor takes them away: that is up
to the list behind it. The web's glass surface is missing here too.

## CodeBlock

```slint
import { CodeBlock, InlineCode } from "@nyanpasu-material";

CodeBlock { header: "config.yaml"; code: root.config; copy => { root.copy-config() } }
InlineCode { text: "mixed-port"; }
```

A line that does not fit scrolls sideways. The code has no colors yet, and it cannot be selected:
`copy` is for that, as in `CopyButton`. It is in `Theme.mono-font-family`.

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

## Items

```slint
import { GroupPosition, Icons, ItemAction, ItemGroup, ItemSection, ItemSplitSwitch, ItemSwitch } from "@nyanpasu-material";

ItemSection {
    title: "Network";
    ItemGroup {
        ItemSwitch { position: GroupPosition.first; title: "TUN mode"; checked <=> root.tun; }
        ItemSplitSwitch {
            position: GroupPosition.middle;
            title: "System proxy";
            value: "7890";
            checked <=> root.proxy;
            action => { root.open-proxy(); }
        }
        ItemAction { position: GroupPosition.last; title: "DNS"; icon: Icons.public; clicked => { root.open-dns(); } }
    }
}
```

The rows of a settings page. Each says with its `position` where it stands in the group, because it
cannot see its neighbors; `only` is the default. `Item` only shows something, and takes what is
inside to its end.

A click anywhere on an `ItemSwitch` toggles it. An `ItemSplitSwitch` toggles only at its switch, and
the rest of the row calls `action`. That needs the switch to be on, unless
`allow-action-when-unchecked` is set. While `loading`, neither toggles.

Set `surface` to the color behind the rows if that is not `canvas`: a disabled row fades into it.

Differences:

- A disabled switch fades as much as its row. The web fades it twice, which leaves little of it.
- The focus ring follows the corners of the row. The web cuts them off.
- The web cuts a `value` off at 45% of the row. Here a long one gives way to the title.

## Breadcrumb

```slint
import { Breadcrumb } from "@nyanpasu-material";

Breadcrumb {
    items: [{ text: "Settings" }, { text: "More", collapsed: true }, { text: "Proxy" }];
    navigate(index) => { root.go-to(index); }
}
```

The last of the `items` is the page itself. A `collapsed` one shows three dots, and a screen reader
says its text. The steps wrap if they do not fit.

## AnimatedTabs

```slint
import { AnimatedTabs, TabsVariant } from "@nyanpasu-material";

AnimatedTabs {
    tabs: [{ text: "Overview" }, { text: "Rules" }, { text: "Logs", disabled: true }];
    selected <=> root.page;
}
```

Moves between a few pages of the same rank; the page below follows `selected`. It is the `pill` by
default, or a `segment` with lines between the tabs. The arrow keys, Home and End go to a tab and
show it at once, unlike those of a `SegmentedButton`, which only move the focus.

The tabs are as wide as their texts and share what room there is beyond that. Those of the web are
all as wide as the widest.

Differences:

- The gap inside the focus ring shows what is behind it. The web leaves it white in both modes,
  because the class names no offset color.
- The focus ring lies inside the tab. The web's lies around it, where the bar cuts most of it off.
  This is so for a `segment`.

## AppBar

```slint
import { AppBar, AppBarVariant, IconButton, Icons } from "@nyanpasu-material";

VerticalLayout {
    AppBar {
        variant: AppBarVariant.medium;
        title: "Profiles";
        scrolled: list.past-header;
        IconButton { icon: Icons.add; label: "Add"; }
    }
    list := ScrollArea { /* … */ }
}
```

What a page is called and what can be done with it. What is inside are the actions. With a
`leading-icon` there is a button before the title. `medium` and `large` have the title a second time
and larger, below, until the page is `scrolled`; `expanded-title` makes that another text.

Set `window-width` if the bar is not as wide as its window: the edges are wider from 900px on.

`glass` is what the web shows to those who asked for less transparency, as with a `FloatingSurface`:
an opaque bar with a line below it.

## NavigationSidebar and BottomNavigation

```slint
import { BottomNavigation, Destination, NavigationSidebar } from "@nyanpasu-material";

NavigationSidebar {
    items: [{ text: "Proxies", icon: root.proxies }, { text: "Rules", icon: root.rules }];
    selected <=> root.page;
    open <=> root.sidebar-open;
    toggle-text: "Collapse";
}
BottomNavigation { items: root.places; selected <=> root.page; }
```

The places that an application consists of, as a rail that can open, or for a narrow window along
its bottom. Both take the same `Destination`s. An `active-icon` replaces the icon of the selected
one. Only `BottomNavigation` shows the `badge`, a short text, and the `dot`. Write "99+" yourself for
more than that.

Without a `toggle-text` the sidebar has no button at its bottom. `floats` lets it lie above the page
while it is open, for a window without the room; put it after the page then.

Differences:

- The keyboard shows a ring around the focused place. The web means to, but its `outline-none` hides
  it. This is so for `BottomNavigation`.
- The rail does not add the free space at the bottom of a phone, which windows do not have.

## NavigationList

```slint
import { GroupPosition, Icons, NavigationColor, NavigationList, NavigationListGroup, NavigationListItem } from "@nyanpasu-material";

NavigationList {
    NavigationListGroup {
        label: "Profiles";
        action-icon: Icons.add;
        action-label: "Add";
        action => { root.add(); }

        for profile[index] in root.profiles: NavigationListItem {
            position: root.profiles.length == 1 ? GroupPosition.only
                : index == 0 ? GroupPosition.first
                : index == root.profiles.length - 1 ? GroupPosition.last
                : GroupPosition.middle;
            headline: profile.name;
            supporting: profile.updated;
            icon: Icons.tune;
            color-name: NavigationColor.blue;
            active: root.current == index;
            clicked => { root.open(index); }
        }
    }
}
```

The pane that leads to the pages of a section. A `Badge` or the like inside an item stands at its
end. `picture` replaces the icon by an image that keeps its colors. The `supporting` text moves if it
does not fit. A disabled item looks like any other, as on the web. Items cannot be dragged yet.

## Sidebar and SliderSidebar

```slint
import { Sidebar, SliderSidebar, SliderSidebarLabel, SliderSidebarToggle } from "@nyanpasu-material";

HorizontalLayout {
    pane := Sidebar { window-width: root.width; NavigationList { /* … */ } }
    /* the page; without the pane if `pane.collapsed` */
}
```

A `Sidebar` is a pane that scrolls on its own. It takes 36% of a window below 900px, within 232px and
288px, and `wide-width` above. Below 600px it is `collapsed`: show either the pane or its page.

A `SliderSidebar` is `open-width` wide while it is `open` and `closed-width` otherwise. What is in it
is up to you; a `SliderSidebarLabel` makes room when it closes, and a `SliderSidebarToggle` opens
and closes it. `NavigationSidebar` is made of it.

Differences:

- The keyboard shows a ring around the focused button. The web means to, but its
  `focus:outline-hidden` hides it.

## ScrollArea

```slint
import { ScrollArea, ScrollFade } from "@nyanpasu-material";

ScrollArea { fade: ScrollFade.vertical; surface: Theme.colors.card; /* … */ }
```

A column that scrolls, with bars that show only while it does. `directions` lets it scroll to the
side as well. The wheel and a finger move it, and so do the arrow keys, Page Up, Page Down, Home and
End as long as nothing inside uses them. Tab brings what it goes to into sight.

`fade` hides what leaves the view behind the `surface`, the color behind the area; the web makes the
content itself transparent. `fade-top-offset` and `fade-bottom-offset` keep free what a bar covers
that lies above the content. `at-top`, `at-bottom` and `past-header` tell where it is. `at-bottom` is
true from 50px before the end.

The web's `AppContentScrollArea` only differs in how it fills its parent, so it is this as well.
Everything inside exists all the time: use a `ListView` for thousands of rows.

## Accordion and Collapsible

```slint
import { Accordion, AccordionItem, Collapsible, CollapsibleContent } from "@nyanpasu-material";

Accordion {
    AccordionItem { index: 0; current <=> root.section; title: "Network"; /* … */ }
    AccordionItem { index: 1; current <=> root.section; title: "Advanced"; /* … */ }
}
Collapsible { text: "Details"; open <=> root.details; /* … */ }
```

At most one section of an `Accordion` is open: the one whose `index` is `current`, or none for -1.
A `Collapsible` stands alone. For a line of your own, put a `CollapsibleContent` below it, and a
`Chevron` on it. What is folded away stays as it was, and neither Tab nor a screen reader finds it.

Differences:

- The keyboard shows a ring around the focused heading. The web means to, but its `outline-none`
  hides it.
- The keyboard shows a ring around the focused line. The web means to, but its `outline-none` hides
  it.

## HighlightText and TextMarquee

```slint
import { HighlightText, TextMarquee } from "@nyanpasu-material";

HighlightText { text: root.name; search-text: root.search; }
TextMarquee { text: root.name; fade-edges: true; surface: Theme.colors.card; }
```

`HighlightText` marks every match, whatever its case. It wraps between words, and between letters of
Chinese and Japanese. Unlike on the web, a line can also break where a match starts or ends, even
inside a word.

`TextMarquee` moves only if its text does not fit. It takes the color behind it as its `surface`
where the web fades into whatever is there. Without animations the text ends in dots; the web lets it
run on.

## StorageBar

```slint
import { SeriesTone, StorageBar } from "@nyanpasu-material";

StorageBar {
    label: "Logs 12 MB, cache 30 MB";
    segments: [
        { label: "Logs", value: 12, value-text: "12 MB", tone: SeriesTone.series-1 },
        { label: "Cache", value: 30, value-text: "30 MB", tone: SeriesTone.series-2 },
    ];
}
```

A segment without a value is only in the legend, and a small one is still 4px wide. `label` tells a
screen reader what the bar shows. Set `busy` while the values are unknown.

## MaterialShape

```slint
import { MaterialShape } from "@nyanpasu-material";

MaterialShape { width: 48px; height: 48px; fill: Theme.colors.primary-container; spinning: root.busy; }
```

It stands behind what is inside it, and does not cut it off as on the web. It morphs between its
forms, gains speed when it starts to spin, and coasts to where it looks as at rest.

## Input, PasswordInput and NumericInput

```slint
import { Icons, Input, InputVariant, NumericInput, PasswordInput } from "@nyanpasu-material";

Input { label: "Name"; text <=> root.name; edited(text) => { root.save(text); } }
Input { label: "Size"; icon: Icons.tune; suffix: "MB"; variant: InputVariant.filled; }
PasswordInput { label: "Password"; text <=> root.password; }
NumericInput { label: "Port"; value <=> root.port; minimum: 1; maximum: 65535; decimal-scale: 0; }
```

Before the first window, call `platform::select_overlay_backend_with` with `text_input`, as the
README says. Otherwise nobody can write Chinese or Japanese on Windows.

The `label` stands in the field and goes up when there is something to read. The `placeholder` then
shows what to write. `outlined` is for forms, `filled` and `underlined` for where an outline does not
fit. `icon` and `prefix` stand before the text, `suffix` and whatever is inside after it. An `Input`
is `invalid` if you say so, and a `Field` around it can say why.

`edited` reports what the user writes and `accepted` Return. Setting `text` reports nothing.

`PasswordInput` has a button that shows the password; `toggle-label` is its name for screen readers,
which do not get to know a hidden password. The dots for a password are those of Slint, which cannot
be chosen.

`NumericInput` takes only what can become a number. `value` keeps to the limits while the text may
still be too much or too little, and the text follows when the field loses the focus. `empty` says
that there is no number.

The web paints a selection over the height of the line. Slint does over that of the font. A disabled
field looks like any other, as on the web: say in a `Field` why it is disabled. There is no context
menu for copying and pasting yet, only the keys.

## Textarea

```slint
import { Textarea } from "@nyanpasu-material";

Textarea { label: "Notes"; text <=> root.notes; rows: 4; }
```

It is as high as `rows` lines are on the web, or as a layout makes it, and scrolls. Slint has no line
height, so the lines are closer to each other. There is no corner to change the height with.

## SearchField

```slint
import { SearchField } from "@nyanpasu-material";

SearchField { placeholder: "Search rules"; text <=> root.search; edited => { root.filter(); } }
```

Escape and a button clear it, and the focus stays. `glass` puts it on a surface of its own, above the
content of an ordinary window. The placeholder is its name for screen readers unless it has a
`label`. The button to clear is 4px from the end. The web means to do so, but normalize.css takes its
margin away, and it stands out from the corner.

## NumberStepper

```slint
import { NumberStepper } from "@nyanpasu-material";

NumberStepper { label: "Font size"; minimum: 10; maximum: 24; value <=> root.font-size; inline: true; }
```

For whole numbers in a small range. `inline` puts it on the line of its label. What the user writes
counts when they press Return or leave the field. Up and Down count, Home and End go to the limits.

The pointer makes the button darker. The web means to, but the pale background of the `basic` button
under it wins. The number is half a pixel higher, since a browser rounds where its smaller text goes.

## Checkbox

```slint
import { Checkbox } from "@nyanpasu-material";

Checkbox { text: "Do not ask again"; checked <=> root.silent; }
```

Selects one thing, or agrees to something. For what takes effect at once use a `Switch`. A click on
the `text` counts as well; without it, give the checkbox a `label` for screen readers. Space toggles
it, and Return is left to the button of a dialog.

The keyboard shows a ring around the focused checkbox. The web means to, but its `outline-none`
hides it. When it is disabled it fades into `surface`, see [design.md](design.md).

## RadioGroup and RadioCard

```slint
import { Icons, RadioGroup } from "@nyanpasu-material";

RadioGroup {
    label: "Mode";
    cards: true;
    options: [
        { text: "Rule", description: "Decides by the rules.", icon: Icons.tune },
        { text: "Direct", description: "Uses no proxy." },
    ];
    selected <=> root.mode;
}
```

One of a few options, all of them in sight. Tab goes to the one that is on, the arrow keys pick the
next one that is not disabled, and `picked` reports it. `horizontal` puts the options side by side,
with 24px between them: the 8px of the web are less than there is between a circle and its text.
`cards` shows each option as a `RadioCard`.

A `RadioCard` on its own is for cards with more inside. Whatever that is stands before the circle.
Set `checked` yourself; Tab stops at every such card. What an application puts into a card does not
fade with it. It has to do so itself.

The keyboard shows a ring around the focused option. The web means to, but its `outline-none` hides
it. The keyboard shows a ring around the focused card. The web means to, but its `outline-none` hides
it. The text of a disabled option fades here; the web leaves it to the page.

## Field

```slint
import { Field, FieldControl, Input, Label, Switch } from "@nyanpasu-material";

Field {
    label: "Address";
    description: "Where the core listens.";
    error: root.address-error;
    invalid: root.address-error != "";
    Input { text <=> root.address; invalid: root.address-error != ""; }
}
FieldControl { Switch { label: "Log"; } Label { text: "Log"; } }
```

A name above a control and an explanation below it. The control does not know the field it is in,
unlike on the web: tell it that it is `invalid` or disabled, and what a screen reader calls it. The
`error` comes and goes with an animation, and a screen reader says it.

A `FieldControl` has a control and its text side by side. A click on a `Label` does nothing, so
prefer the `text` of a `Checkbox` or a `SwitchItem`.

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
