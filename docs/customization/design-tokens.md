---
title: Design Tokens & CSS
description: Find the CSS variable that sets a color, a corner or a space, and the attribute that selects each part of the panel.
type: reference
related:
  - customization/themes
  - customization/custom-components
  - panels/appearance
  - shared/renderer-contract
---

## Introduction

A design token is a CSS variable that many parts of the panel share. For example, every card, button and field takes its corners from `--radius`. When you change that one value, they all follow:

```css {title="resources/css/halogen/theme.css"}
:root {
    --radius: 0.75rem;
}
```

A CSS hook is an attribute on one part of the panel, such as `data-halogen-card`. You may use it to style that part alone.

This page lists both. You write them in a [theme](themes.md), and you may use the tokens in your [own components](custom-components.md) too. If you only want another color or font, set it [on the panel](../panels/appearance.md) without CSS.

The tokens have the names that [shadcn/ui](https://ui.shadcn.com/docs/theming) uses, so a palette made for it fits a panel. Halogen adds a few of its own, such as `--success` and `--warning`.

## Changing a token

Write your values after Halogen's stylesheet, so that they win. Use `:root` for light mode and `.dark` for dark mode:

```css {title="resources/css/halogen/theme.css"}
:root {
    --card: #fffdf7;
}

.dark {
    --card: #1d1b16;
}
```

Always set a color for both modes. A color that you only set under `:root` also applies in dark mode, because your rule comes after Halogen's. The corners and the fonts are the same in both modes, so set them once.

## Surfaces and text

Each of these is the background of a part of the panel. The second token is the color of the text on it. Use the two together, so that the text stays easy to read:

| Background | Text | Part |
|---|---|---|
| `--background` | `--foreground` | The page |
| `--card` | `--card-foreground` | A card, such as a list or a section of a form |
| `--popover` | `--popover-foreground` | An open menu or a dialog |
| `--muted` | `--muted-foreground` | A shaded area, such as the row of column names |
| `--accent` | `--accent-foreground` | A menu item under the pointer |
| `--secondary` | `--secondary-foreground` | A gray button or badge |

`--muted-foreground` is also the color of less important text on the page and on a card, such as a description.

The sidebar has colors of its own:

| Token | Use |
|---|---|
| `--sidebar`, `--sidebar-foreground` | The sidebar and its text |
| `--sidebar-accent`, `--sidebar-accent-foreground` | The link of the current page, and a link under the pointer |
| `--sidebar-primary`, `--sidebar-primary-foreground` | A solid mark, for a component that you put in the sidebar |
| `--sidebar-border`, `--sidebar-ring` | Its lines, and the ring around its focused link |

[tokens.css](https://github.com/halogenhq/halogen/blob/main/packages/core/css/tokens.css) has the value of every color in both modes.

## Lines and focus

| Token | Draws |
|---|---|
| `--border` | The lines between parts of the page, and the edge of a card or a button |
| `--input` | The edge of a field |
| `--control` | The edge of a checkbox, a radio or a switch that is off |
| `--ring` | The ring around the focused control |

Why does `--control` exist? A field has a label and text that show where it is, so its edge may be soft. An empty checkbox has only its edge, so that edge must be easy to see.

Some users ask their system for more contrast. For them, `--border`, `--input` and `--sidebar-border` take the color of `--control`. If your theme sets one of the three, repeat the rule after it:

```css {title="resources/css/halogen/theme.css"}
:root {
    --input: #d6cfbf;
}

.dark {
    --input: #575042;
}

@media (prefers-contrast: more) {
    :root,
    .dark {
        --input: var(--control);
    }
}
```

## Colors with a meaning [#colors]

An action, a badge or a toast has a color that says something, such as `success`. Each color has up to three tokens:

| Color | Background | Text on it | Colored text |
|---|---|---|---|
| `primary` | `--primary` | `--primary-foreground` | `--primary-text` |
| `success` | `--success` | `--success-foreground` | `--success-text` |
| `warning` | `--warning` | `--warning-foreground` | `--warning-text` |
| `info` | `--info` | `--info-foreground` | `--info-text` |
| `gray` | `--gray` | `--gray-foreground` | `--gray-text` |
| `danger` | `--destructive` | `--background` | `--destructive` |

The third token is for text on the page or on a card. It is often darker than the background color, which is made for a solid button. Yellow is a good example: a yellow button is easy to see, but yellow text on white isn't.

Halogen mixes the pale background of a badge from the first token, so you don't set it.

If you [added a color](../panels/appearance.md#adding-a-color) to the panel, it has the same three tokens with `custom-` in front. The color `teal` gives you `--custom-teal`, `--custom-teal-foreground` and `--custom-teal-text`. A theme that you share can't use these, because another panel may not have the color.

### Coloring your own component

Your component may receive a color's name from the server, such as `success`. The `colorClass` function of `@halogenhq/core` returns the Tailwind classes that draw it. This column receives the color in its props:

::include[../../packages/{renderer}/samples/customization/design-tokens/halogen/components/stock-badge.{ext}]{meta='title="resources/js/halogen/components/stock-badge.{ext}"'}

The second value says how the color is used:

| Value | Draws |
|---|---|
| `text` | Text or an icon in the color |
| `solidText` | A mark in the background color, such as an icon on a switch |
| `subtle` | A pale background with colored text, as a badge |
| `tint` | The pale background alone, as a row of a table |
| `surface` | A pale background with an edge and colored text, as a callout |
| `solid` | A filled button |
| `outline` | A button with a colored edge |
| `pressed` | A toggle button while it is on |
| `checked`, `unchecked` | The track of a switch while it is on or off |
| `chart` | A line or a bar of a chart. It returns a CSS color instead of classes. |

These classes read variables that start with `--tone`. Halogen sets them for each element, so don't use them in a theme that you share.

## Charts

`--chart-1` to `--chart-5` are the series of a chart, in order. A sixth series starts again with the first color. A chart whose series has a [color of its own](../widgets/charts.md) uses that color instead.

Choose five colors that a person who is color-blind can tell apart, and check them on `--card` in both modes.

## Checking the contrast

After you change a color, check its contrast in both modes. Text needs at least 4.5 to 1. Focus rings, charts and the edge of an empty checkbox need 3 to 1. Halogen's [own list](https://github.com/halogenhq/halogen/blob/main/packages/core/css/contrast.json) :rust[names the pairs to check, and [the theme test](themes.md#testing-the-theme) measures them for you]:go[names the pairs to check, and [the theme test](themes.md#testing-the-theme) measures them for you]:php[names the pairs to check].

## Corners, fonts and the top bar

| Token | Sets | Default |
|---|---|---|
| `--radius` | The corners. Smaller and larger corners are computed from it. | `0.625rem` |
| `--font-sans` | The font of text | Inter |
| `--font-mono` | The font of code | JetBrains Mono |
| `--font-serif` | The font of serif text | The system's |
| `--header-height` | The height of the bar at the top | `3.5rem` |

The panel also has methods for the [fonts](../panels/appearance.md#changing-the-fonts) and for the [width of pages and the sidebar](../panels/appearance.md#layout), which need no CSS.

## Density

Every height, gap and padding of the panel is a multiple of one token, `--spacing`. A button is 8 times that size, for example. When you change it, the whole panel gets tighter or looser at once.

The [density of the panel](../panels/appearance.md#changing-the-spacing) sets it:

| Density | `--spacing` | A button |
|---|---|---|
| Comfortable | `0.25rem` | 2rem high |
| Compact | `0.21875rem` | 1.75rem high |

To change it for a single density, use its attribute:

```css {title="resources/css/halogen/theme.css"}
@media (pointer: fine) {
    [data-halogen-density='compact'] {
        --spacing: 0.2rem;
    }
}
```

On a device whose main pointer is a finger, such as a phone, a compact panel keeps the comfortable size. Buttons and fields are 2.75rem high there. The `@media` rule above leaves that as it is, so that controls stay easy to press.

The closest `data-halogen-density` attribute decides. You may use it on an element of your own, to give one area another density than the page:

```html
<div data-halogen-density="comfortable">…</div>
```

### Fields on a phone

An iPhone zooms the page when its user presses a field whose text is smaller than 1rem. The panel therefore shows the text of every field at 1rem or more on such a device. This works for the fields of your components and plugins too, as long as you size them with the Tailwind classes `text-xs` and `text-sm`, or with their variables:

```css {title="ui/plugin.css"}
.stock-alerts input {
    font-size: var(--text-sm, 0.875rem);
}
```

## Motion

When the user's system asks for less motion, menus and dialogs only fade, and nothing slides or spins. If you animate something yourself, follow the same setting.

## CSS hooks [#css-hooks]

A CSS hook selects a part of the panel. Some hooks have a value, such as the name of a field. If the part has a state, it is in a second attribute on the same element, `data-halogen-state`. This rule marks each text input that has an error:

```css {title="resources/css/halogen/theme.css"}
[data-halogen-field='TextInput'][data-halogen-state='invalid'] {
    border-inline-start: 2px solid var(--destructive);
}
```

Select only these attributes. Halogen's class names and the structure of its HTML may change in any release.

### The page around the content

| Attribute | Part | Value | States |
|---|---|---|---|
| `data-halogen-shell` | The empty page that shows while the panel loads | `app` or `auth` | |
| `data-halogen-layout` | Everything around the page | | |
| `data-halogen-density` | An area with its own density | `comfortable` or `compact` | |
| `data-halogen-sidebar` | The sidebar | | `expanded`, `collapsed` |
| `data-halogen-topbar` | The bar at the top | | |
| `data-halogen-environment` | The mark of the environment | `line` or `badge` | |
| `data-halogen-navigation` | The links in the sidebar or the top bar | | |
| `data-halogen-navigation-group` | A group of links | | `expanded`, `collapsed` in the sidebar |
| `data-halogen-navigation-item` | One link | | `active`, `inactive` |
| `data-halogen-sub-navigation` | The links of a record or a cluster | `start`, `end` or `top` | |
| `data-halogen-user-menu` | The button that opens the user menu | | `open`, `closed` |
| `data-halogen-breadcrumbs` | The breadcrumbs | | |
| `data-halogen-page-header` | The heading of a page and its buttons | | |
| `data-halogen-auth-card` | The card of the login page and other pages for guests | | |

### Content

| Attribute | Part | Value | States |
|---|---|---|---|
| `data-halogen-section` | A section of a form, an infolist or a dialog | | `expanded`, `collapsed` |
| `data-halogen-card` | A card around fields, entries, a widget, a row of stats or a page for guests | | |
| `data-halogen-tabs` | A row of tabs | | |
| `data-halogen-tab` | One tab | Its name | `active`, `inactive` |
| `data-halogen-form` | The grid of a form | | |
| `data-halogen-field` | A field with its label, help and error | The component, such as `TextInput` | `valid`, `invalid` |
| `data-halogen-table` | A table with its search field and pages | | |
| `data-halogen-table-header` | The row of column names | | |
| `data-halogen-table-row` | The row of a record | | `selected`, `unselected` |
| `data-halogen-table-cell` | A cell of that row | The name of the column. Empty for checkboxes and buttons. | |
| `data-halogen-empty-state` | The message of a list without records or a widget without values | | |
| `data-halogen-widget` | A widget with its heading | Its name | |
| `data-halogen-stat` | One stat of the row | | |
| `data-halogen-chart-labels` | The names or dates under a chart | | |

### Buttons and messages

| Attribute | Part | Value | States |
|---|---|---|---|
| `data-halogen-button` | A button | `solid`, `outline`, `link`, `icon` or `badge` | |
| `data-halogen-badge` | A badge, or the count of a tab | | |
| `data-halogen-color` | The color of a button, badge, toast or environment line, on the same element | `primary`, `gray`, `success`, `warning`, `danger`, `info` or `custom:<name>` | |
| `data-halogen-modal` | A dialog | | |
| `data-halogen-sheet` | A panel that slides in from the side | | |
| `data-halogen-toast` | A short message after an action | `success`, `warning`, `danger` or `info` | |

### Changing the labels of a chart

The labels of the category axis have a hook of their own. They are SVG text, so you set their color with `fill`:

```css {title="resources/css/halogen/theme.css"}
[data-halogen-chart-labels] {
    fill: var(--foreground);
    font-weight: 500;
}
```

## Using the tokens in your own files

If you compile a stylesheet, you may import a part of Halogen's CSS:

| File | Holds |
|---|---|
| `app.css`, from the npm package of your renderer | The whole stylesheet of the panel. A [theme](themes.md#compiling-your-own-stylesheet) starts with it. |
| `@halogenhq/core/plugin.css` | The Tailwind classes that read the tokens, and nothing else. Use it for the [stylesheet of a plugin](../plugins/build-a-plugin.md#styling-the-plugin). |
| `@halogenhq/core/preset.css` | The mapping of the tokens to Tailwind, for another renderer. |
| `@halogenhq/core/tokens.css` | The values of the tokens, for another renderer. Import it after the preset. |
| `@halogenhq/core/fonts.css` | The fonts. |

With the first two, `bg-card` is the background of a card and `text-muted-foreground` is the color of less important text. Every color token has such classes. For example, `border-control` draws an edge in `--control`, and `p-4` is four times `--spacing`. They follow the panel's colors, density and dark mode.
