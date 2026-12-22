---
title: Appearance
description: Set the logo, colors, fonts and icons of a panel, choose light or dark, and size the sidebar and the content.
type: how-to
related:
  - panels/navigation
  - customization/themes
  - customization/design-tokens
  - shared/catalog-and-icons
filament: Panel
api:
  rust: halogen::Panel
  go: halogenhq.dev/halogen.Panel
---

## Introduction

You may make a panel look like it belongs to your company without writing any CSS. For most teams, one color is enough to start with:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/colors-3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/colors/primary/panel.go#panels/branding/colors-3]{meta='title="admin/panel.go"'}

This page covers the name and logo, colors, fonts, icons and the size of the layout. To change more than that, such as the shape of buttons, you may write a [theme](../customization/themes.md).

## Setting the name and logo

The name of your application appears at the top of the sidebar and in the browser tab. Halogen reads it from `APP_NAME`. To use another name for the panel, use the :rust[`brand_name`]:go[`BrandName`] method:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/name]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/name]{meta='title="admin/panel.go"'}

If you have a logo, it takes the place of the name. Set it using :rust[`brand_logo`]:go[`BrandLogo`]:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/logo]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/logo]{meta='title="admin/panel.go"'}

Pass addresses of images that your application serves. Only the first line is required:

- :rust[`dark_mode_brand_logo`]:go[`DarkModeBrandLogo`] is a second image for dark mode.
- :rust[`brand_logo_height`]:go[`BrandLogoHeight`] sets the height as a CSS length, `1.5rem` by default.
- :rust[`brand_logo_collapsed`]:go[`BrandLogoCollapsed`] is a small image for the collapsed sidebar, where a wide logo doesn't fit.

People who use a screen reader hear the panel's name in place of the logo, so set both.

## Setting the browser and home screen icons

You may set the icon of the browser tab using :rust[`favicon`]:go[`Favicon`]. The :rust[`touch_icon`]:go[`TouchIcon`] is the one that a phone shows when someone adds the panel to their home screen. It should be a PNG image of 180 by 180 pixels:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/browser-icons]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/browser-icons]{meta='title="admin/panel.go"'}

### Installing the panel as an app

The :rust[`manifest`]:go[`Manifest`] method lets your team install the panel on their computer or phone, where it opens in a window of its own. :rust[`theme_color`]:go[`ThemeColor`] colors the browser's bar around it, and :rust[`dark`]:go[`Dark`] sets another color for dark mode:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/manifest]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/manifest]{meta='title="admin/panel.go"'}

## Changing the colors [#colors]

A panel has six colors, and you may change them using the :rust[`colors`]:go[`Colors`] method. Write each one as CSS does, such as a hex code or `oklch`:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/colors-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/colors/admin/panel.go#panels/branding/colors-1]{meta='title="admin/panel.go"'}

- :rust[`primary`]:go[`Primary`] is the color of main buttons, links and the selected item.
- :rust[`success`]:go[`Success`], :rust[`warning`]:go[`Warning`], :rust[`danger`]:go[`Danger`] and :rust[`info`]:go[`Info`] are for badges, messages and buttons that have a meaning.
- :rust[`gray`]:go[`Gray`] is for neutral badges, switches and buttons. The page's background and text stay as they are.

Halogen makes lighter and darker shades of each color, for light and dark mode. It adjusts them until text is easy to read, so a button may be slightly darker than the color you wrote. The color can't be transparent. If your theme changes the backgrounds, check the contrast again.

### Adding a color

You may add a color of your own using :rust[`register`]:go[`Register`]. Give it a name in lowercase, with hyphens between words. The names of the six colors are taken:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/colors-4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/colors/register/panel.go#panels/branding/colors-4]{meta='title="admin/panel.go"'}

You may then name it with :rust[`Color::custom`]:go[`schema.CustomColor`] wherever Halogen takes a color, such as in a table column:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/colors-5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/panels/branding/colors/register/products.go#panels/branding/colors-5]{meta='title="admin/products.go"'}

If you use a color that the panel doesn't have, the application doesn't start.

## Changing the fonts

By default, the panel uses Inter for text, JetBrains Mono for code, and the serif font of the user's system. You may choose others using :rust[`font`]:go[`Font`], :rust[`mono_font`]:go[`MonoFont`] and :rust[`serif_font`]:go[`SerifFont`]:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/fonts/panel.go#panels/branding/2]{meta='title="admin/panel.go"'}

