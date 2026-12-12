---
title: "Design tokens and styling primitives"
description: Light and dark colors, spacing, typography, density, motion and layering primitives used by every renderer.
type: reference
related:
  - shared/themes
  - shared/css-hooks
  - shared/accessibility
---

Design tokens give the panel's components and your own content the same colors, spacing and control sizes. A theme overrides the variables, and the primitives and patterns read them.

## Stylesheet entries

Import the renderer's stylesheet when you build an application theme. A renderer's author imports Tailwind, core's `preset.css`, then `tokens.css`, and links core's `fonts.css` for the fonts. The preset maps the variables to utilities and carries the patterns' styles.

| Entry | Provides |
|---|---|
| `@halogenhq/core/tokens.css` | Values for light, dark, density and motion |
| `@halogenhq/core/preset.css` | Utility mappings, variants, type roles and pattern CSS |
| `@halogenhq/core/fonts.css` | Inter Variable and JetBrains Mono Variable |

## Colors

These are the default theme's values, which the panel's colors or a theme may replace. `--border` is a decorative hairline; `--input` is a control's boundary, with stronger contrast.

| Token | Light | Dark |
|---|---|---|
| `--background` | `#f8f9fb` | `#0d0e11` |
| `--inset` | `#f2f4f6` | `#121417` |
| `--card` | `#ffffff` | `#191a1d` |
| `--popover` | `#ffffff` | `#1f2023` |
| `--row-hover` | `#e8eaee` | `#242629` |
| `--inverse` | `#121418` | `#eff0f3` |
| `--inverse-foreground` | `#ffffff` | `#0d0e11` |
| `--border` | `#e2e4e7` | `#2c2e31` |
| `--border-strong` | `#83868e` | `#656970` |
| `--input` | `#868991` | `#7a7d84` |
| `--ring` | `#141a94` | `#9bb6ff` |
| `--overlay` | `rgb(15 18 22 / 0.44)` | `rgb(0 0 0 / 0.6)` |
| `--foreground` | `#121418` | `#eff0f3` |
| `--muted-foreground` | `#61656d` | `#9ea2a9` |
| `--sidebar-foreground` | `#32353c` | `#c1c4c9` |
| `--sidebar-muted` | `#60636a` | `#8f929a` |
| `--sidebar-accent` | `#e7e9ee` | `#1f2024` |
| `--sidebar-accent-foreground` | `#111419` | `#f4f5f7` |
| `--sidebar-border` | `#e2e4e7` | `#212327` |
| `--primary` | `#3654d5` | `#4c6cd9` |
| `--primary-foreground` | `#fbfcfe` | `#ffffff` |
| `--primary-hover` | `#2c46be` | `#3f5dc8` |
| `--primary-subtle` | `#ebf0fd` | `#18213b` |
| `--primary-text` | `#324fcf` | `#90aefe` |
| `--success` | `#1e8347` | `#329d5a` |
| `--success-foreground` | `#ffffff` | `#051309` |
| `--success-hover` | `#126635` | `#44b06b` |
| `--success-subtle` | `#def9e4` | `#112d1a` |
| `--success-text` | `#126635` | `#71d790` |
| `--warning` | `#efa30f` | `#f2ab35` |
| `--warning-foreground` | `#331b06` | `#2b1401` |
| `--warning-hover` | `#f6b53e` | `#fac463` |
| `--warning-subtle` | `#fff3d6` | `#3b260c` |
| `--warning-text` | `#8d4f0c` | `#fac463` |
| `--info` | `#127d9d` | `#1aa1c9` |
| `--info-foreground` | `#ffffff` | `#011219` |
| `--info-hover` | `#0c6383` | `#3fb6dc` |
| `--info-subtle` | `#e1f6ff` | `#012b39` |
| `--info-text` | `#0c6383` | `#70ccee` |
| `--danger` | `#c9222b` | `#d53136` |
| `--danger-foreground` | `#ffffff` | `#ffffff` |
| `--danger-hover` | `#b71824` | `#c9222b` |
| `--danger-subtle` | `#feeeee` | `#451819` |
| `--danger-text` | `#b71824` | `#f89996` |
| `--gray` | `#656970` | `#7d8088` |
| `--gray-foreground` | `#ffffff` | `#0c0d0f` |
| `--gray-hover` | `#4f5359` | `#8f929a` |
| `--gray-subtle` | `#eff0f3` | `#28292d` |
| `--gray-text` | `#4f5359` | `#c1c4c9` |
| `--chart-1` | `#3e5ed8` | `#668af9` |
| `--chart-2` | `#1d9999` | `#36baba` |
| `--chart-3` | `#d27908` | `#f0a646` |
| `--chart-4` | `#c34189` | `#e670ac` |
| `--chart-5` | `#7c808a` | `#828690` |

Light surfaces rise by shadow and dark ones by lightness. In dark mode each surface up is lighter: the card stands 1.1:1 off the page, the popover a step above the card, and a hairline 1.28:1 off a card, close to light mode's 1.27:1. Dark mode's primary keeps less of the brand's chroma than light mode's, so a large fill doesn't glare.

