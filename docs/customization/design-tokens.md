---
title: Design Tokens & CSS
description: Find the CSS variable that sets a color, a size or a space, and the attribute that selects each part of the panel.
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

Always set a color for both modes. A color that you only set under `:root` also applies in dark mode, because your rule comes after Halogen's. Sizes such as `--radius` are the same in both modes, so set them once.

Some tokens change with the [density](#density) or the width of the window. If you change one of those, set it again at each place where it differs.

## Colors

[tokens.css](https://github.com/halogenhq/halogen/blob/main/packages/core/css/tokens.css) has the value of every color in both modes.

| Tokens | Color |
|---|---|
| `--background`, `--inset`, `--card`, `--popover` | The page, a shaded area in it, a card and an open menu |
| `--sidebar` | The sidebar, with `--sidebar-accent` for the item under the pointer |
| `--accent` | A button or a menu item under the pointer |
| `--row-hover` | A table row under the pointer |
| `--overlay` | The shade over the page behind a dialog |
| `--foreground`, `--muted-foreground` | Text, and less important text |
| `--border`, `--border-strong` | Lines between parts of the page. `--border` is also the edge of a button and of a field that can't change. |
| `--input`, `--ring` | The edge of a field, and the ring around the focused control |
| `--chart-1` to `--chart-5` | The series of a chart |

A surface with its own text color has a second token that ends in `-foreground`, such as `--card-foreground`. Use the two together, so that the text stays easy to read.

Colors with a meaning come in groups. They are `--primary`, `--success`, `--warning`, `--danger`, `--info` and `--gray`, and each has five tokens:

| Token | Use |
|---|---|
| `--success` | The background of a solid button or badge |
| `--success-foreground` | Text on that background |
| `--success-hover` | The background under the pointer |
| `--success-subtle` | A pale background |
| `--success-text` | Colored text, on the page or on the pale background |

If you [added a color](../panels/appearance.md#adding-a-color) to the panel, it has the same five tokens with `custom-` in front. The color `teal` gives you `--custom-teal` and `--custom-teal-text`. A theme that you share can't use these, because another panel may not have the color.

Your component may also receive a color's name from the server, such as `success`. The `colorClass` function of `@halogenhq/core` returns the Tailwind classes that draw it. This column receives the color in its props:

::include[../../packages/{renderer}/samples/customization/design-tokens/halogen/components/stock-badge.{ext}]{meta='title="resources/js/halogen/components/stock-badge.{ext}"'}

The second value says how the color is used, such as `solid`, `subtle` or `text`. These classes read variables that start with `--tone`. Halogen sets them for each element, so don't use them in a theme that you share.

After you change a color, check its contrast in both modes. Text needs at least 4.5 to 1. Edges of fields, focus rings and charts need 3 to 1. Halogen's [own list](https://github.com/halogenhq/halogen/blob/main/packages/core/css/contrast.json) :rust[names the pairs to check, and [the theme test](themes.md#testing-the-theme) measures them for you]:go[names the pairs to check, and [the theme test](themes.md#testing-the-theme) measures them for you]:php[names the pairs to check].

## Density

These tokens change when the panel is comfortable or compact:

| Token | Size of | Comfortable | Compact |
|---|---|---|---|
| `--control-h-sm` | Small buttons and fields | 1.75rem | 1.5rem |
| `--control-h` | Buttons and fields | 2rem | 1.75rem |
| `--control-h-lg` | Large buttons and fields | 2.25rem | 2rem |
| `--nav-item-h` | A link in the sidebar | 2rem | 1.75rem |
| `--row-h` | A table row | 3rem | 2.5rem |
| `--section-padding` | The space inside a section | 1.5rem | 1rem |
| `--field-gap-y` | The space between two rows of fields | 1.5rem | 1rem |

To change one of them for a single density, use its attribute:

```css {title="resources/css/halogen/theme.css"}
[data-halogen-density='compact'] {
    --section-padding: 0.875rem;
}
```

The closest `data-halogen-density` attribute decides. You may use it on an element of your own, to give one area another density than the page:

```html
<div data-halogen-density="comfortable">…</div>
```

On a device whose main pointer is a finger, such as a phone, controls are 2.75rem high and rows are 3.25rem, whatever the density. If you change a height, put it in `@media (pointer: fine)` to keep them easy to press.

Two more tokens grow to 2.75rem on such a device. `--hit` is the area around a small control that reacts to a press, and is 1.5rem with a mouse. `--section-links-height` is the height of the bar that links to the sections of a long form.

An iPhone zooms the page when its user presses a field whose text is smaller than 1rem. The panel therefore sets `--text-xs` and `--text-sm` to 1rem inside every field of such a device. If your component or plugin has its own field, take its size from them:

```css {title="ui/plugin.css"}
.stock-alerts input {
    font-size: var(--text-sm, 0.875rem);
}
```

## Sizes and spaces

| Tokens | Set |
|---|---|
| `--radius` | The corners. Smaller and larger corners are computed from it. |
| `--page-padding` | The space around the page. It grows from 1rem to 2rem with the window. |
| `--region-gap`, `--section-gap`, `--field-gap-x` | The space between areas, sections and fields side by side |
| `--content-width`, `--aside-width` | The widest that a page may be, and the column at its side |
| `--form-width` | The widest that a form's sections may be, unless they sit side by side |
| `--sidebar-width-open`, `--sidebar-width-rail` | The sidebar when open and collapsed |
| `--topbar-height` | The bar at the top |
| `--column-min` | The narrowest that a column of a form may be |
| `--field-width-number`, `--field-width-money`, `--field-width-code`, `--field-width-time`, `--field-width-date-time` | Fields whose value has a known length |
| `--field-width-select` | The widest that a select without a search may be |

The panel also has methods for the [width of pages and the sidebar](../panels/appearance.md#layout), which need no CSS.

## Text, shadows and motion

| Tokens | Set |
|---|---|
| `--font-sans`, `--font-mono`, `--font-serif` | The fonts of text, code and serif text |
| `--elevation-xs` to `--elevation-lg` | The shadows of cards, menus and dialogs |
| `--duration-fast` | How long a change of color takes: 100 ms |
| `--control-transition` | What fades when the pointer moves over a control |
| `--layer-raised`, `--layer-sticky`, `--layer-shell`, `--layer-overlay`, `--layer-toast` | Which part is on top of another, from the lowest to the highest |

When the user's system asks for less motion, menus and dialogs only fade, and nothing slides or spins. If you animate something yourself, follow the same setting.

Your components may also use the text sizes of the panel as Tailwind classes. They are `text-count`, `text-small`, `text-label`, `text-section-title`, `text-page-title` and `text-stat`.

## CSS hooks [#css-hooks]

A CSS hook selects a part of the panel. Some hooks have a value, such as the name of a field. If the part has a state, it is in a second attribute on the same element, `data-halogen-state`. This rule marks each text input that has an error:

```css {title="resources/css/halogen/theme.css"}
[data-halogen-field='TextInput'][data-halogen-state='invalid'] {
    border-inline-start: 2px solid var(--danger);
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
| `data-halogen-card` | A card around fields, entries, a widget, a stat or a page for guests | | |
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
| `data-halogen-stat` | One stat | | |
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

Halogen draws a chart as an image, so CSS can't reach most of it. The labels of the category axis are the exception. They follow the color, the font and the visibility that you give their hook:

```css {title="resources/css/halogen/theme.css"}
[data-halogen-chart-labels] {
    color: var(--foreground);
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

With the first two, `bg-card` is the background of a card and `text-muted-foreground` is the color of less important text. Both follow the panel's colors and dark mode.
