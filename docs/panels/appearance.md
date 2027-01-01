---
title: Appearance
description: Set the logo, colors, fonts and icons of a panel and the logo of its emails, choose light or dark, and size the sidebar and the content.
---

## Introduction

You may make a panel look like it belongs to your company without writing any CSS. For most teams, one color is enough to start with:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/colors-3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/colors/primary/panel.go#panels/branding/colors-3]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Appearance/Snippets.php#panels/branding/colors-3]{meta='title="app/Providers/AdminPanelProvider.php"'}

This page covers the name and logo, the logo of emails, colors, fonts, icons and the size of the layout. To change more than that, such as the corners of buttons, you may add [a CSS file of your own](../customization/themes.md#adding-a-css-file).

## Setting the name and logo

By default, the name of your application appears at the top of the sidebar and in the browser tab. It comes from `APP_NAME`. To use another name for the panel, use the :rust[`brand_name`]:go[`BrandName`]:php[`brandName`] method:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/name]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/name]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Appearance/Snippets.php#panels/branding/name]{meta='title="app/Providers/AdminPanelProvider.php"'}

If you have a logo, you may show it in place of the name using :rust[`brand_logo`]:go[`BrandLogo`]:php[`brandLogo`]:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/logo]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/logo]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Appearance/Snippets.php#panels/branding/logo]{meta='title="app/Providers/AdminPanelProvider.php"'}

Pass addresses of images that your application serves. Only the first line is required:

- :rust[`dark_mode_brand_logo`]:go[`DarkModeBrandLogo`]:php[`darkModeBrandLogo`] is a second image for dark mode.
- :rust[`brand_logo_height`]:go[`BrandLogoHeight`]:php[`brandLogoHeight`] sets the height as a CSS length, `1.5rem` by default.
- :rust[`brand_logo_collapsed`]:go[`BrandLogoCollapsed`]:php[`brandLogoCollapsed`] is a small image for the collapsed sidebar, where a wide logo doesn't fit.

People who use a screen reader hear the panel's name in place of the logo, so set both.

## Setting the browser and home screen icons

The browser tab shows the first letters of the panel's name. You may set your own icon using :rust[`favicon`]:go[`Favicon`]:php[`favicon`]. The :rust[`touch_icon`]:go[`TouchIcon`]:php[`touchIcon`] is the one that a phone shows when someone adds the panel to their home screen. It should be a PNG image of 180 by 180 pixels:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/browser-icons]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/browser-icons]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Appearance/Snippets.php#panels/branding/browser-icons]{meta='title="app/Providers/AdminPanelProvider.php"'}

### Installing the panel as an app

You may let your team install the panel on their computer or phone, where it opens in a window of its own. Use the :rust[`manifest`]:go[`Manifest`]:php[`manifest`] method for this. :rust[`theme_color`]:go[`ThemeColor`]:php[`themeColor`] colors the browser's bar around it, and :rust[`dark`]:go[`Dark`]:php[`dark`] sets another color for dark mode:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/manifest]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/manifest]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Appearance/Snippets.php#panels/branding/manifest]{meta='title="app/Providers/AdminPanelProvider.php"'}

## Setting the logo of emails

The emails of a panel, such as a password reset or a sign-in code, use Laravel's layout. It shows `APP_NAME` at the top, even if the panel has another name.

:::rust
To show your logo there, set `MAIL_LOGO_URL` to its public address:

```ini {title=".env"}
MAIL_LOGO_URL=https://shop.example.com/brand/logo-mail.png
```

Use a PNG image 64 pixels tall and at most 400 pixels wide, because Gmail and Outlook don't show SVG images. The other emails of your application show the logo too.
:::

:::go
To show your logo there, set `MAIL_LOGO_URL` to its public address:

```ini {title=".env"}
MAIL_LOGO_URL=https://shop.example.com/brand/logo-mail.png
```

Use a PNG image 64 pixels tall and at most 400 pixels wide, because Gmail and Outlook don't show SVG images. The other emails of your application show the logo too.
:::

:::php
To show your logo there, copy Laravel's email views to your application:

```shell
php artisan vendor:publish --tag=laravel-mail
```

Then replace the content of the link in the header with your logo:

```html {title="resources/views/vendor/mail/html/header.blade.php"}
<a href="{{ $url }}" style="display: inline-block;">
    <img src="https://shop.example.com/brand/logo-mail.png" height="32" alt="Shop">
</a>
```

Use a PNG image, because Gmail and Outlook don't show SVG images. The other emails of your application show the logo too.
:::

To change the words of these emails, see [Languages](languages.md#notifications).

## Changing the colors [#colors]

A panel has six colors, and you may change them using the :rust[`colors`]:go[`Colors`]:php[`colors`] method. Write each one as CSS does, such as a hex code or `oklch`:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/colors-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/colors/admin/panel.go#panels/branding/colors-1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Appearance/Palette/AdminPanelProvider.php#panels/branding/colors-1]{meta='title="app/Providers/AdminPanelProvider.php"'}

- :rust[`primary`]:go[`Primary`]:php[`primary`] is the color of main buttons, links and the selected item.
- :rust[`success`]:go[`Success`]:php[`success`], :rust[`warning`]:go[`Warning`]:php[`warning`], :rust[`danger`]:go[`Danger`]:php[`danger`] and :rust[`info`]:go[`Info`]:php[`info`] are for badges, messages and buttons that have a meaning.
- :rust[`gray`]:go[`Gray`]:php[`gray`] is for neutral badges, switches and buttons. The page's background and text stay as they are.

Halogen makes lighter and darker shades of each color, for light and dark mode. It adjusts them until text is easy to read, so a button may be slightly darker than the color you wrote. If your theme changes the backgrounds, [check the contrast](../customization/design-tokens.md#checking-the-contrast) again.

The color can't be transparent.

### Adding a color

You may add a color of your own using :rust[`register`]:go[`Register`]:php[`register`]. Give it a name in lowercase, with hyphens between words. The names of the six colors are taken:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/colors-4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/colors/register/panel.go#panels/branding/colors-4]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Appearance/Teal/AdminPanelProvider.php#panels/branding/colors-4]{meta='title="app/Providers/AdminPanelProvider.php"'}

You may then name it with :rust[`Color::custom`]:go[`schema.CustomColor`]:php[`CustomColor`] wherever Halogen takes a color, such as in a table column:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/colors-5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/panels/branding/colors/register/products.go#panels/branding/colors-5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Appearance/ProductResource.php#panels/branding/colors-5]{meta='title="app/Admin/ProductResource.php"'}

:rust[If you use a color that the panel doesn't have, the application doesn't start.]:go[If you use a color that the panel doesn't have, the application doesn't start.]:php[While `APP_DEBUG` is on, the panel shows an error if a table, a form, an infolist or an action uses a color that it doesn't have.]

## Changing the fonts

By default, the panel uses Inter for text, JetBrains Mono for code, and the serif font of the user's system. You may choose others using :rust[`font`]:go[`Font`]:php[`font`], :rust[`mono_font`]:go[`MonoFont`]:php[`monoFont`] and :rust[`serif_font`]:go[`SerifFont`]:php[`serifFont`]:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/fonts/panel.go#panels/branding/2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Appearance/Fonts/AdminPanelProvider.php#panels/branding/2]{meta='title="app/Providers/AdminPanelProvider.php"'}

:rust[`url`]:go[`URL`]:php[`url`] is the address of a stylesheet that loads the font. Write this stylesheet in `public/`, with the font file beside it:

```css {title="public/fonts/lexend.css"}
@font-face {
    font-family: 'Lexend';
    src: url('lexend.woff2') format('woff2');
    font-weight: 100 900;
    font-display: swap;
}
```

`font-family` is the name that you give the panel. `100 900` is the range of weights in a variable font. If your font has one file for each weight, write one `@font-face` for each, with a single number.

Keep the font files in your application, because the panel's security policy refuses files from other sites. If you leave the address out, the font must already be on the user's computer.

## Changing the spacing

If your team works with long forms on small screens, you may bring everything closer together using the :rust[`density`]:go[`Density`]:php[`density`] method:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/density]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/density]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Appearance/Snippets.php#panels/branding/density]{meta='title="app/Providers/AdminPanelProvider.php"'}

The rows of a table are already compact by default, so this changes what is around them. You may set [the density of a table](../tables/layout.md#styling-the-rows) on its own. On a touch screen, buttons stay large enough to press.

## Light and dark mode

By default, the panel follows the user's system, and users may choose another mode from their menu. The browser remembers the choice. To change the mode that the panel starts with, use :rust[`default_theme_mode`]:go[`DefaultThemeMode`]:php[`defaultThemeMode`]:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/dark/panel.go#panels/branding/3]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Appearance/Dark/AdminPanelProvider.php#panels/branding/3]{meta='title="app/Providers/AdminPanelProvider.php"'}

If your panel only looks right in one mode, set that mode, then take the choice out of the menu using :rust[`without_theme_switcher`]:go[`WithoutThemeSwitcher`]:php[`withoutThemeSwitcher`]. Every user then gets light mode here, whatever they chose before:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/light-only]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/light-only]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Appearance/Snippets.php#panels/branding/light-only]{meta='title="app/Providers/AdminPanelProvider.php"'}