:rust[`url`]:go[`URL`] is the address of a stylesheet that loads the font. Host it with your application, because the panel's security policy refuses files from other sites. If you leave the address out, the font must already be on the user's computer.

## Changing the spacing

If your team works with a lot of rows, you may bring everything closer together using the :rust[`density`]:go[`Density`] method:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/density]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/density]{meta='title="admin/panel.go"'}

On a touch screen, buttons stay large enough to press.

## Light and dark mode

By default, the panel follows the user's system, and users may choose another mode from their menu. The browser remembers the choice. To change the mode that the panel starts with, use :rust[`default_theme_mode`]:go[`DefaultThemeMode`]:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/dark/panel.go#panels/branding/3]{meta='title="admin/panel.go"'}

If your panel only looks right in light mode, use :rust[`without_dark_mode`]:go[`WithoutDarkMode`]. For the opposite, use :rust[`force_dark_mode`]:go[`ForceDarkMode`]. Users then have no choice to make:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/light-only]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/light-only]{meta='title="admin/panel.go"'}

To hide the choice from the menu, use :rust[`without_theme_switcher`]:go[`WithoutThemeSwitcher`]. Everyone then gets the mode you set, which is the system's in this example:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/without-theme-switcher]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/without-theme-switcher]{meta='title="admin/panel.go"'}

## Showing the environment [#mark-the-environment]

If your team uses a test version of the panel, it's easy to mistake it for the real one. The :rust[`environment_indicator`]:go[`EnvironmentIndicator`] method shows a badge and a colored line at the top:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/environment-indicator]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/environment-indicator]{meta='title="admin/panel.go"'}

The badge is amber on staging and blue on any other environment. In production it doesn't appear.

You may decide this yourself using :rust[`environment_indicator_with`]:go[`EnvironmentIndicatorFunc`]. Here, the live store has a red badge, and local copies have none:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/environment]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/environment/panel.go#panels/branding/environment]{meta='title="admin/panel.go"'}

:rust[`EnvironmentIndicator::new`]:go[`NewEnvironmentIndicator`] takes your own text, and :rust[`color`]:go[`Color`] sets its color. :rust[`EnvironmentIndicator::of`]:go[`EnvironmentIndicatorOf`] gives the badge that Halogen would show, and a red one for production.

## Changing icons

Halogen includes the icons of [Lucide](https://lucide.dev/icons). You name one by its constant, so the `shopping-cart` icon is :rust[`Icon::ShoppingCart`]:go[`schema.IconShoppingCart`].

The panel also shows icons of its own, such as the one in the search field. You may replace them using the :rust[`icons`]:go[`Icons`] method:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/icons-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/icons/admin/panel.go#panels/branding/icons-1]{meta='title="admin/panel.go"'}

The [icon list](../shared/catalog-and-icons.md) names each place you may change.

### Using your own drawings [#icon-sets]

If you need an icon that Lucide doesn't have, such as your logo, you may add an icon set. It holds the drawings, and may also say where the panel uses them:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/icons-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/icons/mark/panel.go#panels/branding/icons-2]{meta='title="admin/panel.go"'}

Each drawing is on a grid of 24 by 24. Its name starts with the ID of the set, so `shop-icons` has a drawing called `shop-icons-mark`. Write both in lowercase, with hyphens between words. The [same page](../shared/catalog-and-icons.md) lists the SVG elements that a drawing may have. You use the drawing anywhere with :rust[`Icon::custom`]:go[`schema.CustomIcon`].

You may add several sets with :rust[`icon_set`]:go[`IconSet`]. If two of them replace the same icon, the last one wins. What you set with :rust[`icons`]:go[`Icons`] wins over every set.

If a drawing is only used by your own frontend components, you may register it in the browser with `registerHalogenIcon` from `@halogenhq/core/registry`. It appears once your frontend code has loaded.

If you plan to publish a set that replaces all of the panel's icons, test it with :rust[`assert_icon_set_conforms`]:go[`halogentest.AssertIconSetConforms`]. The test fails if a place has no icon.

## Changing the layout [#layout]

### Limiting the width of pages

On a wide screen, long lines are hard to read, so pages stop at `80rem`. You may change that using :rust[`max_content_width`]:go[`MaxContentWidth`]. The login page and other small pages stop at `24rem`, which you change using :rust[`simple_page_max_content_width`]:go[`SimplePageMaxContentWidth`]:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/layout-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/layout/admin/panel.go#panels/branding/layout-1]{meta='title="admin/panel.go"'}

A resource or a page may have a width of its own. If a table has many columns, you may let it use the whole window:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/layout-2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/branding/layout/admin/orders.go#panels/branding/layout-2]{meta='title="admin/orders.go"'}

### Resizing the sidebar

The :rust[`sidebar`]:go[`Sidebar`] method sets up the sidebar. It is `16rem` wide, and `3rem` when collapsed. You may change these using :rust[`width`]:go[`Width`] and :rust[`collapsed_width`]:go[`CollapsedWidth`]:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/sidebar-width]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/sidebar-width]{meta='title="admin/panel.go"'}

