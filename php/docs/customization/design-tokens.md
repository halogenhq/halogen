# Design Tokens & CSS

Find the CSS variable that sets a color, a corner or a space, and the attribute that selects each part of the panel.

## Introduction

A design token is a CSS variable that many parts of the panel share. For example, cards, buttons and fields all take their corners from `--radius`. Change this one value, and they all change:

```css {title="public/brand/theme.css"}
:root {
    --radius: 0.75rem;
}
```

A CSS hook is an attribute on one part of the panel, such as `data-halogen-card`. Use it to style that part alone.

This page lists all of them. You may use both in a [theme](themes.md), and the tokens in your [own components](custom-components.md). To change only a color or a font, use [the methods of the panel](../panels/appearance.md) instead.

The tokens have the same names as those of [shadcn/ui](https://ui.shadcn.com/docs/theming), so a palette made for it changes the panel too. Delete a few of its lines first:

- `--primary`, `--primary-foreground`, `--ring` and `--chart-1`. Set the main color with [the `colors` method](../panels/appearance.md#colors) instead, which also makes the shade for text.
- `--destructive`, unless it's readable as text. Halogen uses it for error messages and for the background of a button.
- `--font-sans`, `--font-mono` and `--font-serif`, unless your application [loads those fonts](../panels/appearance.md#changing-the-fonts).

Halogen adds a few tokens that such a palette doesn't have, such as `--success` and `--warning`. [Check the contrast](#checking-the-contrast) after you paste it, in both modes.

## Changing a token

Write your values in [a CSS file of your application](themes.md#adding-a-css-file). It loads after Halogen's stylesheet, so your values win. Put the values of light mode under `:root` and those of dark mode under `.dark`:

```css {title="public/brand/theme.css"}
:root {
    --card: #fffdf7;
}

.dark {
    --card: #1d1b16;
}
```

Always set a color for both modes. A color that you only set under `:root` also applies in dark mode, because your rule comes after Halogen's. Corners and fonts are the same in both modes, so you set them once.

## Surfaces and text

Each part of the panel has a token for its background and one for the text on it. Use the two together, so that the text stays readable:

| Background | Text | Part |
|---|---|---|
| `--background` | `--foreground` | The page |
| `--card` | `--card-foreground` | A card, such as a list or a section of a form |
| `--popover` | `--popover-foreground` | An open menu or a dialog |
| `--muted` | `--muted-foreground` | A shaded area, such as the row of column names |
| `--accent` | `--accent-foreground` | A menu item under the pointer |
| `--secondary` | `--secondary-foreground` | A gray button or badge |

`--muted-foreground` is also the color of less important text on the page or on a card, such as a description.

The sidebar has its own colors:

| Token | Use |
|---|---|
| `--sidebar`, `--sidebar-foreground` | The sidebar and its text |
| `--sidebar-accent`, `--sidebar-accent-foreground` | The link of the current page, and a link under the pointer |
| `--sidebar-primary`, `--sidebar-primary-foreground` | A solid mark, for a component that you put in the sidebar |
| `--sidebar-border`, `--sidebar-ring` | Its lines, and the ring around its focused link |

You may read the value of every color, in both modes, in [tokens.css](https://github.com/halogenhq/halogen/blob/main/packages/core/css/tokens.css).

## Lines and focus

| Token | Draws |
|---|---|
| `--border` | The lines between parts of the page, and the edge of a card or a button |
| `--input` | The edge of a field |
| `--control` | The edge of a checkbox, a radio or a switch that is off |
| `--ring` | The ring around the focused control |

`--control` stands out more than `--input`, because an empty checkbox has only its edge to show where it is. A field also has its label and its text, so its edge may be softer.

Some users ask their system for more contrast. For them, `--border`, `--input` and `--sidebar-border` take the color of `--control`. If your theme sets one of these three, repeat that rule after it:

```css {title="public/brand/theme.css"}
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

### Strengthening the edge of a field

By default, the edge of a field has less contrast than WCAG 2.2 asks for at level AA. On a card it is 1.8 to 1 in light mode and 2.3 to 1 in dark mode, where the guidelines ask for 3 to 1. If your panel has to meet that rule, set `--input` in both modes:

```css {title="public/brand/theme.css"}
:root {
    --input: #83857d;
}

.dark {
    --input: #70736b;
}

@media (prefers-contrast: more) {
    :root,
    .dark {
        --input: var(--control);
    }
}
```

With Halogen's own surfaces, these edges have at least 3 to 1 on the page, on cards, in modals and in the sidebar. If your theme changes a surface too, check them again. This fixes the edges of fields alone, so it doesn't show that your whole panel meets level AA.

## Colors with a meaning

Actions, badges and toasts have a color with a meaning, such as `success`. Each of these colors has up to three tokens:

| Color | Background | Text on it | Colored text |
|---|---|---|---|
| `primary` | `--primary` | `--primary-foreground` | `--primary-text` |
| `success` | `--success` | `--success-foreground` | `--success-text` |
| `warning` | `--warning` | `--warning-foreground` | `--warning-text` |
| `info` | `--info` | `--info-foreground` | `--info-text` |
| `gray` | `--gray` | `--gray-foreground` | `--gray-text` |
| `danger` | `--destructive` | `--background` | `--destructive` |

Use the last token for text on the page or on a card. The background color is made for a solid button, and is often too light for text. For example, a yellow button is easy to see, but yellow text on white isn't.

You don't need to set the pale background of a badge. Halogen mixes it from the background color.

A color that you [added to the panel](../panels/appearance.md#adding-a-color) has the same three tokens, with `custom-` in front. For example, `teal` has `--custom-teal`, `--custom-teal-foreground` and `--custom-teal-text`. Don't use them in a theme that you share, because another panel may not have the color.

### Coloring your own component

Your component may receive the name of a color from the server, such as `success`. Pass it to the `colorClass` function of `@halogenhq/core`, which returns the Tailwind classes for it:

```tsx title="resources/js/halogen/components/stock-badge.tsx" tab="React" tab-group="renderer"
import { colorClass, type Color, type CustomColumnProps } from '@halogenhq/core';

export default function StockBadge({ props, value }: CustomColumnProps<{ color: Color }, number>) {
    return <span className={colorClass(props.color, 'subtle')}>{value ?? 0} in stock</span>;
}
```

```svelte title="resources/js/halogen/components/stock-badge.svelte" tab="Svelte" tab-group="renderer"
<script lang="ts">
    import { colorClass, type Color, type CustomColumnProps } from '@halogenhq/core';

    let { props, value }: CustomColumnProps<{ color: Color }, number> = $props();
</script>

<span class={colorClass(props.color, 'subtle')}>{value ?? 0} in stock</span>
```

```vue title="resources/js/halogen/components/stock-badge.vue" tab="Vue" tab-group="renderer"
<script setup lang="ts">
import { colorClass, type Color, type CustomColumnProps } from '@halogenhq/core';

defineProps<CustomColumnProps<{ color: Color }, number>>();
</script>

<template>
    <span :class="colorClass(props.color, 'subtle')">{{ value ?? 0 }} in stock</span>
</template>
```

The second argument says what you draw in the color:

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

You may see variables that start with `--tone` in these classes. Halogen sets them on each element, so don't use them in a theme that you share.

## Charts

The series of a chart use `--chart-1` to `--chart-5`, in order. A sixth series starts again at the first color. If you give a series [its own color](../widgets/charts.md), the chart uses that one instead.

Choose five colors that a color-blind person can tell apart, and check them on `--card` in both modes.

## Checking the contrast

After you change a color, check its contrast in both modes. Text needs at least 4.5 to 1. Focus rings, charts and the edge of an empty checkbox need 3 to 1.

```sh
php artisan halogen:doctor
```

The command reads your theme, your CSS files and the colors of your panel, in the order of the page. It lists each pair that is under its number:

```text
Colors that are hard to read
--muted-foreground on --card is 2.44:1 in light mode, under 4.5:1 (comfortable and compact)
```

It knows the pairs of [Halogen's list](https://github.com/halogenhq/halogen/blob/main/packages/core/css/contrast.json), and the colors that you set under `:root` and `.dark`. Check these yourself:

- The colors of one part, such as those under `data-halogen-sidebar`.
- A color inside `@media` or `@layer`.
- A color that the browser computes, as with `color-mix()`. The command names it, but can't measure it.
- A CSS file from another website.

If you write a theme to share, [the theme test](themes.md#testing-the-theme) measures the same pairs.

## Corners, fonts and the top bar

| Token | Sets | Default |
|---|---|---|
| `--radius` | The corners. Smaller and larger corners are computed from it. | `0.625rem` |
| `--font-sans` | The font of text | Inter |
| `--font-mono` | The font of code | JetBrains Mono |
| `--font-serif` | The font of serif text | The system's |
| `--header-height` | The height of the bar at the top | `3.5rem` |

You may also set the [fonts](../panels/appearance.md#changing-the-fonts) and the [width of pages and the sidebar](../panels/appearance.md#layout) with methods of the panel, without CSS.

## Density

Every height, gap and padding in the panel is a multiple of `--spacing`. For example, a button is 8 times as high. When you change this token, the whole panel gets tighter or looser.

The [density of the panel](../panels/appearance.md#changing-the-spacing) sets its value:

| Density | `--spacing` | A button |
|---|---|---|
| Comfortable | `0.25rem` | 2rem high |
| Compact | `0.21875rem` | 1.75rem high |

To change the value of a compact panel only, select the attribute on its layout:

```css {title="public/brand/theme.css"}
@media (pointer: fine) {
    [data-halogen-layout][data-halogen-density='compact'] {
        --spacing: 0.2rem;
    }
}
```

On a device that is mainly used with a finger, such as a phone, a compact panel keeps the comfortable spacing, and buttons and fields are 2.75rem high. Keep the `@media` rule above, so that your value doesn't make them harder to press there.

A table has the attribute too, with [a density of its own](../tables/layout.md#styling-the-rows), which is compact by default. To change the rows of every compact table as well, select `[data-halogen-density='compact']` alone. On the pages for guests, such as the login page, the attribute is beside `data-halogen-auth-page`.

You may also give one area of a page its own density, by adding the attribute to an element of yours:

```html
<div data-halogen-density="comfortable">…</div>
```

### Fields on a phone

An iPhone zooms into the page when its user presses a field whose text is smaller than 1rem. To prevent this, the panel shows the text of every field at 1rem or more on touch devices. Your own fields get the same size if you use the Tailwind classes `text-xs` and `text-sm`, or their variables:

```css {title="ui/plugin.css"}
.stock-alerts input {
    font-size: var(--text-sm, 0.875rem);
}
```

## Motion

If the user's system asks for less motion, menus and dialogs only fade, and nothing slides or spins. Follow the same setting, `prefers-reduced-motion`, in your own animations.

## CSS hooks

A CSS hook is an attribute that selects a part of the panel. Some hooks have a value, such as the kind of a field. If a part has states, its current one is in `data-halogen-state` on the same element. This rule marks each text input that has an error:

```css {title="public/brand/theme.css"}
[data-halogen-field='TextInput'][data-halogen-state='invalid'] {
    border-inline-start: 2px solid var(--destructive);
}
```

Select only these attributes. Halogen's class names and the structure of its HTML may change in any release.

### The page around the content

| Attribute | Part | Value | States |
|---|---|---|---|
| `data-halogen-shell` | The page that shows while the panel loads | `app` or `auth` | |
| `data-halogen-layout` | Everything around the page | | |
| `data-halogen-density` | An area with its own density | `comfortable` or `compact` | |
| `data-halogen-sidebar` | The sidebar | | `expanded`, `collapsed` |
| `data-halogen-brand-logo` | One of the two logos, in a panel that has [a second one for dark mode](../panels/appearance.md#setting-the-name-and-logo) | `light` or `dark` | |
| `data-halogen-topbar` | The bar at the top | | |
| `data-halogen-environment` | The mark of the environment | `line` or `badge` | |
| `data-halogen-navigation` | The links in the sidebar or the top bar | | |
| `data-halogen-navigation-group` | A group of links | | `expanded`, `collapsed` in the sidebar |
| `data-halogen-navigation-item` | One link | | `active`, `inactive` |
| `data-halogen-sub-navigation` | The links of a record or a cluster | `start`, `end` or `top` | |
| `data-halogen-user-menu` | The button that opens the user menu | | `open`, `closed` |
| `data-halogen-breadcrumbs` | The breadcrumbs | | |
| `data-halogen-page-header` | The heading of a page and its buttons | | |
| `data-halogen-auth-page` | The whole page around that card, for a [picture behind it](themes.md#adding-a-picture-to-the-login-page) | | |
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

The names or dates under a chart are SVG text, so set their color with `fill`:

```css {title="public/brand/theme.css"}
[data-halogen-chart-labels] {
    fill: var(--foreground);
    font-weight: 500;
}
```

## Using the tokens in your own files

When you compile a stylesheet, you may import one of these files:

| File | Holds |
|---|---|
| `app.css`, from the npm package of your renderer | The whole stylesheet of the panel. A [theme](themes.md#compiling-your-own-stylesheet) starts with it. |
| `@halogenhq/core/plugin.css` | The Tailwind classes that read the tokens, and nothing else. Use it for the [stylesheet of a plugin](../plugins/build-a-plugin.md#styling-the-plugin). |
| `@halogenhq/core/preset.css` | The mapping of the tokens to Tailwind, for another renderer. |
| `@halogenhq/core/tokens.css` | The values of the tokens, for another renderer. Import it after the preset. |
| `@halogenhq/core/controls.css` | The sizes and states of the controls, such as the height of a button on a phone, for another renderer. Import it after the tokens. |
| `@halogenhq/core/fonts.css` | The fonts. |

With `app.css` or `plugin.css`, you may use the tokens as Tailwind classes. For example, `bg-card` is the background of a card, `text-muted-foreground` is the color of less important text, and `border-control` is an edge in `--control`. A size such as `p-4` is four times `--spacing`. These classes follow the panel's colors, density and dark mode.
