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

Make the panel look like your product: its name and logo in the sidebar and on the login page, its icons in the browser, its brand color, its fonts, and its modes.

Before you start: these are options of the panel, which [Panels](index.md) describes.

## Name the panel

The panel's name heads the sidebar and ends every browser tab's title, as in "Orders · Shop". It is the application's name, `APP_NAME`, which the panel reads from the configuration as it registers, unless `brand_name("Shop admin")` gives another. In the sidebar, the name or the logo links to the panel's home page.

Without a logo, the panel shows its name beside a monogram of its initials, in the sidebar and on the login page.

## Add a logo and icons

Shop's panel shows its logo in both modes, with its own icon in the browser's tabs:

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

| Method | Takes | Does |
|---|---|---|
| `brand_logo` | a URL | Shows the logo in place of the name, in the sidebar and on the login page, with the name as its text alternative |
| `dark_mode_brand_logo` | a URL | Shows another logo in dark mode |
| `brand_logo_height` | a CSS length | The height of both logos, `1.5rem` unless set |
| `brand_logo_collapsed` | a URL | The smaller mark that takes the logo's place while the sidebar is narrowed to its icons |
| `favicon` | a URL | The icon of the panel's tabs |
| `touch_icon` | a URL | The 180 px square PNG that a phone puts on its home screen |
| `theme_color` | `ThemeColor` | Tints the browser's chrome around the page, such as a phone's status bar, in the color of the mode on screen |
| `manifest` | | Serves a web app manifest at `/admin/manifest.webmanifest`, so the panel installs as an app of its own |
| `colors` | `Colors` | Replaces the theme's brand and status colors (see [Colors](colors.md)) |

The URLs are paths in your `public` directory or full URLs, which the page links as they are. The manifest is made from the brand name, the panel's path, the touch icon and the light theme color. `ThemeColor::new` takes one CSS color for both modes, and `dark` another for dark mode. A color that is empty or holds `;`, `{`, `}`, `<` or `>` panics as the panel is built, with "`…` isn't a CSS color".

The icons the panel draws inside its pages, such as the dashboard's item in the sidebar, are in [Icons](icons.md).

## Set the brand color

`colors(Colors::new().primary("#3654d5"))` puts Shop's blue in place of the default theme's accent, on buttons, links, selections, focus rings, the sidebar's current item and the charts' first color. The panel derives every shade it needs from that one color, for light mode and dark, so that text on it reads at 4.5:1. `success`, `warning`, `info`, `danger` and `gray` replace the status colors the same way. [Colors](colors.md) lists what each color paints and how the shades are derived.

## Change the fonts

The panel sets its text in Inter and its code in JetBrains Mono, both served by the renderer's bundle. `font` sets the text in another family:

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

`mono_font` replaces the font of code, SKUs and slugs, and `serif_font` the theme's serif, the system's unless set. Each keeps the system's fonts as fallbacks.

`url` names the stylesheet of the font's `@font-face` rules, which the page links after the panel's own stylesheet. The panel's [Content Security Policy](../production/csp.md) loads fonts and stylesheets only from the panel's own origin, so serve both the stylesheet and the font files yourself, as a Fontsource package ships them. A font installed on the system, or one whose `@font-face` rules are in your [custom theme](../extending/themes.md), takes no URL. A family that is empty, or holds a quote, a backslash, `;`, `{`, `}`, `<` or `>`, panics as the panel is built, with "`…` isn't a font family".

## Choose light or dark

The user menu offers three themes: light, dark and the system's. An `appearance` cookie keeps the choice, and the server renders each page in that theme from its first paint, with no script in the page's head. The system theme follows the browser's `Sec-CH-Prefers-Color-Scheme` hint. For a browser that sends none, the panel uses the color scheme the renderer saw on an earlier page, so only a first visit may paint light before it turns dark.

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

| Method | Does |
|---|---|
| `default_theme_mode(ThemeMode::Dark)` | The theme of users who haven't chosen one: `ThemeMode::Light`, `Dark` or `System`, the default |
| `without_theme_switcher()` | Takes the choice out of the user menu, so every page shows the default theme |
| `without_dark_mode()` | Shows every page light, without the choice |
| `force_dark_mode()` | Shows every page dark, without the choice |

## Set the density

`density(Density::Compact)` tightens the whole panel for a team that works through long lists and forms: shorter controls, rows and navigation items, and narrower gaps, so a screen shows more at once. `Density::Comfortable`, the default, gives every control and row its full size.

The density sets one attribute on the layout's root, `data-halogen-density`, under which the design tokens take their sizes, so your own components follow it too. On a touch screen, every control keeps a hit area of at least 44 px whatever the density. A table's rows have a density of their own, which each user picks in the table's column manager (see [Lay out a table on every screen](../tables/layout.md)).

## Go further with a theme

Everything above changes design tokens: CSS variables with one value for light mode and another for dark. A [custom theme](../extending/themes.md) is a stylesheet that compiles the renderer's styles with your components' Tailwind classes and may override any token, such as the corner radius `--radius`. The panel applies its `colors` and fonts after the theme, so those win for the tokens they set. [CSS hooks](../extending/css-hooks.md) lists the attributes that mark the layout's parts for a theme to target.

## See also

- Reference: [Colors](colors.md)
- Reference: [Icons](icons.md)
- How-to: [Write a custom theme](../extending/themes.md)
- How-to: [Set the layout](layout.md)
- [`Panel` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Panel.html)