### Choosing how the sidebar collapses

Users may collapse the sidebar with the button at the top, or with `Ctrl+B` (`Cmd+B` on a Mac). Only the icons remain, and the panel remembers this on their next visit.

If you would rather hide the sidebar completely, use :rust[`fully_collapsible`]:go[`FullyCollapsible`]:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/fully-collapsible]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/fully-collapsible]{meta='title="admin/panel.go"'}

To keep it open at all times, use :rust[`without_collapsing`]:go[`WithoutCollapsing`] instead.

### Opening the sidebar over the page

On a small screen there is no room beside the page, so the sidebar opens over it from a button. This happens below `64rem`, so a tablet held upright gives its whole width to the page. You may choose another width using :rust[`breakpoint`]:go[`Breakpoint`]:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/sidebar-breakpoint]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/sidebar-breakpoint]{meta='title="admin/panel.go"'}

## Available methods

These methods belong to the panel:

| Option | Rust | Go | Does |
|---|---|---|---|
| Name | `brand_name` | `BrandName` | Replace the name of the application. |
| Logo | `brand_logo`, `dark_mode_brand_logo`, `brand_logo_collapsed` | `BrandLogo`, `DarkModeBrandLogo`, `BrandLogoCollapsed` | Set the image, and others for dark mode and the collapsed sidebar. |
| Logo size | `brand_logo_height` | `BrandLogoHeight` | Set the height. |
| Browser icons | `favicon`, `touch_icon` | `Favicon`, `TouchIcon` | Set the icons of the tab and the home screen. |
| Installing | `manifest`, `theme_color` | `Manifest`, `ThemeColor` | Let users install the panel, and color the browser's bar. |
| Colors | `colors` | `Colors` | Set the palette. |
| Fonts | `font`, `mono_font`, `serif_font` | `Font`, `MonoFont`, `SerifFont` | Set the fonts of text, code and serif text. |
| Spacing | `density` | `Density` | Bring everything closer together. |
| Mode | `default_theme_mode`, `without_dark_mode`, `force_dark_mode`, `without_theme_switcher` | `DefaultThemeMode`, `WithoutDarkMode`, `ForceDarkMode`, `WithoutThemeSwitcher` | Choose the first mode, allow only one or hide the choice. |
| Environment | `environment_indicator`, `environment_indicator_with` | `EnvironmentIndicator`, `EnvironmentIndicatorFunc` | Mark environments other than production. |
| Icons | `icons`, `icon_set` | `Icons`, `IconSet` | Replace the panel's icons and add drawings. |
| Widths | `max_content_width`, `simple_page_max_content_width` | `MaxContentWidth`, `SimplePageMaxContentWidth` | Limit pages and small pages. |
| Sidebar | `sidebar` | `Sidebar` | Configure the sidebar. |

These belong to the values you pass:

| Option | Rust | Go | Does |
|---|---|---|---|
| Color roles | `primary`, `success`, `warning`, `danger`, `info`, `gray` | `Primary`, `Success`, `Warning`, `Danger`, `Info`, `Gray` | Change one of the six colors. |
| Your own color | `register` | `Register` | Add a color under a name. |
| Browser color | `ThemeColor::new`, `dark` | `NewThemeColor`, `Dark` | Set the color, and one for dark mode. |
| Font | `Font::new`, `url` | `NewFont`, `URL` | Name a font and its stylesheet. |
| Environment badge | `EnvironmentIndicator::new`, `EnvironmentIndicator::of`, `color` | `NewEnvironmentIndicator`, `EnvironmentIndicatorOf`, `Color` | Set the text and color of the badge. |
| Sidebar width | `width`, `collapsed_width` | `Width`, `CollapsedWidth` | Set the width when open and collapsed. |
| Sidebar collapsing | `fully_collapsible`, `without_collapsing` | `FullyCollapsible`, `WithoutCollapsing` | Hide the whole sidebar, or keep it open. |
| Small screens | `breakpoint` | `Breakpoint` | Choose when the sidebar opens over the page. |
