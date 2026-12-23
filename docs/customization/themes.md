---
title: Themes
description: Restyle a panel with a stylesheet of your own, install a theme that someone shared, or write one that any panel can use.
type: how-to
api:
  rust: halogen::Theme
  go: halogenhq.dev/halogen.Theme
  php: Halogen\Theme
related:
  - customization/design-tokens
  - customization/custom-components
  - panels/appearance
  - plugins/publish-a-plugin
---

## Introduction

A theme is a stylesheet that changes how a panel looks. You may round the corners, tighten the spacing or give cards another background, while the pages work as before.

If you only want your own color, font or logo, you don't need a theme. Set them on the panel, as [Appearance](../panels/appearance.md) shows. There are two reasons to use a theme:

- You found a theme that you like. [Install it](#installing-a-theme) with one line.
- You want to write CSS, or use Tailwind classes in your own components. [Compile a stylesheet](#compiling-your-own-stylesheet) for the panel.

## Installing a theme

A theme that someone shares is a :rust[crate]:go[Go module]:php[Composer package]. Once it is among your dependencies, add it to the panel using the :rust[`theme_preset`]:go[`ThemePreset`]:php[`themePreset`] method:

::include[../../rust/examples/shop/docs/extending/src/themes.rs#extending/themes/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/themes/layered/panel.go#extending/themes/2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Themes/Installed/AdminPanelProvider.php#extending/themes/2]{meta='title="app/Providers/AdminPanelProvider.php"'}

A theme may bring its own colors and [density](../panels/appearance.md#changing-the-spacing). What you set on the panel wins over it, so this panel is blue whatever color the theme chose.

You may add several themes. Halogen loads them in the order that you list them, so the last one wins where two of them change the same thing. :rust[If you add the same theme twice, it loads once. Two different themes with the same ID stop the application from starting.]:go[If two themes have the same ID, the panel keeps the first.]:php[If you add the same theme twice, it loads once. Two different themes can't have the same ID.]

## Compiling your own stylesheet

Halogen's stylesheet only has the Tailwind classes that its own components use. If your [custom components](custom-components.md) use other classes, compile a stylesheet that includes them. :rust[This command creates one and loads it in your panel:]:go[This command creates one:]:php[This command creates one:]

:::rust
```shell
laravel make:halogen-theme
npm install --save-dev tailwindcss @tailwindcss/cli @halogenhq/react
```
:::

:::go
```shell
laravel make:halogen-theme
npm install --save-dev tailwindcss @tailwindcss/cli @halogenhq/react
```
:::

:::php
```shell
php artisan make:halogen-theme
npm install --save-dev tailwindcss @tailwindcss/cli @halogenhq/react
```
:::

The file imports Halogen's stylesheet. The `@source` lines tell Tailwind where your components are:

```css {title="resources/css/halogen/theme.css"}
@import '@halogenhq/react/app.css';

@source '../../js/halogen';
@source '../../../public/halogen';
```

Keep the import first, and write your own CSS below it. Then compile the file:

```shell
npx @tailwindcss/cli -i resources/css/halogen/theme.css -o public/build/halogen/theme.css --minify
```

The panel loads the compiled file in place of Halogen's stylesheet, using the :rust[`theme`]:go[`Theme`]:php[`theme`] method. :rust[The command has already added this line:]:go[Add this line to your panel:]:php[Add this line to your panel:]

::include[../../rust/examples/shop/docs/extending/src/themes.rs#extending/themes/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/themes/compiled/panel.go#extending/themes/4]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Themes/Compiled/AdminPanelProvider.php#extending/themes/4]{meta='title="app/Providers/AdminPanelProvider.php"'}

Compile it again after you update Halogen or use a new class in a component. :rust[If the file is missing, the application doesn't start.]:go[If the file is missing, the application doesn't start.]:php[If the file is missing, the panel shows an error while `APP_DEBUG` is on.]

You may still install themes on top of your stylesheet. If a theme also has an npm package, you may import its CSS after Halogen's instead. In that case, leave it out of the panel.

## Changing the look with CSS [#style]

Halogen's colors, corners and spacing are CSS variables, called [design tokens](design-tokens.md). When you change one, every part that uses it follows. This rule makes all corners rounder:

```css {title="resources/css/halogen/theme.css"}
:root {
    --radius: 0.75rem;
}
```

Use `:root` for light mode and `.dark` for dark mode. To change one part of the panel, select it by its `data-halogen-*` attribute. Here, a card's border takes the main color while the pointer is over it, and corners are smaller in a compact panel:

```css {title="resources/css/halogen/theme.css"}
[data-halogen-card]:hover {
    border-color: var(--primary);
}

[data-halogen-density='compact'] {
    --radius: 0.375rem;
}
```

These attributes are called [CSS hooks](design-tokens.md#css-hooks), and they keep their names between releases. Don't select Halogen's class names or the structure of its HTML, because both may change in any release.

Write colors as tokens, such as `var(--primary)`, and not as fixed values. Your rule then works in dark mode and follows the colors of the panel.

## Writing a theme to share [#write-a-theme-crate]

You may also put your CSS in a package, so that other applications can install it. :rust[This command creates a repository under `packages/`:]:go[This command creates a repository under `packages/`:]:php[This command creates a repository under `packages/`:]

:::rust
```shell
laravel make:halogen-theme Soft --crate --vendor acme --repository https://github.com/acme/acme-halogen-soft-theme
```
:::

:::go
```shell
laravel make:halogen-theme Soft --module --vendor acme --repository https://github.com/acme/acme-halogen-soft-theme
```
:::

:::php
```shell
php artisan make:halogen-theme Soft --package --vendor acme --repository https://github.com/acme/acme-halogen-soft-theme
```
:::

:::rust
Use your own name and address in place of `acme`. Write the CSS in `ui/src/theme.css`, then run `npm run build` in `ui/`. The build copies the stylesheet and its fonts into `rust/dist/`, which the crate embeds.

The crate has a type that implements `Theme`:
:::

:::go
Use your own name and address in place of `acme`. Write the CSS in `ui/src/theme.css`, then run `npm run build` in `ui/`. The build copies the stylesheet and its fonts into `go/dist/`, which the module embeds.

The module has a function that returns a `*halogen.Theme`:
:::

:::php
Use your own name and address in place of `acme`. Write the CSS in `ui/src/theme.css`, then run `npm run build` in `ui/`. The build copies the stylesheet and its fonts into `php/dist/`, which the package ships.

The package has a class whose `make` method returns a `Theme`:
:::

::include[../../rust/examples/shop/docs/extending/src/themes.rs#extending/themes/7]{meta='title="rust/src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/themes/softtheme/theme.go#extending/themes/7]{meta='title="go/theme.go"'}

::include[../../php/examples/shop/docs/themes/soft/src/SoftTheme.php#extending/themes/7]{meta='title="php/src/SoftTheme.php"'}

:::rust
- `ID` names the theme. The panel serves its files at `/vendor/<id>/`.
- `CONTRACT` is the version of the [theme contract](#following-the-theme-contract) that your CSS follows.
- `ASSETS` holds the files. `FILES` is `laravel::embed!("dist")` in your crate.
- `DENSITY` and `colors` are optional. A panel that sets its own wins over both.
:::

:::go
`halogen.NewTheme` takes three values:

- The ID names the theme. The panel serves its files at `/vendor/<id>/`.
- The number is the version of the [theme contract](#following-the-theme-contract) that your CSS follows.
- The files are those of `dist`, with `theme.css` at the root.

The `Density` and `Colors` methods are optional. A panel that sets its own wins over both.
:::

:::php
`Theme::make` takes three values:

- The ID names the theme. The panel serves its files at `/vendor/<id>/`.
- `contract` is the version of the [theme contract](#following-the-theme-contract) that your CSS follows.
- `directory` holds the files, with `theme.css` at the root. Anyone may read its stylesheets, scripts, fonts and images, so keep other files out of it.

The `density` and `colors` methods are optional. A panel that sets its own wins over both.
:::

### Following the theme contract

The [theme contract](https://github.com/halogenhq/halogen/blob/main/packages/core/css/theme-contract.json) lists the tokens and hooks that a shared theme may use. The current version is 3. Write the number itself :rust[in `CONTRACT`]:go[in `NewTheme`]:php[in `Theme::make`], because it says what you tested your CSS against.

:rust[The panel checks the theme when the application starts. It refuses to start if:]:go[The panel checks the theme when the application starts. It refuses to start if:]:php[The panel refuses a theme if:]

- the contract version isn't the one that your release of Halogen supports,
- the ID is `halogen` or starts with `halogen-`, or an [asset module](custom-components.md#registering-the-component) already uses it,
- `theme.css` is missing, or it loads a font, an image or another stylesheet that isn't in the package.

Write the address of each file relative to the stylesheet, such as `fonts/inter.woff2`. :rust[An address that leaves the package, such as `../../logo.svg`, stops the application from starting. So does]:go[An address that leaves the package, such as `../../logo.svg`, stops the application from starting. So does]:php[An address that leaves the package, such as `../../logo.svg`, is an error. So is] one that starts with `/`, because the application's public directory isn't part of your theme.

:::rust
A file from another site must be allowed by the panel's [content security policy](../production/security.md#csp). The same is true for a font that you write into the CSS as a `data:` address.
:::

:::go
A file from another site must be allowed by the panel's [content security policy](../production/security.md#csp). The same is true for a font that you write into the CSS as a `data:` address.
:::

:::php
A file from another site is an error too, and so is a font that you write into the CSS as a `data:` address. The panel's security policy blocks both.

The version and the ID are always checked. The files are checked while `APP_DEBUG` is on, and in the test below.
:::

### Testing the theme

The :rust[`assert_theme_conforms`]:go[`halogentest.AssertThemeConforms`]:php[`assertThemeConforms`] test checks your CSS against the contract:

::include[../../rust/examples/shop/docs/extending/tests/samples/themes.rs#extending/themes/9]{meta='title="rust/tests/theme.rs"'}

::include[../../go/examples/shop/docs/extending/themes/softtheme/theme_test.go#extending/themes/9]{meta='title="go/theme_test.go"'}

::include[../../php/examples/shop/tests/Samples/SoftThemeTest.php#extending/themes/9]{meta='title="php/tests/SoftThemeTest.php"'}

Your CSS may only set the tokens of the contract. It may only select `:root`, `.dark` and the CSS hooks, so the test fails on a class name or an element.

The test also measures the contrast of each pair of colors in [Halogen's list](https://github.com/halogenhq/halogen/blob/main/packages/core/css/contrast.json). It does so in light and dark mode, and in both densities. Text needs a contrast of 4.5 to 1. Borders of controls, focus rings and charts need 3 to 1. If you use two colors together that aren't in the list, check them yourself.

The repository also has Stylelint, which finds colors that you wrote outside a token.

### Releasing the theme

The :rust[crate]:go[Go module]:php[Composer package] and the npm package have the same CSS, so release them together with one version. The repository has a workflow that does this when you push a tag such as `v0.1.0`. It stops if the version in `ui/package.json` is different.

You must publish the first npm version by hand, because npm only trusts the workflow of a package that exists. [Publishing a plugin](../plugins/publish-a-plugin.md#releasing-the-plugin) explains the rest, which is the same for a theme.

## Available methods

These methods belong to the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Installed theme | `theme_preset` | `ThemePreset` | `themePreset` | Add a theme on top of the panel's stylesheet. |
| Your own stylesheet | `theme` | `Theme` | `theme` | Load a compiled file in place of Halogen's stylesheet. |

These belong to a theme that you share:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Theme | `Theme`, with `ID`, `CONTRACT` and `ASSETS` | `NewTheme` | `Theme::make` | Name the theme, its contract version and its files. |
| Spacing | `DENSITY` | `Density` | `density` | Set the density of panels that don't choose one. |
| Colors | `colors` | `Colors` | `colors` | Set the colors that the panel doesn't change. |
| Test | `assert_theme_conforms` | `halogentest.AssertThemeConforms` | `assertThemeConforms` | Check the CSS and its contrast. |
