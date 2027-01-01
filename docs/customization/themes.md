---
title: Themes
description: Restyle a panel with a CSS file of your own, install a theme that someone shared, or write one that any panel can use.
---

## Introduction

A theme is a stylesheet that changes how a panel looks, such as its corners, its spacing or the background of its cards. The pages keep working the same way.

If you only want your own color, font or logo, set it on the panel instead, as shown in [Appearance](../panels/appearance.md). To change more than that, choose one of these:

- To write your own CSS, [add a CSS file](#adding-a-css-file) to your application. It needs no Node and no build.
- To use a theme that someone shared, [install it](#installing-a-theme).
- To use Tailwind classes in your own components, [compile a stylesheet](#compiling-your-own-stylesheet).
- To use the same look in several applications, [write a theme to share](#write-a-theme-crate).

## Adding a CSS file

You may keep your company's look in one folder of `public/`, such as `public/brand/`. Put a CSS file there, with the fonts and images that it uses beside it:

```css {title="public/brand/theme.css"}
@font-face {
    font-family: 'Lexend';
    src: url('lexend.woff2') format('woff2');
    font-weight: 100 900;
    font-display: swap;
}

:root {
    --font-sans: 'Lexend', sans-serif;
    --radius: 0.75rem;
    --card: #fffdf7;
}

.dark {
    --card: #1d1b16;
}
```

`@font-face` loads the font file. `100 900` is the range of weights in a variable font. If your font has one file for each weight, write one `@font-face` for each, with a single number.

The other rules set the font, the corners and the background of cards. [Changing the look with CSS](#style) covers what else you may write.

Then add the file to the panel using the :rust[`stylesheet`]:go[`Stylesheet`]:php[`stylesheet`] method:

::include[../../rust/examples/shop/docs/extending/src/themes.rs#extending/themes/own]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/themes/own/panel.go#extending/themes/own]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Themes/Own/AdminPanelProvider.php#extending/themes/own]{meta='title="app/Providers/AdminPanelProvider.php"'}

The path starts at `public/`. The file loads after Halogen's own CSS, so your rules win.

Set the main color with the :rust[`colors`]:go[`Colors`]:php[`colors`] method instead of in this file. Halogen then makes its lighter and darker shades and keeps text easy to read. The colors and [fonts](../panels/appearance.md#changing-the-fonts) that you set with methods win over the file.

:rust[If the file is missing, the application doesn't start.]:go[If the file is missing, the application doesn't start.]:php[If the file is missing, the panel shows an error while `APP_DEBUG` is on.]

## Installing a theme

A shared theme is a :rust[crate]:go[Go module]:php[Composer package]. Add it to your dependencies, then add it to the panel using the :rust[`theme_preset`]:go[`ThemePreset`]:php[`themePreset`] method:

::include[../../rust/examples/shop/docs/extending/src/themes.rs#extending/themes/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/themes/layered/panel.go#extending/themes/2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Themes/Installed/AdminPanelProvider.php#extending/themes/2]{meta='title="app/Providers/AdminPanelProvider.php"'}

A theme may set colors and a [density](../panels/appearance.md#changing-the-spacing). Your panel's own colors and density win over those of the theme, so the primary color above is always blue.

You may add several themes. They load in the order that you list them, so when two themes change the same thing, the last one wins. :rust[A theme that you add twice loads once. If two different themes have the same ID, the application doesn't start.]:go[If two themes have the same ID, the panel keeps the first.]:php[A theme that you add twice loads once. Two different themes with the same ID are an error.]

## Compiling your own stylesheet

Halogen's stylesheet only contains the Tailwind classes that Halogen's components use. To use other classes in your [custom components](custom-components.md), compile a stylesheet that includes them. :rust[This command creates the file and loads it in your panel:]:go[This command creates the file:]:php[This command creates the file:]

:::rust
```shell
laravel make:halogen-theme
```
:::

:::go
```shell
laravel make:halogen-theme
```
:::

:::php
```shell
php artisan make:halogen-theme
```
:::

It also adds two scripts to your `package.json`, and prints an `npm install` line with the packages that you still need.

The file imports Halogen's stylesheet. Its `@source` lines tell Tailwind where your components are:

```css {title="resources/css/halogen/theme.css"}
@import '@halogenhq/{renderer}/app.css';

@source '../../js/halogen';
@source '../../../public/halogen';
```

Keep the import first, and write your own CSS at the end of the file.

Compile it using the first script:

```shell
npm run build:halogen-theme
```

While you work on the CSS, run `npm run watch:halogen-theme` instead. It compiles the file again after each change.

The :rust[`theme`]:go[`Theme`]:php[`theme`] method loads the compiled file in place of Halogen's stylesheet. :rust[The command has already added it to your panel:]:go[Add it to your panel:]:php[Add it to your panel:]

::include[../../rust/examples/shop/docs/extending/src/themes.rs#extending/themes/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/themes/compiled/panel.go#extending/themes/4]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Themes/Compiled/AdminPanelProvider.php#extending/themes/4]{meta='title="app/Providers/AdminPanelProvider.php"'}

Compile the file again after you update Halogen, or when a component uses a class for the first time. Laravel's own `npm run build` compiles it too, as shown in [Deployment](../production/deployment.md#building-the-application). :rust[If the compiled file is missing, the application doesn't start.]:go[If the compiled file is missing, the application doesn't start.]:php[If the compiled file is missing, the panel shows an error while `APP_DEBUG` is on.]

You may still add shared themes on top of this stylesheet with :rust[`theme_preset`]:go[`ThemePreset`]:php[`themePreset`]. If a theme also has an npm package, you may import its CSS after Halogen's instead. Then don't add it to the panel too.

## Changing the look with CSS [#style]

These rules work the same in a CSS file, in a stylesheet that you compile and in a theme that you share.

Halogen keeps its colors, corners and spacing in CSS variables, called [design tokens](design-tokens.md). When you change a token, every part that uses it changes too. This rule makes all corners rounder:

```css {title="public/brand/theme.css"}
:root {
    --radius: 0.75rem;
}
```

Put the values of light mode under `:root` and those of dark mode under `.dark`.

To change a single part of the panel, select its `data-halogen-*` attribute. These rules give a card a border in the primary color while the pointer is over it, and make the corners smaller in a compact panel:

```css {title="public/brand/theme.css"}
[data-halogen-card]:hover {
    border-color: var(--primary);
}

[data-halogen-layout][data-halogen-density='compact'] {
    --radius: 0.375rem;
}
```

Keep both attributes in the second rule. A table has a density of its own, which is compact by default, so `data-halogen-density` alone also selects the tables of a comfortable panel. On the login page and the other pages for guests, `data-halogen-auth-page` takes the place of `data-halogen-layout`.

These attributes are called [CSS hooks](design-tokens.md#css-hooks), and they keep their names between releases. Halogen's class names and the structure of its HTML may change in any release, so don't select them.

Use a token for each color, such as `var(--primary)`, instead of a fixed value. Your rule then works in dark mode and follows the panel's colors.

### Adding a picture to the login page

You may put a picture behind the card of the login page. The `data-halogen-auth-page` attribute is on the whole page around the card:

```css {title="public/brand/theme.css"}
@media (min-width: 40rem) {
    [data-halogen-auth-page] {
        background: url('workshop.jpg') center / cover;
        color: white;
    }

    [data-halogen-auth-page] [data-halogen-brand-logo='light'] {
        display: none;
    }

    [data-halogen-auth-page] [data-halogen-brand-logo='dark'] {
        display: block;
    }
}
```

The other pages that a guest sees get the picture too, such as those for registration, for a password reset and for a login error. On a phone the card fills the screen, so the rule only applies from 40rem on.

The name or logo of your panel stands above the card, on the picture. `color` changes the name, so choose one that you can read on your picture. The last two rules are for a panel with [a second logo for dark mode](../panels/appearance.md#setting-the-name-and-logo): they show that one in light mode too, as this picture is dark. The text inside the card keeps its own color.

Put the picture beside your CSS file. One from another site also needs an entry in the panel's [content security policy](../production/security.md#csp).

### Making the sidebar dark

The sidebar has [tokens of its own](design-tokens.md#surfaces-and-text), so you may give it a dark color while the pages stay light. This example makes it dark blue in both modes:

```css {title="public/brand/theme.css"}
:root {
    --sidebar: #14213d;
    --sidebar-foreground: #cdd5e4;
    --sidebar-accent: #26365a;
    --sidebar-accent-foreground: #ffffff;
    --sidebar-border: #2f3f63;
    --sidebar-ring: #ffffff;
}

@media (prefers-contrast: more) {
    :root {
        --sidebar-border: var(--sidebar-foreground);
    }
}

[data-halogen-sidebar] {
    --destructive: #f89996;
    --success-text: #71d790;
    --warning-text: #fac463;
    --info-text: #70ccee;
    --primary-text: var(--sidebar-accent-foreground);
    --gray-text: var(--sidebar-foreground);
}

[data-halogen-sidebar] [data-halogen-brand-logo='light'] {
    display: none;
}

[data-halogen-sidebar] [data-halogen-brand-logo='dark'] {
    display: block;
}

[data-halogen-auth-page] {
    --sidebar: var(--background);
}
```

- The `prefers-contrast` rule draws a stronger line for the users who ask their system for more contrast.
- The colors under `data-halogen-sidebar` are for the counts beside the links, and for the [badge of the environment](../panels/appearance.md#mark-the-environment) on a phone. The first four are those of dark mode.
- The two rules for `data-halogen-brand-logo` always show your logo for dark mode in the sidebar. They change nothing if the panel has one logo.
- On a computer, the login page takes its background from `--sidebar`. The last rule keeps it light, so that the name of the panel stays readable.

Use this example in the CSS file of your own panel. The [test for a theme that you share](#testing-the-theme) measures the colors under `:root` and `.dark` alone. It doesn't see those under `data-halogen-sidebar`, so it fails on this sidebar.

If you choose other colors, [check their contrast](design-tokens.md#checking-the-contrast).

### Changing what a page prints

A page prints from the browser without the sidebar, the top bar, the buttons and the filters of a list. A dark panel prints in its light colors. In Chrome, Edge and Firefox, a list repeats the names of its columns on every sheet. It prints the records of the page that the user sees, so choose more rows per page to print more of them.

A part that loads while the user scrolls prints once it has loaded.

Write your own rules under `@media print`. This one leaves out the charts and stats:

```css {title="public/brand/theme.css"}
@media print {
    [data-halogen-widget] {
        display: none;
    }
}
```

To leave out a part of your own component, give it the class `print:hidden`, if you [compile your stylesheet](#compiling-your-own-stylesheet), or a rule of its own under `@media print`.

### Printing one part alone

A component may draw something that goes on paper by itself, such as a sheet of labels. Give that part the class `halogen-prints-alone`. The title of the page, the space around it and everything else stay off the paper:

```html
<div class="halogen-prints-alone">
    <!-- The sheet of labels -->
</div>
```

If several parts have the class, they print one after another. The browser still adds the margins of the sheet. To print up to the edge, write `@page { margin: 0 }` in the stylesheet of your component.

## Writing a theme to share [#write-a-theme-crate]

To use your CSS in several applications, or share it with others, put it in a package. This command creates a repository for it under `packages/`:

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

Replace `acme` and the address with your own. Write your CSS in `ui/src/theme.css`, then run `npm run build` in `ui/`. The build copies the stylesheet and its fonts to :rust[`rust/dist/`, which the crate embeds]:go[`go/dist/`, which the module embeds]:php[`php/dist/`, which the package ships].

:rust[A type in the crate implements `Theme`:]:go[A function in the module returns a `*halogen.Theme`:]:php[A class in the package returns a `Theme` from its `make` method:]

::include[../../rust/examples/shop/docs/extending/src/themes.rs#extending/themes/7]{meta='title="rust/src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/themes/softtheme/theme.go#extending/themes/7]{meta='title="go/theme.go"'}

::include[../../php/examples/shop/docs/themes/soft/src/SoftTheme.php#extending/themes/7]{meta='title="php/src/SoftTheme.php"'}

:::rust
- `ID` names the theme. The panel serves its files at `/vendor/<id>/`.
- `CONTRACT` is the version of the [theme contract](#following-the-theme-contract) that your CSS follows.
- `ASSETS` holds the files. In your crate, `FILES` is `laravel::embed!("dist")`.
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

The [theme contract](https://github.com/halogenhq/halogen/blob/main/packages/core/css/theme-contract.json) lists the tokens and CSS hooks that a shared theme may use. Its current version is 3. Write this number yourself :rust[in `CONTRACT`]:go[in `NewTheme`]:php[in `Theme::make`], since it says which version you tested your CSS against.

:rust[The panel checks the theme when the application starts. The application doesn't start if:]:go[The panel checks the theme when the application starts. The application doesn't start if:]:php[The panel refuses a theme if:]

- your release of Halogen supports another version of the contract,
- the ID is `halogen` or starts with `halogen-`, or an [asset module](custom-components.md#registering-the-component) already uses it,
- `theme.css` is missing, or it loads a font, an image or another stylesheet that isn't in the package.

Write the address of a file relative to the stylesheet, such as `fonts/inter.woff2`. An address can't lead out of the package, as `../../logo.svg` does, or start with `/`.

:::rust
To load a file from another site, or a font that you write into the CSS as a `data:` address, the panel's [content security policy](../production/security.md#csp) must allow it.
:::

:::go
To load a file from another site, or a font that you write into the CSS as a `data:` address, the panel's [content security policy](../production/security.md#csp) must allow it.
:::

:::php
A theme can't load a file from another site, or a font that you write into the CSS as a `data:` address. Put the file in the package instead.

The panel always checks the version and the ID. It checks the files while `APP_DEBUG` is on, and so does the test below.
:::

### Testing the theme

You may check your CSS against the contract using :rust[`assert_theme_conforms`]:go[`halogentest.AssertThemeConforms`]:php[`assertThemeConforms`]:

::include[../../rust/examples/shop/docs/extending/tests/samples/themes.rs#extending/themes/9]{meta='title="rust/tests/theme.rs"'}

::include[../../go/examples/shop/docs/extending/themes/softtheme/theme_test.go#extending/themes/9]{meta='title="go/theme_test.go"'}

::include[../../php/examples/shop/tests/Samples/SoftThemeTest.php#extending/themes/9]{meta='title="php/tests/SoftThemeTest.php"'}

The test fails if your CSS sets a token that isn't in the contract. It also fails if a rule selects anything other than `:root`, `.dark` and the CSS hooks, such as a class name or an element.

The test then measures the contrast of each pair of colors in [Halogen's list](https://github.com/halogenhq/halogen/blob/main/packages/core/css/contrast.json), in light and dark mode and in both densities. Text needs a contrast of 4.5 to 1. The borders of controls, focus rings and charts need 3 to 1. If you use two colors together that aren't in the list, check them yourself.

The repository also runs Stylelint, which reports a fixed color that isn't the value of a token.

### Releasing the theme

The :rust[crate]:go[Go module]:php[Composer package] and the npm package contain the same CSS, so release them together with the same version. The workflow of the repository does this when you push a tag such as `v0.1.0`. It stops if `ui/package.json` has another version.

Publish the first npm version by hand, because npm only trusts a workflow for a package that already exists. The other steps are the same as for [a plugin](../plugins/publish-a-plugin.md#releasing-the-plugin).

## Available methods

These methods belong to the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| CSS file | `stylesheet` | `Stylesheet` | `stylesheet` | Add a CSS file of the application after the panel's stylesheet. |
| Installed theme | `theme_preset` | `ThemePreset` | `themePreset` | Add a theme on top of the panel's stylesheet. |
| Compiled stylesheet | `theme` | `Theme` | `theme` | Load a compiled file in place of Halogen's stylesheet. |

These belong to a theme that you share:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Theme | `Theme`, with `ID`, `CONTRACT` and `ASSETS` | `NewTheme` | `Theme::make` | Name the theme, its contract version and its files. |
| Spacing | `DENSITY` | `Density` | `density` | Set the density of panels that don't choose one. |
| Colors | `colors` | `Colors` | `colors` | Set the colors that the panel doesn't change. |
| Test | `assert_theme_conforms` | `halogentest.AssertThemeConforms` | `assertThemeConforms` | Check the CSS and its contrast. |