## Showing the environment [#mark-the-environment]

If your team uses a test version of the panel, it's easy to mistake it for the real one. You may show a badge and a colored line at the top using the :rust[`environment_indicator`]:go[`EnvironmentIndicator`]:php[`environmentIndicator`] method:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/environment-indicator]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/environment-indicator]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Appearance/Snippets.php#panels/branding/environment-indicator]{meta='title="app/Providers/AdminPanelProvider.php"'}

The badge is amber on staging and blue on any other environment. In production it doesn't appear. On a phone the badge is in the sidebar, and the line stays at the top.

You may decide this yourself using :rust[`environment_indicator_with`]:go[`EnvironmentIndicatorFunc`]:php[`environmentIndicatorUsing`]. Here, the live store has a red badge, and local copies have none:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/environment]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/environment/panel.go#panels/branding/environment]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Appearance/Environment/AdminPanelProvider.php#panels/branding/environment]{meta='title="app/Providers/AdminPanelProvider.php"'}

:rust[`EnvironmentIndicator::new`]:go[`NewEnvironmentIndicator`]:php[`EnvironmentIndicator::make`] takes your own text, and :rust[`color`]:go[`Color`]:php[`color`] sets its color. :rust[`EnvironmentIndicator::of`]:go[`EnvironmentIndicatorOf`]:php[`EnvironmentIndicator::of`] gives the badge that Halogen would show, and a red one for production.

## Changing icons

