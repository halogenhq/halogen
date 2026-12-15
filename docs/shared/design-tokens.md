---
title: "Design tokens and styling primitives"
description: Light and dark colors, color tones, spacing, typography, density, motion and layering primitives used by every renderer.
type: reference
related:
  - shared/themes
  - shared/css-hooks
  - shared/accessibility
---

The panel's tokens hold its colors, type, spacing and control sizes. Use them to match the panel, and override a variable in your theme to change every primitive and pattern that reads it.

## Stylesheet entries

An application theme imports the renderer's stylesheet. A renderer imports Tailwind first, then `preset.css` and `tokens.css`. Link `fonts.css` to load the fonts.

| Entry | Provides |
|---|---|
| `@halogenhq/core/tokens.css` | Values for light, dark, density and motion, and the tones of the built-in colors |
| `@halogenhq/core/preset.css` | Utility mappings, variants, type roles and pattern CSS |
| `@halogenhq/core/fonts.css` | Inter Variable and JetBrains Mono Variable |

## Colors

The table gives the default theme's values. `--border` is a decorative hairline, and `--input` is the stronger boundary of a control.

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
| `--sidebar` | `var(--inset)` | `var(--inset)` |
| `--sidebar-foreground` | `#32353c` | `#c1c4c9` |
| `--sidebar-muted` | `#60636a` | `#8f929a` |
| `--sidebar-accent` | `#e1e4e9` | `#222428` |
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

Light surfaces show depth with shadows. In dark mode the card is lighter than the page at 1.1:1, and the popover is lighter than the card. A hairline against a card measures 1.27:1 in light mode and 1.28:1 in dark mode. The sidebar takes the inset tone, and its current item and the item under the pointer stand at least 1.15:1 off it in both modes. The dark theme lowers the primary color's chroma to soften large fills.

### Color tones

Each schema color has five tokens. One set of variables, its tone, names them for whatever draws in that color.

| Color token | Tone variable | Use |
|---|---|---|
| `--success` | `--tone` | The solid that fills a control |
| `--success-foreground` | `--tone-foreground` | The label on the solid |
| `--success-hover` | `--tone-hover` | The solid under the pointer |
| `--success-subtle` | `--tone-subtle` | The tint behind a badge or a banner |
| `--success-text` | `--tone-text` | Text on a surface or on the tint |

The `color-success` class binds the tone to the success tokens on the element that carries it, and each built-in color has its class. Core's [`colorClass`](javascript-core.md#color-classes) returns that class with the utilities of a role, so overriding a token changes every part in that color. The warning solid takes dark text.

Registering `teal` on the panel sets `--custom-teal`, `--custom-teal-foreground`, `--custom-teal-hover`, `--custom-teal-subtle` and `--custom-teal-text` in both modes. The prefix keeps the theme's own names free. The schema calls the color `custom:teal`, the `custom-color-teal` class binds its tone, and chart series use `--custom-teal`.

## Layout and spacing

| Token | Default | Use |
|---|---|---|
| `--page-padding` | `1rem`, `1.5rem` from `sm`, `2rem` from `xl` | Outer page gutter |
| `--region-gap`, `--section-gap` | `1.5rem` | Regions and sections |
| `--section-padding` | `1.5rem` | Comfortable section inset |
| `--field-gap-x`, `--field-gap-y` | `1rem`, `1.5rem` | Form spacing |
| `--column-min` | `14rem` | Minimum width in an automatic column layout |
| `--field-width-number` | `8rem` | Number input |
| `--field-width-money` | `13rem` | Money input |
| `--field-width-code` | `8rem` | Short code input |
| `--field-width-time` | `7rem` | Time with a list of steps |
| `--field-width-date-time` | `20rem` | Native date and time input |
| `--content-width`, `--aside-width` | `80rem`, `20rem` | Main content and aside |
| `--topbar-height`, `--section-links-height` | `3.5rem`, `2.5rem` | Sticky offsets |
| `--sidebar-width-open`, `--sidebar-width-rail` | `16rem`, `3rem` | Sidebar states |
| `--radius` | `0.375rem` | Base corner radius |

