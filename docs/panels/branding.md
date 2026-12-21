---
title: Branding
description: Set panel logos, colors, icons and fonts, choose an appearance and size the sidebar and page content.
type: how-to
related:
  - panels/navigation
  - extending/themes
  - shared/catalog
  - shared/design-tokens
filament: Panel
api:
  rust: halogen::Panel
  go: halogenhq.dev/halogen.Panel
---

Give staff a recognizable mark in the sidebar, the browser tab and the installed app.

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/admin/panel.go#panels/branding/1]{meta='title="admin/panel.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Name | `brand_name` | `BrandName` | Names the panel when the logo is absent. |
| Logos | `brand_logo`, `dark_mode_brand_logo` | `BrandLogo`, `DarkModeBrandLogo` | Supplies the main image and a dark alternative. |
| Size | `brand_logo_height`, `brand_logo_collapsed` | `BrandLogoHeight`, `BrandLogoCollapsed` | Sets the height and a compact image for the rail. |
| Browser | `favicon`, `touch_icon` | `Favicon`, `TouchIcon` | Supplies tab and home screen icons. |
| Installation | `manifest`, `theme_color` | `Manifest`, `ThemeColor` | Exposes the app manifest and colors the browser interface. |
| Type | `font`, `mono_font`, `serif_font` | `Font`, `MonoFont`, `SerifFont` | Sets text, monospace and serif families. |
| Spacing | `density` | `Density` | Adjusts how tightly controls fit. |
| Initial mode | `default_theme_mode` | `DefaultThemeMode` | Follows the system unless set. |
| Fixed mode | `without_dark_mode`, `force_dark_mode` | `WithoutDarkMode`, `ForceDarkMode` | Locks the panel to light or dark. |
| Hide choice | `without_theme_switcher` | `WithoutThemeSwitcher` | Removes the switcher. |
| Environment | `environment_indicator`, `environment_indicator_with` | `EnvironmentIndicator`, `EnvironmentIndicatorFunc` | Marks nonproduction environments or picks a label and color per environment. |

Set the environment badge color with :rust[`color`]:go[`Color`]. Give the browser color a dark variant with :rust[`dark`]:go[`Dark`]. Supply a font stylesheet with :rust[`url`]:go[`URL`].

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/fonts/panel.go#panels/branding/2]{meta='title="admin/panel.go"'}

Compact density reduces the gaps between controls. The initial mode applies until the user makes a choice.

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/dark/panel.go#panels/branding/3]{meta='title="admin/panel.go"'}

## Mark the environment

Hide the indicator locally and give the live store a danger badge.

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/environment]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/environment/panel.go#panels/branding/environment]{meta='title="admin/panel.go"'}

## Colors

Pass an opaque CSS color for each role you want to change. Halogen derives shades for both modes. Check contrast again if your [theme](../rust/extending/themes.md) changes the surfaces.

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/colors-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/colors/admin/panel.go#panels/branding/colors-1]{meta='title="admin/panel.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Palette | `colors` | `Colors` | Applies the palette to the panel. |
| Main controls | `primary` | `Primary` | Highlights the main action. |
| Feedback | `success`, `warning`, `danger`, `info` | `Success`, `Warning`, `Danger`, `Info` | Colors status indicators. |
| Neutrals | `gray` | `Gray` | Sets the neutral scale. |
| Extra role | `register` | `Register` | Adds a kebab-case name distinct from the six roles. |

Start with the main action color.

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/colors-3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/colors/primary/panel.go#panels/branding/colors-3]{meta='title="admin/panel.go"'}

Register a separate color for featured products before selecting it with :rust[`Color::custom`]:go[`schema.CustomColor`].

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/colors-4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/colors/register/panel.go#panels/branding/colors-4]{meta='title="admin/panel.go"'}

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/colors-5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/panels/branding/colors/register/products.go#panels/branding/colors-5]{meta='title="admin/products.go"'}

## Icons

Choose a Lucide shape from the [icon catalog](../shared/catalog.md#icons). For `shopping-cart`, use :rust[`Icon::ShoppingCart`]:go[`schema.IconShoppingCart`]. Use :rust[`icons`]:go[`Icons`] to replace interface icons by alias.

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/icons-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/icons/admin/panel.go#panels/branding/icons-1]{meta='title="admin/panel.go"'}

### Icon sets

Bundle custom drawings in an icon set. Give each drawing a kebab-case name prefixed with the set ID and a hyphen. Use the [allowed SVG elements](../shared/catalog.md#what-a-drawing-holds) on a 24 by 24 grid.

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/icons-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/icons/mark/panel.go#panels/branding/icons-2]{meta='title="admin/panel.go"'}

Refer to the drawing with :rust[`Icon::custom`]:go[`schema.CustomIcon`]. Register the set with :rust[`icon_set`]:go[`IconSet`]. Later sets override earlier aliases. Panel overrides win. For a browser-only drawing, call `registerHalogenIcon` from `@halogenhq/core/registry` in an asset module.

Before publishing a set, cover every alias and run :rust[`assert_icon_set_conforms`]:go[`halogentest.AssertIconSetConforms`].

## Layout

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/layout-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/layout/admin/panel.go#panels/branding/layout-1]{meta='title="admin/panel.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Content | `max_content_width` | `MaxContentWidth` | Caps regular pages at 80rem by default. |
| Account card | `simple_page_max_content_width` | `SimplePageMaxContentWidth` | Caps login and recovery cards at 24rem by default. |
| Sidebar | `sidebar` | `Sidebar` | Configures the navigation beside the page. |
| Widths | `width`, `collapsed_width` | `Width`, `CollapsedWidth` | Sets expanded and rail widths as CSS lengths. |
| Folding | `fully_collapsible`, `without_collapsing` | `FullyCollapsible`, `WithoutCollapsing` | Hides the rail when folded or keeps navigation expanded. |
| Overlay | `breakpoint` | `Breakpoint` | Opens navigation over the page below this screen size. |

By default the 16rem sidebar folds to a 3rem rail. Below the large breakpoint it opens over the page.

Override the panel width on a resource or page when a table needs the full window. Pass :rust[`Width::Full`]:go[`schema.WidthFull`] to remove the cap.

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/layout-2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/branding/layout/admin/orders.go#panels/branding/layout-2]{meta='title="admin/orders.go"'}

### First paint

The first response draws the shell with the saved mode and sidebar state. Icons registered only in the browser wait for their module to load.
