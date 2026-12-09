---
title: Colors
description: The six semantic colors a panel paints with, how one CSS color becomes their light and dark shades, and how to add colors of your own.
type: reference
related:
  - panels/branding
  - extending/themes
  - panels/icons
  - panels/accessibility
prerequisites:
  - panels
filament: Colors
roadmap: [P44]
---

`Colors` replaces the panel's brand and status colors, each derived from one CSS color into every shade the panel paints with, in light mode and in dark.

## Usage

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Colors, Panel};

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .colors(Colors::new().primary("#3654d5").success("oklch(0.58 0.15 150)"))
}
# fn main() {}
```

Shop's accent is the blue of its logo. A color that isn't set keeps the default theme's.

**Takes:** any opaque CSS color: a hex value such as `#3654d5`, a name such as `royalblue`, or a function such as `rgb(54 84 213)`, `hsl(229 65% 52%)`, `oklch(0.505 0.2 268)` or `color(display-p3 0.2 0.35 0.85)`.

**Fails at boot on:** text that isn't a CSS color, and a translucent color. Each method panics as the panel is built, so a typo stops the application from starting:

```text
`cobalt` isn't a brand color: give an opaque CSS color, such as `#1447e6`, `royalblue`, `rgb(20 71 230)` or `oklch(0.505 0.2 268)`
```

## Options

| Method | Takes | Does |
|---|---|---|
| [`primary`](#primary) | `&str` | The brand color |
| [`success`](#success) | `&str` | The color of what went well |
| [`warning`](#warning) | `&str` | The color of what needs care |
| [`info`](#info) | `&str` | The color of what informs |
| [`danger`](#danger) | `&str` | The color of what failed or destroys |
| [`gray`](#gray) | `&str` | The neutral of gray badges, switches and buttons |
| [`register`](#register) | a name and `&str` | A seventh color, and more, under a name of yours |

Setting a color twice keeps the last.

## The six colors

Builders take a `halogen::Color` wherever something has a color: a badge, an action's button, a column's text or icon, a stat, a chart's series, a notification, a navigation badge. Each names one of the theme's six colors, which the renderer draws in the role at hand:

| `Color` | Means | Default, light | Default, dark |
|---|---|---|---|
| `Primary` | The brand: the main action, links, selections, focus | `#3654d5` | `#4366e8` |
| `Success` | What went well | `#1e8347` | `#329d5a` |
| `Warning` | What needs care | `#efa30f` | `#f2ab35` |
| `Info` | What informs | `#127d9d` | `#1aa1c9` |
| `Danger` | What failed, or destroys | `#c9222b` | `#d53136` |
| `Gray` | Neutral | `#656970` | `#7d8088` |

Shop's order statuses take their colors this way: `Pending` is `Warning`, `Processing` `Info`, `Shipped` `Primary`, `Delivered` `Success` and `Cancelled` `Danger`, through `#[derive(halogen::HasColor)]` on `OrderStatus`.

The page's surfaces, text and lines keep the default theme's graphite whatever the colors. Change those in a [custom theme](../extending/themes.md).

## Shades and contrast

Each color is five design tokens in each mode, which the renderer's components and your own read through Tailwind classes such as `bg-success-subtle`:

| Token | Paints | Holds |
|---|---|---|
| `--{color}` | The solid fill of buttons, switches, selections and marks | 4.5:1 with its foreground |
| `--{color}-foreground` | Text and icons on the solid, white or near-black | |
| `--{color}-hover` | The solid under the pointer | 4.5:1 with its foreground |
| `--{color}-subtle` | The pale tint of badges, callouts, toasts and selected rows | |
| `--{color}-text` | The color's text on a page, a card or its subtle tint | 4.5:1 on each |

`primary` also sets `--ring`, the focus ring, and `--chart-1`, the charts' first color, which hold 3:1 against the theme's surfaces.

The panel derives every shade from the one color you give, in the OKLCH color space, keeping its hue and chroma. The solid starts at the color's own lightness, within a range that suits each mode. Its foreground is white or near-black, whichever reads better on it, and the solid moves darker or lighter in small steps until that text reads at 4.5:1. The text shade, the ring and the chart color start at the default theme's lightness for their role and move the same way until they reach their contrast against every surface of the mode: the background, the inset, the card and the popover. The subtle tint is a pale shade of the hue with its chroma lowered.

A color outside sRGB, such as one of `color(display-p3 …)`, keeps its lightness and hue and gives up chroma until it fits. The default theme's own colors meet the same contrast, which `@halogenhq/core`'s token test checks in both modes.

## Brand and status

### `primary`

The brand color, of the main action on each page, links, selections, focus rings, the sidebar's current item, and the charts' first series.

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use halogen::{Colors, Panel};
# use crate::models::User;
# use crate::policies::AdminPolicy;
# pub fn panel() -> Panel<User> {
#     Panel::new(AdminPolicy::view_panel)
.colors(Colors::new().primary("#3654d5"))
# }
# fn main() {}
```

[`Colors::primary` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.primary)

### `success`

The color of what went well: a delivered order's badge, a success toast.

[`Colors::success` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.success)

### `warning`

The color of what needs care: a pending order's badge, a warning toast or banner. The default warning is a light amber, so its foreground is near-black; a darker warning you set gets white text if that reads better.

[`Colors::warning` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.warning)

### `info`

The color of what informs: a processing order's badge, an info toast or callout.

[`Colors::info` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.info)

### `danger`

The color of what failed or destroys: the Delete button, a cancelled order's badge, a failed save's toast.

[`Colors::danger` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.danger)

### `gray`

The neutral of `Color::Gray`: gray badges, switches and buttons. The page's surfaces and text keep the default theme's graphite.

[`Colors::gray` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.gray)

## Colors of your own

### `register`

Adds a color beyond the six under a name of yours, derived as the six are, into the same five tokens in each mode, such as `--teal`, `--teal-foreground`, `--teal-hover`, `--teal-subtle` and `--teal-text`:

```rust,ignore {title="src/admin/mod.rs"}
Panel::new(AdminPolicy::view_panel)
    .colors(Colors::new().primary("#3654d5").register("teal", "#0d9488"))
```

Builders take a registered color by its name wherever they take a `Color`, as a badge, a column or an action does, and the renderer's color classes read the name's tokens. A color that names no color the panel registers fails the boot. Shop's statuses fit the six, so it registers none.

## Testing

A color is checked as the panel is built, so the test that boots the panel catches a typo before a deploy does:

```rust,no_run,test_harness {title="tests/panel_boots.rs"}
use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
```

[Test pages, dashboards and widgets](../testing/pages-and-widgets.md) covers what else the boot check runs.

## See also

- How-to: [Brand a panel](branding.md)
- How-to: [Write a custom theme](../extending/themes.md)
- Concept: [Accessibility](accessibility.md)
- [`Colors` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Colors.html)
