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

These are the default theme's values. A panel that [sets its own colors](themes.md) derives the matching tokens from them. `--border` is a decorative hairline, and `--input` is the stronger boundary of a control.

| Token | Light | Dark |
|---|---|---|
| `--background` | `#fafaf9` | `#10110f` |
| `--inset` | `#f5f5f3` | `#141512` |
| `--card` | `#ffffff` | `#1b1c19` |
| `--popover` | `#ffffff` | `#212220` |
| `--row-hover` | `#eeeeea` | `#292a25` |
| `--inverse` | `#151713` | `#f1f2ec` |
| `--inverse-foreground` | `#ffffff` | `#10110f` |
| `--border` | `#e5e5e2` | `#2e302b` |
| `--border-strong` | `#85877f` | `#676a61` |
| `--input` | `#8a8c84` | `#7c7f76` |
| `--ring` | `#151713` | `#c9f31d` |
| `--overlay` | `rgb(19 21 18 / 0.44)` | `rgb(0 0 0 / 0.6)` |
| `--foreground` | `#151713` | `#f1f2ec` |
| `--muted-foreground` | `#62655d` | `#a1a49a` |
| `--sidebar` | `#f0f0ed` | `#080907` |
| `--sidebar-foreground` | `#363932` | `#c3c5bc` |
| `--sidebar-muted` | `#61645c` | `#91948a` |
| `--sidebar-accent` | `#e0e0db` | `#1b1c19` |
| `--sidebar-accent-foreground` | `#151713` | `#f5f6f0` |
| `--sidebar-border` | `#dcdcd6` | `#20211d` |
| `--primary` | `#181a15` | `#c9f31d` |
| `--primary-foreground` | `#ffffff` | `#151902` |
| `--primary-hover` | `#34372f` | `#d8fa55` |
| `--primary-subtle` | `#f0f9cb` | `#242b0f` |
| `--primary-text` | `#23261e` | `#c9f31d` |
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
| `--gray-subtle` | `#f0f0ec` | `#2b2c27` |
| `--gray-text` | `#4f5359` | `#c1c4c9` |
| `--chart-1` | `#23261e` | `#c9f31d` |
| `--chart-2` | `#1d9999` | `#36baba` |
| `--chart-3` | `#d27908` | `#f0a646` |
| `--chart-4` | `#c34189` | `#e670ac` |
| `--chart-5` | `#85877f` | `#85887e` |

Light surfaces show depth with shadows. In dark mode the card is lighter than the page at 1.1:1, and the popover is lighter than the card. A hairline against a card measures 1.26:1 in light mode and 1.28:1 in dark mode.

The sidebar is a step darker than the page, which lies on it as a sheet from the width at which the sidebar docks. The item under the pointer stands at least 1.15:1 off the sidebar. The current item is raised as a card, with a bar in `--sidebar-primary` at its start, through the `current-item` utility.

The primary is ink in light mode and chlorine in dark mode, since chlorine can't carry text or a boundary on a light surface. The `link-underline` utility underlines a link that stands alone, so ink links differ from the text around them by more than color.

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
| `--radius` | `0.5rem` | Base corner radius |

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
| `text-page-title` | 28 / 34px | 600 |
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
