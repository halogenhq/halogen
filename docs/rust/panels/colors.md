---
title: Colors
description: Configure semantic and registered colors, their light and dark shades, and contrast.
type: reference
related:
  - panels/branding
  - extending/themes
  - panels/icons
  - forms/field-basics
prerequisites:
  - panels
filament: Colors
roadmap: [P44]
---

`Colors` sets the panel's semantic palette from opaque CSS colors and derives the shades used in each mode.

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

Shop uses its logo blue as the primary color. Omitted colors retain the theme defaults.

**Takes:** opaque CSS colors, including hex, named colors, `rgb`, `hsl`, `oklch` and `color(display-p3 …)`.

**Fails during construction:** invalid or translucent colors. For example:

```text
`cobalt` isn't a brand color: give an opaque CSS color, such as `#1447e6`, `royalblue`, `rgb(20 71 230)` or `oklch(0.505 0.2 268)`
```

## Options

| Method | Takes | Purpose |
|---|---|---|
| [`primary`](#primary) | `&str` | Brand accent |
| [`success`](#success) | `&str` | Successful outcomes |
| [`warning`](#warning) | `&str` | Conditions needing attention |
| [`info`](#info) | `&str` | Informational states |
| [`danger`](#danger) | `&str` | Errors and destructive actions |
| [`gray`](#gray) | `&str` | Neutral controls and badges |
| [`register`](#register) | Name and `&str` | Additional named color |

Repeated assignments keep the last value.

## The six colors

Builders use `halogen::Color` for actions, badges, text, icons, stats, charts and notifications:

| `Color` | Example | Default light | Default dark |
|---|---|---|---|
| `Primary` | Main action | `#3654d5` | `#4366e8` |
| `Success` | Delivered order | `#1e8347` | `#329d5a` |
| `Warning` | Pending order | `#efa30f` | `#f2ab35` |
| `Info` | Processing order | `#127d9d` | `#1aa1c9` |
| `Danger` | Cancelled order | `#c9222b` | `#d53136` |
| `Gray` | Neutral badge | `#656970` | `#7d8088` |

Shop's `OrderStatus` derives `HasColor`; shipped orders use `Primary`. Semantic palette overrides leave the graphite surfaces and body text unchanged. Set those through a [custom theme](../extending/themes.md).

## Shades and contrast

Each color produces five tokens per mode:

| Token | Role | Contrast |
|---|---|---|
| `--{color}` | Solid fill | 4.5:1 with foreground |
| `--{color}-foreground` | Text and icons on solid fill | White or near-black |
| `--{color}-hover` | Hovered solid fill | 4.5:1 with foreground |
| `--{color}-subtle` | Tinted background | Lower-chroma tint |
| `--{color}-text` | Colored text | 4.5:1 on theme surfaces and subtle tint |

Tailwind utilities such as `bg-success-subtle` read these tokens. The primary color also sets `--ring` and `--chart-1`, each at 3:1 against theme surfaces.

Shade derivation uses OKLCH. It preserves hue, adjusts lightness to meet contrast, and chooses white or near-black foreground text. Text, focus and chart shades are checked against background, inset, card and popover surfaces. Colors outside sRGB lose chroma until they fit while retaining lightness and hue.

Core token tests check the default palette's contrast in both modes. A custom theme that changes surfaces needs its own contrast checks.

## Brand and status

### `primary`

Sets primary buttons, links, selections, the active navigation item, focus rings and the first chart series. On the panel builder:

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

Sets successful status treatments, including delivered-order badges and success toasts.

[`Colors::success` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.success)

### `warning`

Sets warning badges, toasts and banners. The default amber uses near-black foreground text; a darker configured color can use white.

[`Colors::warning` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.warning)

### `info`

Sets informational treatments, such as processing-order badges and info callouts.

[`Colors::info` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.info)

### `danger`

Sets error and destructive treatments, including **Delete**, failed-save toasts and cancelled-order badges.

[`Colors::danger` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.danger)

### `gray`

Sets neutral badges, switches and buttons. It doesn't replace the page's surface and body-text palette.

[`Colors::gray` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.gray)

## Colors of your own

### `register`

Declare an additional named palette on the panel:

```rust,ignore {title="src/admin/mod.rs"}
Panel::new(AdminPolicy::view_panel)
    .colors(Colors::new().primary("#3654d5").register("teal", "#0d9488"))
```

The name receives the same five token roles as semantic colors: `--teal`, `--teal-foreground`, `--teal-hover`, `--teal-subtle` and `--teal-text`. Builders accept the registered name wherever they accept a color, and the renderer reads its tokens. Referencing an unregistered color fails boot.

Shop's status types use the six semantic colors and need no additional palette.

## Testing

Panel construction rejects invalid colors. Include the panel boot assertion in your application tests:

```rust,no_run,test_harness {title="tests/panel_boots.rs"}
use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
```

[Test pages, dashboards and widgets](../testing/pages-and-widgets.md) describes the boot assertion.

## See also

- How-to: [Brand a panel](branding.md)
- Concept: [Accessibility](../forms/field-basics.md)
- How-to: [Write a custom theme](../extending/themes.md)
- Reference: [`Colors` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Colors.html)
