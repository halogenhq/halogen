---
title: "Design tokens and styling primitives"
description: Light and dark colors, color tones, spacing, layout, typography, density, motion and layering primitives used by every renderer.
type: reference
related:
  - extending/themes
  - shared/css-hooks
  - shared/support-policy
  - shared/accessibility
---

The panel's design tokens are the CSS custom properties that hold its colors, type, spacing and control sizes. Every renderer reads them, so overriding one in a [theme](../extending/themes.md#style) changes each primitive and pattern that uses it.

The tokens on this page are version 2 of the [theme contract](../extending/themes.md#the-theme-contract), except where a section says otherwise. A theme preset sets these and no others.

## Stylesheet entries

An application theme imports the renderer's stylesheet. A renderer imports Tailwind first, then `preset.css` and `tokens.css`. The panel links `fonts.css` on its own.

| Entry | Provides |
|---|---|
| `@halogenhq/core/tokens.css` | Values for light, dark, density and motion, and the tones of the built-in colors |
| `@halogenhq/core/preset.css` | Utility mappings, variants, type roles and pattern CSS |
| `@halogenhq/core/fonts.css` | Inter Variable and JetBrains Mono Variable |

## Where to set a token

A theme's rules come after the renderer's, so at equal specificity they win. Set each token under the selector and the condition that the renderer uses for it:

| Tokens | Set them under |
|---|---|
| Colors and elevations | `:root` for light and `.dark` for dark. Both match the page's root, so a value under `:root` alone replaces the dark one too. |
| [Density](#density) | `[data-halogen-density='comfortable']` and `[data-halogen-density='compact']`, since the layout names its density and sets these again |
| Control, row and item heights | The density's selector inside `@media (pointer: fine)`, which leaves a coarse pointer its 44px targets |
| `--page-padding` | `:root`, once for each breakpoint that changes it |
| Everything else | `:root` |

## Colors

These are the default theme's values. A panel that [sets its brand colors](../panels/branding.md#colors) derives the matching tokens from them. `--border` is a decorative hairline, and `--input` is the stronger boundary of a control.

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
| `--chart-1` | `#23261e` | `#d6d8cf` |
| `--chart-2` | `#1d9999` | `#36baba` |
| `--chart-3` | `#d27908` | `#f0a646` |
| `--chart-4` | `#c34189` | `#e670ac` |
| `--chart-5` | `#85877f` | `#85887e` |

Light surfaces show depth with shadows. In dark mode the card is lighter than the page at 1.1:1, and the popover is lighter than the card. A hairline against a card measures 1.26:1 in light mode and 1.28:1 in dark mode.

The sidebar is a step darker than the page, which lies on it as a sheet from the width at which the sidebar docks. The item under the pointer stands at least 1.15:1 off the sidebar. The current item is raised as a card, with a bar in `--sidebar-primary` at its start, through the `current-item` utility.

The primary is ink in light mode and chlorine in dark mode, since chlorine can't carry text or a boundary on a light surface. The `link-underline` utility underlines a link that stands alone, so ink links differ from the text around them by more than color.

### Names that follow another token

shadcn's components name some surfaces their own way. These tokens take their value from the one beside them, in both appearances, until a theme sets them apart.

| Token | Follows |
|---|---|
| `--card-foreground`, `--popover-foreground`, `--secondary-foreground`, `--accent-foreground` | `--foreground` |
| `--muted` | `--inset` |
| `--secondary`, `--accent` | `--gray-subtle` |
| `--destructive` | `--danger-text` |
| `--sidebar-primary`, `--sidebar-primary-foreground` | `--primary`, `--primary-foreground` |
| `--sidebar-ring` | `--ring` |

### Color tones

Each schema color has five tokens. One set of variables, its tone, names them for whatever draws in that color.

| Color token | Tone variable | Use |
|---|---|---|
| `--success` | `--tone` | The solid that fills a control |
| `--success-foreground` | `--tone-foreground` | The label on the solid |
| `--success-hover` | `--tone-hover` | The solid under the pointer |
| `--success-subtle` | `--tone-subtle` | The tint behind a badge or a banner |
| `--success-text` | `--tone-text` | Text on a surface or on the tint |

The `color-success` class binds the tone to the success tokens on the element that carries it, and each built-in color has its class. Core's [`colorClass`](javascript-core.md#color-classes) returns that class with the utilities of a role, so overriding a token changes every part in that color. The warning solid takes dark text. A theme sets the color's tokens and reads the tone: the tone variables aren't part of the theme contract.

Registering `teal` on the panel sets `--custom-teal`, `--custom-teal-foreground`, `--custom-teal-hover`, `--custom-teal-subtle` and `--custom-teal-text` in both modes. The prefix keeps the theme's own names free. The schema calls the color `custom:teal`, the `custom-color-teal` class binds its tone, and chart series use `--custom-teal`. These tokens exist only on the panels that register the color, so they stay outside the contract too.

## Layout and spacing

The sidebar's widths, the content's width, the corner radius and the density are a theme's layout options.

| Token | Default | Use |
|---|---|---|
| `--sidebar-width-open` | `16rem` | Sidebar with its labels |
| `--sidebar-width-rail` | `3rem` | Sidebar collapsed to its icons |
| `--content-width` | `80rem` | Widest page content, unless the panel or the page sets its own |
| `--aside-width` | `20rem` | Aside beside the content |
| `--radius` | `0.5rem` | Base corner radius, from which the smaller and larger corners derive |
| `--page-padding` | `1rem`, `1.5rem` from `sm`, `2rem` from `xl` | Outer page gutter |
| `--region-gap`, `--section-gap` | `1.5rem` | Space between regions and between sections |
| `--section-padding` | `1.5rem` | Comfortable section inset |
| `--field-gap-x`, `--field-gap-y` | `1rem`, `1.5rem` | Form spacing |
| `--column-min` | `14rem` | Minimum width in an automatic column layout |
| `--field-width-number` | `8rem` | Number input |
| `--field-width-money` | `13rem` | Money input |
| `--field-width-code` | `8rem` | Short code input |
| `--field-width-time` | `7rem` | Time with a list of steps |
| `--field-width-date-time` | `20rem` | Native date and time input |
| `--topbar-height` | `3.5rem` | Top bar, and zero in a panel without one |
| `--section-links-height` | `2.5rem` | A form's section links, which stick under the top bar |

The field widths are upper bounds, so a narrow column can shrink an input. A separate date input takes its width from the schema's `inputWidth`, exposed as `--input-width`, and can reserve room for its icon. A segmented time input sizes to its segments.

The stylesheet computes `--sticky-offset` from the top bar and the section links, and `--sticky-offset-bottom` from the action bar. Scroll padding keeps focus clear of them. Read both in your own sticky elements, and leave their values to the stylesheet.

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

On a coarse pointer each control height, `--hit` and the navigation item height become `2.75rem` (44px), and rows take `3.25rem`. With a mouse, `--hit` is `1.5rem` in both densities. The `hit-area` utility gives a small control that target while it keeps its visible size.

## Type roles

| Utility | Size / line height | Weight |
|---|---|---|
| `text-count` | 11 / 11px | 500 |
| `text-small` | 12 / 16px | Inherited |
| `text-label` | 14 / 20px | 500 |
| `text-section-title` | 16 / 24px | 600 |
| `text-page-title` | 28 / 34px | 600 |
| `text-stat` | 30 / 36px | 600 |

`--font-sans`, `--font-mono` and `--font-serif` choose the families, and a theme sets them. The sizes and weights are utilities rather than tokens of the contract.

`text-count` is a trigger's count, after its label or on an icon button's corner, as unread notifications and action badges show. On phones the page header sets the title to 20 / 28px. Numbers that readers compare take tabular figures. The `rich-content` utility sets the type of a rich editor's HTML and of rendered Markdown.

A class merge must register all six roles in the `font-size` group, as the React renderer does. A default merge reads `text-small` as a color and drops it when a text color follows. The renderer's merge also keeps one tone per element: the last `color-*` or `custom-color-*` class wins.

## Motion, depth and layers

| Token | Default | Use |
|---|---|---|
| `--duration-fast` | `100ms` | Short transitions, such as a fade |
| `--duration-base` | `160ms` | Medium transitions |
| `--duration-slow` | `220ms` | Long transitions |
| `--control-transition` | `color, border-color, box-shadow` | What a control's hover, focus and invalid states change, through `transition-(--control-transition)` |
| `--elevation-xs`, `--elevation-sm`, `--elevation-md`, `--elevation-lg` | Shadows in light, outlines and deep drops in dark | Cards, menus, popovers, sheets and toasts, through `shadow-xs` to `shadow-lg` |
| `--layer-raised`, `--layer-sticky`, `--layer-shell`, `--layer-overlay`, `--layer-toast` | `1`, `10`, `20`, `40`, `50` | Stacking order, through `z-raised` to `z-toast` |

Reduced motion caps the base and slow durations at 100ms and removes slide, zoom and spin effects. A theme that sets a duration sets it inside `@media (prefers-reduced-motion: no-preference)`, which keeps that cap.

`shadow-scrim` dims the space around a box with `--overlay`, as the image editor does around its crop. Menus and dialogs use the browser's top layer, above every `--layer-*` value. Keep the layers in their order when you change one.

## Styling primitives

Build your React content from the exported [primitives and patterns](javascript-react.md#patterns). Use `bg-card`, `text-foreground` and `text-muted-foreground` for surfaces and type, `p-page` for the page inset and `h-control` for a control's height. After overriding a token, check text, boundaries, focus rings and chart marks in both appearances.

## See also

- How-to: [Build a theme](../extending/themes.md#style)
- Reference: [CSS hooks](css-hooks.md)
- Reference: [What plugins and themes rely on](support-policy.md#what-plugins-and-themes-rely-on)
- Explanation: [Accessibility responsibilities](accessibility.md)
