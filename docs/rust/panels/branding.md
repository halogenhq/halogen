---
title: Brand a panel
description: Give a panel your name, logo, icons, colors and fonts, choose its light and dark modes, and set how dense it is.
type: how-to
related:
  - panels/colors
  - panels/icons
  - extending/themes
  - panels/layout
prerequisites:
  - panels
filament: Panel branding and themes
---

Give your team a panel with your product's name, logos, colors and fonts.

Before you start: configure a panel as described in [Panels](index.md).

## Name the panel

Set `Panel::brand_name("Shop admin")` to name the panel. Without it, the panel reads `APP_NAME` during registration. The name appears in browser titles, such as "Orders · Shop admin", and labels the logo for assistive technology.

The sidebar's brand links to the panel's home. When you supply no logo, the sidebar and login page show the name with a monogram of its initials.

## Add a logo and icons

Configure the brand's images and browser metadata on the panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Colors, Panel, ThemeColor};

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .brand_logo("/logo.svg")
        .dark_mode_brand_logo("/logo-dark.svg")
        .brand_logo_height("1.75rem")
        .brand_logo_collapsed("/logo-mark.svg")
        .favicon("/favicon.svg")
        .touch_icon("/apple-touch-icon.png")
        .theme_color(ThemeColor::new("#f8f9fb").dark("#0d0e11"))
        .manifest()
        .colors(Colors::new().primary("#3654d5"))
}
# fn main() {}
```

| Method | Purpose | Default |
|---|---|---|
| `brand_logo` | Logo URL for the sidebar and login page | Name and monogram |
| `dark_mode_brand_logo` | Logo URL for dark mode | The regular logo |
| `brand_logo_height` | Logo height as a CSS length | `1.5rem` |
| `brand_logo_collapsed` | Mark for the sidebar's icon rail | The brand's monogram |
| `favicon` | Browser tab icon URL | No custom icon |
| `touch_icon` | Home screen icon URL; use a 180 px square PNG | No custom icon |
| `theme_color` | Browser chrome color for each mode | No custom color |
| `manifest` | Serve `{panel}/manifest.webmanifest` | No manifest |

Image URLs may be public paths or absolute URLs. The manifest uses the brand name, panel path, touch icon and light theme color. `ThemeColor::new` sets both modes; `dark` supplies a separate dark value. An empty color or one containing `;`, `{`, `}`, `<` or `>` panics during construction with "`…` isn't a CSS color".

[Icons](icons.md) describes the icons used inside the interface.

## Set the brand color

Pass `Colors` to `Panel::colors`. The example uses `primary("#3654d5")` for Shop's accent. It colors primary buttons, links, selections, focus rings, the active navigation item and the first chart series.

The palette derives light and dark shades with foreground text at 4.5:1 contrast. The other methods set status colors. [Colors](colors.md) describes their roles and contrast rules.

## Change the fonts

Replace the text and code families with `font` and `mono_font`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Font, Panel};

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .font(Font::new("Lexend").url("/fonts/lexend.css"))
        .mono_font(Font::new("IBM Plex Mono").url("/fonts/ibm-plex-mono.css"))
}
# fn main() {}
```

The renderer serves Inter for text and JetBrains Mono for code. `serif_font` replaces the system serif family. Each configured family retains system fallbacks.

`Font::url` loads a stylesheet containing the family's `@font-face` rules after the panel's stylesheet. Omit the URL for an installed font or rules included in your theme. The default [Content Security Policy](../deployment/csp.md) permits fonts and stylesheets from the panel's origin; serve the files there or configure their origins.

An empty family or one containing quotes, a backslash, `;`, `{`, `}`, `<` or `>` panics during construction with "`…` isn't a font family".

## Choose light or dark

Set the initial theme with `default_theme_mode`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Density, Panel, ThemeMode};

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .default_theme_mode(ThemeMode::Dark)
        .density(Density::Compact)
}
# fn main() {}
```

| Option | Effect |
|---|---|
| `default_theme_mode(ThemeMode::System)` | Follow the system; this is the default |
| `default_theme_mode(ThemeMode::Light)` | Start in light mode |
| `default_theme_mode(ThemeMode::Dark)` | Start in dark mode |
| `without_theme_switcher()` | Use the default mode without a user choice |
| `without_dark_mode()` | Use light mode without a user choice |
| `force_dark_mode()` | Use dark mode without a user choice |

The user menu offers light, dark and system modes when switching is enabled. An `appearance` cookie preserves the choice for server rendering. System mode reads `Sec-CH-Prefers-Color-Scheme`, falling back to the scheme detected on an earlier visit. A first visit without either may paint light before the renderer detects dark mode.

## Set the density

`density(Density::Compact)` reduces control heights, row heights and gaps. `Density::Comfortable` is the default. The layout exposes the selection through `data-halogen-density`, so components using its tokens follow the same sizes.

Coarse pointers retain targets of at least 44 px. Users can also choose a table's row density in its column manager; see [Lay out a table on every screen](../tables/layout.md).

## Go further with a theme

Use a [custom theme](../extending/themes.md) to set tokens beyond colors and fonts, such as `--radius`, and compile your components' Tailwind classes. Panel colors and fonts apply after the theme and override the tokens they set. [CSS hooks](../../shared/css-hooks.md) lists layout attributes you can target.

## See also

- How-to: [Set the layout](layout.md)
- Reference: [`Panel` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Panel.html)
- How-to: [Write a custom theme](../extending/themes.md)
