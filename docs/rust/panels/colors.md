---
title: "Colors"
description: Look up semantic palette roles, color overrides, derived shades and contrast behavior.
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

`Colors` defines the panel's semantic palette; components select a role through `Color`.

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

**Binds to:** panel appearance, rather than a record column. Omitted roles keep the theme palette.

**Takes:** opaque CSS colors, including hex, named colors, RGB, HSL, OKLCH and display-P3 forms. Invalid or translucent values fail construction:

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
| [Named colors](#register) | `register` | Name and color | Additional semantic choices |

Assignments to the same role keep the last value. [Custom themes](../extending/themes.md) configure surfaces beyond the palette.

## Semantic roles

### Primary accent [#primary]

Primary colors mark the main action, links, selection, focus rings, active navigation and the first chart series:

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

Use `Color::Danger` for destructive controls and failures. Keep the operation's label explicit as well. [Danger API](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.danger).

### Neutral color [#gray]

`Color::Gray` supplies a neutral treatment. It doesn't replace the theme's body text or graphite surfaces. [Gray API](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.gray).

### Named colors [#register]

Register a color on the panel before selecting that name in components:

```rust,ignore {title="src/admin/mod.rs"}
Panel::new(AdminPolicy::view_panel)
    .colors(Colors::new().primary("#3654d5").register("teal", "#0d9488"))
```

Names must identify distinct palette entries. Use semantic roles when they already express the meaning; extra names are useful for domain categories.

## Derived shades

Each role produces solid, foreground, hover, subtle and text tokens in both modes. Solid and hover foregrounds meet 4.5:1; colored text meets 4.5:1 against the theme surfaces and subtle background. The primary ring and chart shade meet 3:1 against surfaces.

Derivation preserves hue in OKLCH while adjusting lightness and, for out-of-gamut colors, chroma. A custom theme changing the surfaces needs its own contrast verification. Color alone doesn't communicate status: pair it with text or an icon.

## Testing

Boot the panel to catch invalid configuration and inspect both appearances in browser tests:

```rust,no_run,test_harness {title="tests/panel_boots.rs"}
use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
```


## See also

- How-to: [Brand a panel](branding.md)
- Explanation: [Accessibility responsibilities](../../shared/accessibility.md)
- Testing: [Browser tests](../testing/browser-tests.md)