Halogen includes the icons of [Lucide](https://lucide.dev/icons). You name one by its constant, so the `shopping-cart` icon is :rust[`Icon::ShoppingCart`]:go[`schema.IconShoppingCart`]:php[`Icon::ShoppingCart`].

The panel also shows icons of its own, such as the one in the search field. You may replace them using the :rust[`icons`]:go[`Icons`]:php[`icon`] method:php[, one place at a time]:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/icons-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/icons/admin/panel.go#panels/branding/icons-1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Appearance/Icons/AdminPanelProvider.php#panels/branding/icons-1]{meta='title="app/Providers/AdminPanelProvider.php"'}

The [icon list](../shared/catalog-and-icons.md) names each place you may change.

### Using your own drawings [#icon-sets]

If you need an icon that Lucide doesn't have, such as your logo, you may add an icon set. It holds the drawings, and may also say where the panel uses them:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/icons-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/icons/mark/panel.go#panels/branding/icons-2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Appearance/Drawings/AdminPanelProvider.php#panels/branding/icons-2]{meta='title="app/Providers/AdminPanelProvider.php"'}

Each drawing is on a grid of 24 by 24. Its name starts with the ID of the set, so `shop-icons` has a drawing called `shop-icons-mark`. Write both in lowercase, with hyphens between words. :php[In this sample, the file is `resources/icons.json`.] The [icon list](../shared/catalog-and-icons.md) also names the SVG elements that a drawing may have.

You use the drawing anywhere with :rust[`Icon::custom`]:go[`schema.CustomIcon`]:php[`CustomIcon`].

You may add several sets with :rust[`icon_set`]:go[`IconSet`]:php[`iconSet`]. If two of them replace the same icon, the last one wins. What you set with :rust[`icons`]:go[`Icons`]:php[`icon`] wins over every set.

If only your own frontend components use a drawing, you may register it in the browser with `registerHalogenIcon` from `@halogenhq/core/registry`. It appears once your frontend code has loaded.

:rust[To use a set in several applications, put it in a crate of its own:]:go[To use a set in several applications, put it in a module of its own:]:php[To use a set in several applications, put it in a package of its own:]

:::rust
```text
acme-halogen-phosphor-icons/
├── Cargo.toml
├── icons.json
└── src/
    └── lib.rs
```

`lib.rs` holds a public type that implements `IconSet`, as `ShopIcons` does, with `include_str!("../icons.json")` as its drawings. An application adds the type to its panel with `icon_set`.
:::

:::go
```text
acme-halogen-phosphor-icons/
├── go.mod
├── icons.go
└── icons.json
```

`icons.go` holds a public function that returns the set, which `NewIconSet` makes as in the sample. An application passes what the function returns to `IconSet`.
:::

:::php
```text
acme-halogen-phosphor-icons/
├── composer.json
├── icons.json
└── src/
    └── PhosphorIcons.php
```

`PhosphorIcons` has a static `make` method that returns the set, with `__DIR__.'/../icons.json'` as its drawings. An application passes `PhosphorIcons::make()` to `iconSet`.
:::

If the set replaces all of the panel's icons, test it with :rust[`assert_icon_set_conforms`]:go[`halogentest.AssertIconSetConforms`]:php[`assertIconSetConforms`], which fails if a place has no icon.

## Changing the layout [#layout]

### Limiting the width of pages

On a wide screen, long lines are hard to read, so pages stop at `80rem`. Dashboards and lists hold charts and tables instead of long lines, so they go on to `96rem`. You may set one width for all of them using :rust[`max_content_width`]:go[`MaxContentWidth`]:php[`maxContentWidth`]. The login page and other small pages stop at `24rem`, which you change using :rust[`simple_page_max_content_width`]:go[`SimplePageMaxContentWidth`]:php[`simplePageMaxContentWidth`]:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/layout-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/layout/admin/panel.go#panels/branding/layout-1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Appearance/Layout/AdminPanelProvider.php#panels/branding/layout-1]{meta='title="app/Providers/AdminPanelProvider.php"'}

A resource or a page may have a width of its own. If a table has many columns, you may let it use the whole window:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/layout-2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/branding/layout/admin/orders.go#panels/branding/layout-2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Appearance/OrderResource.php#panels/branding/layout-2]{meta='title="app/Admin/OrderResource.php"'}

### Resizing the sidebar

The sidebar is `16rem` wide, and `3rem` when collapsed. You may change this using the :rust[`sidebar`]:go[`Sidebar`]:php[`sidebar`] method, with :rust[`width`]:go[`Width`]:php[`width`] and :rust[`collapsed_width`]:go[`CollapsedWidth`]:php[`collapsedWidth`]:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/sidebar-width]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/sidebar-width]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Appearance/Snippets.php#panels/branding/sidebar-width]{meta='title="app/Providers/AdminPanelProvider.php"'}

### Choosing how the sidebar collapses

Users may collapse the sidebar with the button at the top, or with `Ctrl+B` (`Cmd+B` on a Mac). Only the icons remain, and the panel remembers this on their next visit.

On a window narrower than `80rem`, the sidebar starts as its icons, which leaves more room for the page. A user who opens it finds it open on the next visit too. It also collapses while the assistant or a discussion is open beside the page. It opens again when that closes. If a user opens the sidebar meanwhile, it stays open.

If you want to hide the whole sidebar instead of keeping its icons, use :rust[`fully_collapsible`]:go[`FullyCollapsible`]:php[`fullyCollapsible`]:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/fully-collapsible]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/fully-collapsible]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Appearance/Snippets.php#panels/branding/fully-collapsible]{meta='title="app/Providers/AdminPanelProvider.php"'}

To keep it open at all times, use :rust[`without_collapsing`]:go[`WithoutCollapsing`]:php[`withoutCollapsing`] instead.

### Opening the sidebar over the page

