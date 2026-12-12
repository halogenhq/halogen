---
title: "Colors"
description: Look up the panel's semantic palette roles, registered colors, derived shades and contrast behavior.
type: reference
related:
  - panels/branding
  - extending/themes
  - panels/icons
  - forms/field-basics
prerequisites:
  - panels
filament: Colors
---

`Colors` sets the panel's palette: the six semantic roles and any color the panel registers beside them. A component picks one of them through `Color`.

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

**Binds to:** the panel's appearance, rather than a record column. A role you don't set keeps the theme's palette.

**Takes:** opaque CSS colors, including hex, named colors, RGB, HSL, OKLCH and display-P3 forms. An invalid or translucent value panics when the panel is built:

```text
`cobalt` isn't a brand color: give an opaque CSS color, such as `#1447e6`, `royalblue`, `rgb(20 71 230)` or `oklch(0.505 0.2 268)`
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Primary accent](#primary) | `primary` | `&str` | Brand actions and active states |
| [Success status](#success) | `success` | `&str` | Successful outcomes |
| [Warning status](#warning) | `warning` | `&str` | Conditions needing attention |
| [Information status](#info) | `info` | `&str` | Informational content |
| [Danger status](#danger) | `danger` | `&str` | Failures and destructive actions |
| [Neutral color](#gray) | `gray` | `&str` | Neutral badges and controls |
| [Registered colors](#register) | `register` | `&'static str` name and `&str` color | A color beside the six, which components select with `Color::custom` |

Setting the same role or registered name twice keeps the last value. [Custom themes](../extending/themes.md) configure the surfaces beyond the palette, and a theme's own `Colors` sets and registers colors the same way.

## Semantic roles

### Primary accent [#primary]

The primary color marks the main action, links, selection, focus rings, active navigation and the first chart series:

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

[Primary API](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.primary).

### Success status [#success]

Use `Color::Success` for a successful outcome, such as a delivered order. [Success API](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.success).

### Warning status [#warning]

Use `Color::Warning` when the user needs to inspect a condition. Its foreground can be dark on a light amber fill. [Warning API](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.warning).

### Information status [#info]

Use `Color::Info` for informational badges, callouts and notices. [Information API](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.info).

### Danger status [#danger]

Use `Color::Danger` for destructive controls and failures, and keep the operation's label explicit as well. [Danger API](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.danger).

### Neutral color [#gray]

`Color::Gray` gives a neutral treatment. It doesn't replace the theme's body text or graphite surfaces. [Gray API](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.gray).

### Registered colors [#register]

Register a color when a domain category needs one of its own, such as a section of a store or a team. Give it a kebab-case name and a CSS color:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Colors, Panel};

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .colors(Colors::new().primary("#3654d5").register("teal", "#0d9488"))
}
# fn main() {}
```

A component selects it with `Color::custom` wherever it takes a `Color`: a column's or an entry's color, a badge's value colors, an action or a notification. Declare it once as a constant:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::models::Product;
use halogen::Color;
use halogen::table::IconColumn;

const TEAL: Color = Color::custom("teal");

# fn main() {
IconColumn::new(Product::featured).true_color(TEAL);
# }
```

`Color::custom` is a `const fn`, so a constant whose name isn't kebab-case fails to compile, and a call outside a constant panics. The schema carries the color as `custom:teal`, and the renderer draws it from the shades that the panel derives for it.

`register` panics for one of the six names, which their own methods set:

```text
`primary` is one of the panel's own colors: replace it with `Colors::primary(..)`
```

The panel doesn't boot when a resource, a page or a dashboard selects a color that neither its colors nor its theme's register:

```text
ProductResource names the color `amber`, which the panel doesn't register: add it to the panel's colors, as `Colors::new().register("amber", "#0d9488")`
```

Use a semantic role when it already says what the color means; a registered color adds a meaning the six don't have. [Register API](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.register).

## Derived shades

Each role and each registered color produces solid, foreground, hover, subtle and text tokens in both modes. A registered color's tokens are `--custom-{name}`, `--custom-{name}-foreground`, `--custom-{name}-hover`, `--custom-{name}-subtle` and `--custom-{name}-text`, so a name never replaces one of the theme's tokens.

The foreground on the solid and on its hover meets 4.5:1, and colored text meets 4.5:1 against the theme's surfaces and the subtle background. The primary color's focus ring and chart shade meet 3:1 against the surfaces. A registered color has no ring or chart shade of its own: a chart series in that color draws its solid shade.

Every shade keeps the color's hue in OKLCH. Each starts at the lightness of the default theme's own shade and moves lighter or darker until its contrast holds. The solid and its hover keep the color's whole chroma in light mode and 85 % of it in dark mode, so a large fill doesn't glare on the dark surfaces: `#3654d5` stays `#3654d5` in light mode and becomes `#4c6cd9` in dark mode. The subtle background, the text, the ring and the chart shade each cap the chroma at their own limit, and a color outside sRGB loses chroma until it fits.

The shades are measured against the default theme's surfaces, so a custom theme that changes the surfaces needs its own contrast verification. Color alone doesn't communicate status: pair it with text or an icon.

## Testing

Boot the panel to catch invalid configuration, including a color that a resource selects and the panel doesn't register, and inspect both appearances in browser tests:

```rust,no_run,test_harness {title="tests/panel_boots.rs"}
use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
```

## See also

- How-to: [Brand a panel](branding.md)
- Reference: [Design tokens](../../shared/design-tokens.md)
- Explanation: [Accessibility responsibilities](../../shared/accessibility.md)
- Testing: [Browser tests](../testing/browser-tests.md)
