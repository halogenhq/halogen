---
title: "Brand a panel"
description: Set the panel’s product identity, fonts, theme modes and density.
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

Make the panel recognizable through its name, images and accent color. Start with a registered [panel](index.md); serve custom assets from origins allowed by its CSP.

## Name and identify the panel

`brand_name` supplies the name used in browser titles and the logo's accessible label. Without it, registration reads the application's name. The brand links to the panel home.

Configure logos and browser metadata together:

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

| Method | Default | Result |
|---|---|---|
| `brand_logo` | Name and monogram | Sidebar and account-page image |
| `dark_mode_brand_logo` | Regular logo | Dark-mode image |
| `brand_logo_height` | `1.5rem` | Image height |
| `brand_logo_collapsed` | Monogram | Icon-rail mark |
| `favicon` | None | Browser tab icon |
| `touch_icon` | None | Home-screen icon |
| `theme_color` | None | Browser chrome color |
| `manifest` | Disabled | Panel-scoped web manifest |

`ThemeColor::new` sets both modes; `dark` overrides the dark value. Invalid CSS colors fail construction. Image paths may be relative to the public origin or absolute URLs.

## Choose colors and fonts

`Colors::primary` changes primary buttons, links, selections and focus treatment. [Colors](colors.md) gives the six semantic roles and their derived shades. Theme surfaces are configured in a [custom theme](../extending/themes.md).

Replace text and code fonts with stylesheet-backed families:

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

`serif_font` configures the serif family. Omit a URL when the family is installed or its rules belong to your theme. System fallbacks remain. Invalid or empty family names fail construction. External font and stylesheet origins need matching CSP sources.

## Choose light or dark

Set the default mode and control density on the same builder:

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

`ThemeMode::System` is the default. The menu lets users choose Light, Dark or System unless `without_theme_switcher()` disables that choice. `without_dark_mode()` fixes light mode; `force_dark_mode()` fixes dark mode.

An appearance cookie informs server rendering. A first System visit without a prior scheme or client hint can start light before the browser detects its preference.

## Set the density

`Density::Comfortable` is the default. `Compact` reduces control and row heights and gaps through the panel's density tokens. Coarse pointers keep targets of at least 44 pixels. A table's column manager can separately choose row density.

Custom components should use the theme's fonts, colors and sizing tokens so they follow the same selections.


## See also

- How-to: [Set content widths and navigation layout](layout.md)
- Reference: [Icons](icons.md)
- Testing: [Browser tests](../testing/browser-tests.md)
