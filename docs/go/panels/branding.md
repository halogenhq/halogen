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

Make the panel recognizable through its name, images and accent color, and mark staging so nobody takes it for production. Start with a panel that the application lists among its packages, as [Install Halogen](../getting-started/installation.md#generate-the-panel) generates it. Laravel for Go serves a path such as `/logo.svg` from the application's `public` directory; an image, stylesheet or font on another origin needs that origin among the sources of the panel's `ContentSecurityPolicy`.

## Name and identify the panel

`BrandName` sets the name used in browser titles and the logo's accessible label. Without it, the panel takes the application's name, `APP_NAME`, as it registers. The brand links to the panel home.

Configure logos and browser metadata together on the panel:

::include[../../../go/examples/shop/docs/panels/branding/admin/panel.go#panels/branding/1]{meta='title="admin/panel.go"'}

| Method | Default | Result |
|---|---|---|
| `BrandLogo` | Name and monogram | Sidebar and account-page image |
| `DarkModeBrandLogo` | Regular logo | Dark-mode image |
| `BrandLogoHeight` | `1.5rem` | Image height |
| `BrandLogoCollapsed` | Monogram | Icon-rail mark |
| `Favicon` | None | Browser tab icon |
| `TouchIcon` | None | Home-screen icon, a 180 px square PNG |
| `ThemeColor` | None | Browser chrome color |
| `Manifest` | Off | Web manifest at `{panel}/manifest.webmanifest` |

`halogen.NewThemeColor` sets both modes; `Dark` overrides the dark value. The manifest holds the brand name, the panel's path, the touch icon and the light theme color, so the panel installs as an app of its own. Image paths are paths of the public directory or absolute URLs.

A theme color that isn't a CSS color, such as an empty value or one holding `;`, `{`, `}`, `<` or `>`, fails the panel's boot check, and the application doesn't start.

## Choose colors and fonts

`halogen.NewColors().Primary` changes primary buttons, links, selections and focus treatment. `Success`, `Warning`, `Info`, `Danger` and `Gray` set the other semantic roles. Each takes one opaque CSS color, such as `#3654d5` or `oklch(0.505 0.2 268)`, and derives its shades for light and dark mode, adjusted until its text keeps 4.5:1 contrast. A value that isn't an opaque color fails the boot check. The [design tokens](../../shared/design-tokens.md#colors) name each shade. Surfaces and other tokens belong to a compiled theme stylesheet, which the panel's `Theme` loads from the public directory in place of the renderer's.

Replace text and code fonts with stylesheet-backed families:

::include[../../../go/examples/shop/docs/panels/branding/fonts/panel.go#panels/branding/2]{meta='title="admin/panel.go"'}

`Font` replaces Inter and `MonoFont` replaces JetBrains Mono. `SerifFont` sets the serif family, the system's serif unless set. Leave out `URL` when the family is installed or its rules belong to your [theme](../extending/themes.md). System fallbacks remain behind each family. An empty family name, or one holding quotes, a backslash, `;`, `{`, `}`, `<` or `>`, fails the boot check. A stylesheet on another origin needs a `halogen.DirectiveStyleSrc` source, and the fonts it loads a `halogen.DirectiveFontSrc` source.

## Choose light or dark

Set the default mode and control density on the same builder:

::include[../../../go/examples/shop/docs/panels/branding/dark/panel.go#panels/branding/3]{meta='title="admin/panel.go"'}

`schema.ThemeModeSystem` is the default. The user menu lets users choose Light, Dark or System unless `WithoutThemeSwitcher` removes that choice. `WithoutDarkMode` fixes light mode; `ForceDarkMode` fixes dark mode.

An appearance cookie informs server rendering, so the first paint has the user's mode. For the System choice the panel reads the `Sec-CH-Prefers-Color-Scheme` client hint, or else the scheme the browser last reported. A first System visit without either can start light before the browser detects its preference.

## Set the density

`schema.DensityComfortable` is the default. `schema.DensityCompact` reduces control and row heights and gaps through the panel's [density tokens](../../shared/design-tokens.md#density). Coarse pointers keep targets of at least 44 pixels. A table's column manager can separately choose row density.

Custom components should use the theme's fonts, colors and sizing tokens so they follow the same selections.

## Mark the environment

`EnvironmentIndicator` names the application's environment on every page, the login included: a badge in the top bar, and a line of its color along the top of the window. It reads `APP_ENV`:

| Environment | Badge | Color |
|---|---|---|
| `staging` | Staging | Amber |
| `production` | None | None |
| Any other, such as `local` | Its name, such as Local | Blue |

Choose the labels and colors with `EnvironmentIndicatorFunc`, whose function gets each environment, production included. Return `nil` to show nothing. This panel skips a laptop, marks production in red and leaves the rest at `halogen.EnvironmentIndicatorOf`, the default:

::include[../../../go/examples/shop/docs/panels/branding/environment/panel.go#panels/branding/environment]{meta='title="admin/panel.go"'}

`halogen.NewEnvironmentIndicator` takes text or a [catalog key](languages.md#register-every-used-catalog) and is blue unless `Color` sets another [color](colors.md). Guests read the label on the login page, so keep a server's name out of it. A panel without a top bar shows the badge at the end of the breadcrumbs' row.

## See also

- Reference: [Design tokens and styling primitives](../../shared/design-tokens.md)
- How-to: [Customize failed-request feedback](errors.md)
- How-to: [Configure time zones and formatting](time-zones.md)
- Explanation: [Accessibility behavior and responsibilities](../../shared/accessibility.md)