The field widths are upper bounds, so a narrow column can shrink an input. A separate date input takes its width from the schema's `inputWidth`, exposed as `--input-width`, and can reserve room for its icon. A segmented time input sizes to its segments.

Scroll padding keeps focus clear of the top bar and the section links through `--sticky-offset`, and clear of the action bar through `--sticky-offset-bottom`.

A form in a dialog follows its container. The schema's container sizes run from `xs` at 20rem to `7xl` at 80rem. The viewport breakpoints `sm`, `md`, `lg`, `xl` and `2xl` start at 40, 48, 64, 80 and 96rem.

## Density

| Token | Comfortable | Compact | Utilities |
|---|---|---|---|
| `--control-h` | `2rem` | `1.75rem` | `h-control`, `size-control`, `min-h-control` |
| `--control-h-sm` | `1.75rem` | `1.5rem` | `h-control-sm`, `size-control-sm` |
| `--control-h-lg` | `2.25rem` | `2rem` | `h-control-lg`, `size-control-lg` |
| `--row-h` | `3rem` | `2.5rem` | `h-row`, `min-h-row` |
| `--nav-item-h` | `2rem` | `1.75rem` | `h-nav-item` |
| `--section-padding`, `--field-gap-y` | `1.5rem` | `1rem` | `p-section`, `gap-y-field` |

Comfortable controls match the registry's default, small and large heights of 32, 28 and 36px, and compact controls are 4px shorter. Density set on a table restates its variables, so a comfortable table can sit inside a compact panel.

On a coarse pointer each control height, `--hit` and the navigation item height become `2.75rem` (44px), and rows take `3.25rem`. The `hit-area` utility gives a small control that target while it keeps its visible size.

## Type roles

| Utility | Size / line height | Weight |
|---|---|---|
| `text-count` | 11 / 11px | 500 |
| `text-small` | 12 / 16px | Inherited |
| `text-label` | 14 / 20px | 500 |
| `text-section-title` | 16 / 24px | 600 |
| `text-page-title` | 24 / 32px | 600 |
| `text-stat` | 30 / 36px | 600 |

`text-count` is a trigger's count, after its label or on an icon button's corner, as unread notifications and action badges show. On phones the page header sets the title to 20 / 28px. `--font-sans`, `--font-mono` and `--font-serif` choose the families. Numbers that readers compare take tabular figures.

The `rich-content` utility sets the type of a rich editor's HTML and of rendered Markdown.

A class merge must register all six roles in the `font-size` group, as the React renderer does. A default merge reads `text-small` as a color and drops it when a text color follows. The renderer's merge also keeps one tone per element: the last `color-*` or `custom-color-*` class wins.

## Motion and depth

The duration tokens `--duration-fast`, `--duration-base` and `--duration-slow` are 100, 160 and 220ms. Reduced motion caps base and slow at 100ms and removes slide, zoom and spin effects. `transition-(--control-transition)` covers a control's color, border color and ring changes.

The theme supplies shadows through `--elevation-xs`, `--elevation-sm`, `--elevation-md` and `--elevation-lg`. `shadow-scrim` dims the space around a box with `--overlay`, as the image editor does around its crop.

The raised, sticky, shell, overlay and toast layers are 1, 10, 20, 40 and 50. Menus and dialogs use the browser's top layer.

## Styling primitives

Build your React content from the exported [primitives and patterns](javascript-react.md#patterns). Use `bg-card`, `text-foreground` and `text-muted-foreground` for surfaces and type, `p-page` for the page inset and `h-control` for a control's height. After overriding a token, check text, boundaries, focus rings and chart marks in both appearances.

## See also

- How-to: [Build a theme](themes.md)
- Reference: [CSS hooks](css-hooks.md)
- Reference: [React patterns](javascript-react.md)
- Explanation: [Accessibility responsibilities](accessibility.md)
