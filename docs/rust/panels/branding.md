---
title: "Brand a panel"
description: Set the panel’s product identity, fonts, theme modes, density and environment badge.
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

Give your [panel](index.md) a recognizable logo on the login page, in the sidebar and on the browser tab, and mark staging so nobody takes it for production. Each `panel()` below isolates a set of appearance options. Apply those calls to your registered builder and keep its renderer. A panel that serves pages needs one to pass the boot check.

## Name and identify the panel

Set `Panel::brand_name` for the browser title and the logo's accessible label. If you omit it, the panel reads the application name at registration. The brand links to the panel home.

This version uses the application name. It imports `ThemeColor` for the browser chrome and `Colors` for the panel accent.

::include[../../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/1]{meta='title="src/admin/mod.rs"'}

| Method | Default | Where users see it |
|---|---|---|
| `brand_logo` | Name and initials | Sidebar and account pages |
| `dark_mode_brand_logo` | Regular logo | Dark mode |
| `brand_logo_height` | `1.5rem` | Logo image |
| `brand_logo_collapsed` | Monogram | Collapsed sidebar |
| `favicon` | None | Browser tab |
| `touch_icon` | None | Home screen |
| `theme_color` | None | Browser chrome |
| `manifest` | Off | Panel web manifest |

Shop sets the logo height to `1.75rem` and uses a separate mark on the icon rail. Supply public paths or absolute URLs. The first theme color applies to both modes unless you override it with `dark`. Invalid color values can panic during construction.

## Choose colors and fonts

`Colors::primary` sets Shop's accent to `#3654d5` for buttons, links, selections and focus rings. See [Colors](colors.md) for the other roles and their shades.

Use `Font` to pair each family with its stylesheet. Shop uses Lexend for text and IBM Plex Mono for code.

::include[../../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/2]{meta='title="src/admin/mod.rs"'}

Use `serif_font` for serif text. Omit `url` for fonts supplied by the system or your [theme](../extending/themes.md). Each family keeps system fallbacks. Empty or invalid family names panic during construction. Allow external stylesheets, fonts and images in the [Content Security Policy](../deployment/csp.md).

## Choose light or dark

Shop pairs a dark starting theme with compact controls. Import `ThemeMode` and `Density` from `halogen` to set both on the same builder.

::include[../../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/3]{meta='title="src/admin/mod.rs"'}

The default is `ThemeMode::System`. Users can select **Light**, **Dark** or **System** in the user menu. Call `without_theme_switcher()` to hide the choice. Use `without_dark_mode()` to require light mode or `force_dark_mode()` to require dark mode.

The server reads the appearance cookie. On a first visit in System mode, it may lack both a saved scheme and a browser hint. Users can see light mode until the browser detects their preference.

## Set the density

`Density::Comfortable` is the default. `Density::Compact` reduces gaps and the height of controls and rows. Coarse pointers retain targets of at least 44 pixels. Users can also change a table's row density in its column manager.

## Mark the environment

`environment_indicator()` names the application's environment on every page, the login included: a badge in the top bar, and a line of its color along the top of the window. It reads `APP_ENV`:

| Environment | Badge | Color |
|---|---|---|
| `staging` | Staging | Amber |
| `production` | None | None |
| Any other, such as `local` | Its name, such as Local | Blue |

Choose the labels and colors with `environment_indicator_with`, whose closure gets each environment, production included. Return `None` to show nothing. This panel skips a laptop, marks production in red and leaves the rest at `EnvironmentIndicator::of`, the default:

::include[../../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/environment]{meta='title="src/admin/mod.rs"'}

`EnvironmentIndicator::new` takes text or a [catalog key](languages.md#register-every-used-catalog) and is blue unless `color` sets another [color](colors.md). Guests read the label on the login page, so keep a server's name out of it. A panel without a top bar shows the badge at the end of the breadcrumbs' row.

## See also

- **How-to** [Set content widths and navigation layout](layout.md)
- **Reference** [Icons](icons.md)
- **Testing** [Browser tests](../testing/browser-tests.md)