Semantic colors have solid, foreground, hover, subtle and text roles. Use `-foreground` on the solid color and `-text` on a surface or a subtle tint. A warning's solid takes dark text: white isn't right on every semantic solid.

A color that the panel registers beside the six has the same five roles under its name: registering `teal` sets `--custom-teal`, `--custom-teal-foreground`, `--custom-teal-hover`, `--custom-teal-subtle` and `--custom-teal-text` in both appearances, so a registered name never replaces a theme token. The schema names that color `custom:teal`. The renderer draws it through the `--tone` variables, which the class `custom-color-teal` binds to its tokens, and a chart series in it uses `--custom-teal`.

## Layout and spacing

| Token | Default | Use |
|---|---|---|
| `--page-padding` | `1rem`, `1.5rem` from `sm`, `2rem` from `xl` | Outer page gutter |
| `--region-gap`, `--section-gap` | `1.5rem` | Regions and sections |
| `--section-padding` | `1.5rem` | Comfortable section inset |
| `--field-gap-x`, `--field-gap-y` | `1rem`, `1.5rem` | Form spacing |
| `--column-min` | `14rem` | Minimum width in an automatic column layout |
| `--content-width`, `--aside-width` | `80rem`, `20rem` | Main content and aside |
| `--topbar-height`, `--section-links-height` | `3.5rem`, `2.5rem` | Sticky offsets |
| `--sidebar-width-open`, `--sidebar-width-rail` | `16rem`, `3rem` | Sidebar states |
| `--radius` | `0.375rem` | Base corner radius |

`--sticky-offset` covers the topbar and the section links while they show, and `--sticky-offset-bottom` the action bar. Scroll padding keeps a focused control clear of these layers.

The schema's container sizes differ from the viewport's breakpoints. Containers span `xs` at 20rem through `7xl` at 80rem; the viewport's `sm`, `md`, `lg`, `xl` and `2xl` are 40, 48, 64, 80 and 96rem. A dialog's form follows its own container.

## Density

| Token | Comfortable | Compact | Utilities |
|---|---|---|---|
| `--control-h` | `2rem` | `1.75rem` | `h-control`, `size-control`, `min-h-control` |
| `--control-h-sm` | `1.75rem` | `1.5rem` | `h-control-sm`, `size-control-sm` |
| `--control-h-lg` | `2.25rem` | `2rem` | `h-control-lg`, `size-control-lg` |
| `--row-h` | `3rem` | `2.5rem` | `h-row`, `min-h-row` |
| `--nav-item-h` | `2rem` | `1.75rem` | `h-nav-item` |
| `--section-padding`, `--field-gap-y` | `1.5rem` | `1rem` | `p-section`, `gap-y-field` |

In the comfortable density the default, small and large control heights are the registry's button and input heights, 32, 28 and 36px, so what you size by the tokens lines up with the primitives beside it; the compact density takes each 4px less. A density attribute restates the variables, so a comfortable table can sit inside a compact panel. On a coarse pointer every control height and `--hit` become `2.75rem` (44px), rows `3.25rem` and navigation items `2.75rem`. The `hit-area` utility extends a small control's target without changing its visible size.

## Type roles

| Utility | Size / line height | Weight |
|---|---|---|
| `text-count` | 11 / 11px | 500 |
| `text-small` | 12 / 16px | Inherited |
| `text-label` | 14 / 20px | 500 |
| `text-section-title` | 16 / 24px | 600 |
| `text-page-title` | 24 / 32px | 600 |
| `text-stat` | 30 / 36px | 600 |

`text-count` is the count on a trigger's corner, such as an action's badge or the unread notifications. The page-header pattern sets page titles at 20 / 28px on phones. `--font-sans`, `--font-mono` and `--font-serif` supply the type families. Use tabular figures for numbers that readers compare.

The roles are font sizes. A class merge that doesn't know them, such as tailwind-merge's or `cn`'s default configuration, takes `text-small` for a text color and drops it when a color follows, so a merge in your components lists them in its font-size group, as the React renderer's does.

## Motion and depth

Durations are `--duration-fast: 100ms`, `--duration-base: 160ms` and `--duration-slow: 220ms`. Reduced motion caps base and slow at the fast duration and removes slide, zoom and spin effects. `--control-transition` lists what a control's hover, focus and invalid states change, its color, border color and ring, for `transition-(--control-transition)`.

`--elevation-xs`, `--elevation-sm`, `--elevation-md` and `--elevation-lg` give each theme's shadows. `shadow-scrim` dims the page around a box with `--overlay`, as the image editor does around its crop. The layer tokens are raised 1, sticky 10, shell 20, overlay 40 and toast 50. Menus and dialogs open in the browser's top layer and need no larger z-index.

## Styling primitives

Compose the exported primitives and patterns in your own React content. Use `bg-card`, `text-foreground`, `text-muted-foreground`, `p-page`, `h-control` and the type roles rather than separate color and spacing scales. Verify a token override for text contrast, boundaries, focus and chart marks in both appearances.

## See also

- How-to: [Build a theme](themes.md)
- Reference: [CSS hooks](css-hooks.md)
- Explanation: [Accessibility responsibilities](accessibility.md)
- Reference: [React patterns](javascript-react.md)