On a small screen there is no room beside the page, so the sidebar opens over it from a button. This happens below `64rem`, which includes a tablet held upright. Once the title has scrolled away, the top bar shows the page's name. You may choose another width using :rust[`breakpoint`]:go[`Breakpoint`]:php[`breakpoint`]:

::include[../../rust/examples/shop/docs/panels/src/branding.rs#panels/branding/sidebar-breakpoint]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/branding/options/panel.go#panels/branding/sidebar-breakpoint]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Appearance/Snippets.php#panels/branding/sidebar-breakpoint]{meta='title="app/Providers/AdminPanelProvider.php"'}

## Available methods

These methods belong to the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Name | `brand_name` | `BrandName` | `brandName` | Replace the name of the application. |
| Logo | `brand_logo`, `dark_mode_brand_logo`, `brand_logo_collapsed` | `BrandLogo`, `DarkModeBrandLogo`, `BrandLogoCollapsed` | `brandLogo`, `darkModeBrandLogo`, `brandLogoCollapsed` | Set the image, and others for dark mode and the collapsed sidebar. |
| Logo size | `brand_logo_height` | `BrandLogoHeight` | `brandLogoHeight` | Set the height. |
| Browser icons | `favicon`, `touch_icon` | `Favicon`, `TouchIcon` | `favicon`, `touchIcon` | Set the icons of the tab and the home screen. |
| Installing | `manifest`, `theme_color` | `Manifest`, `ThemeColor` | `manifest`, `themeColor` | Let users install the panel, and color the browser's bar. |
| Colors | `colors` | `Colors` | `colors` | Set the palette. |
| Fonts | `font`, `mono_font`, `serif_font` | `Font`, `MonoFont`, `SerifFont` | `font`, `monoFont`, `serifFont` | Set the fonts of text, code and serif text. |
| Spacing | `density` | `Density` | `density` | Bring everything closer together. |
| Mode | `default_theme_mode`, `without_theme_switcher` | `DefaultThemeMode`, `WithoutThemeSwitcher` | `defaultThemeMode`, `withoutThemeSwitcher` | Choose the first mode, and take the choice out of the menu. |
| Environment | `environment_indicator`, `environment_indicator_with` | `EnvironmentIndicator`, `EnvironmentIndicatorFunc` | `environmentIndicator`, `environmentIndicatorUsing` | Mark environments other than production. |
| Icons | `icons`, `icon_set` | `Icons`, `IconSet` | `icon`, `iconSet` | Replace the panel's icons and add drawings. |
| Widths | `max_content_width`, `simple_page_max_content_width` | `MaxContentWidth`, `SimplePageMaxContentWidth` | `maxContentWidth`, `simplePageMaxContentWidth` | Limit pages and small pages. |
| Sidebar | `sidebar` | `Sidebar` | `sidebar` | Configure the sidebar. |

These belong to the values you pass:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Color roles | `primary`, `success`, `warning`, `danger`, `info`, `gray` | `Primary`, `Success`, `Warning`, `Danger`, `Info`, `Gray` | `primary`, `success`, `warning`, `danger`, `info`, `gray` | Change one of the six colors. |
| Your own color | `register` | `Register` | `register` | Add a color under a name. |
| Browser color | `ThemeColor::new`, `dark` | `NewThemeColor`, `Dark` | `ThemeColor::make`, `dark` | Set the color, and one for dark mode. |
| Font | `Font::new`, `url` | `NewFont`, `URL` | `Font::make`, `url` | Name a font and its stylesheet. |
| Environment badge | `EnvironmentIndicator::new`, `EnvironmentIndicator::of`, `color` | `NewEnvironmentIndicator`, `EnvironmentIndicatorOf`, `Color` | `EnvironmentIndicator::make`, `EnvironmentIndicator::of`, `color` | Set the text and color of the badge. |
| Sidebar width | `width`, `collapsed_width` | `Width`, `CollapsedWidth` | `width`, `collapsedWidth` | Set the width when open and collapsed. |
| Sidebar collapsing | `fully_collapsible`, `without_collapsing` | `FullyCollapsible`, `WithoutCollapsing` | `fullyCollapsible`, `withoutCollapsing` | Hide the whole sidebar, or keep it open. |
| Small screens | `breakpoint` | `Breakpoint` | `breakpoint` | Choose when the sidebar opens over the page. |
