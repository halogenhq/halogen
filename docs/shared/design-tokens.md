---
title: Design tokens and CSS hooks
description: Set colors, layout and density with theme variables and target supported panel parts and states.
type: reference
related:
  - shared/support-policy
  - shared/renderer-contract
  - shared/javascript-core
---

Use a token to change a value across the panel. Use a hook to restrict a rule to one part or state. The [theme contract](https://github.com/halogenhq/halogen/blob/main/packages/core/css/theme-contract.json) lists the tokens and hooks in each version.

| Stylesheet | Use |
|---|---|
| `@halogenhq/react/app.css` | Import the renderer's styles in a replacement theme. |
| `@halogenhq/core/preset.css` | Map utilities, variants, patterns and type roles after Tailwind. |
| `@halogenhq/core/tokens.css` | Load defaults after the preset. |
| `@halogenhq/core/fonts.css` | Load fonts separately. |
| `@halogenhq/core/plugin.css` | Build plugin utilities without preflight or token defaults. |

## Where to set a token

Put overrides after the rules they replace. Use `:root` for light appearance and `.dark` for dark. Both can match the root, so set both when their values differ. Repeat responsive overrides at the breakpoints that set them.

```css
:root {
    --radius: 0.375rem;
}
[data-halogen-density='compact'] {
    --section-padding: 0.875rem;
}
[data-halogen-field='TextInput'][data-halogen-state='invalid'] {
    border-inline-start: 2px solid var(--danger);
}
```

## Colors

Read [tokens.css](https://github.com/halogenhq/halogen/blob/main/packages/core/css/tokens.css) for each light and dark value. Match text with its surface.

| Purpose | Token families |
|---|---|
| Surfaces | `--background`, `--inset`, `--card`, `--popover`, `--row-hover`, `--inverse`, `--overlay`, `--sidebar` |
| Text | `--foreground`, `--muted-foreground` and each surface's `-foreground` |
| Boundaries | Decorative `--border`, stronger `--border-strong`, control `--input`, focus `--ring` |
| Accents | `--primary`, `--success`, `--warning`, `--danger`, `--info`, `--gray` |
| Charts | `--chart-1` through `--chart-5` |

Each accent supplies a solid fill plus `-foreground`, `-hover`, `-subtle` and `-text`. For example, use `--success-text` on `--success-subtle`. `colorClass` selects a tone for a schema color. A registered `custom:teal` uses `--custom-teal` and the same suffixes. Custom colors and intermediate `--tone` variables fall outside the packaged theme contract.

Check [contrast pairs](https://github.com/halogenhq/halogen/blob/main/packages/core/css/contrast.json) in both modes and densities. Target 4.5 to 1 for text and 3 to 1 for controls, focus rings and chart marks.

## Density

The closest `data-halogen-density` scope sets spacing. A table can restore comfortable spacing within a compact layout.

| Token | Comfortable | Compact |
|---|---|---|
| `--control-h-sm` | 1.75rem | 1.5rem |
| `--control-h`, `--nav-item-h` | 2rem | 1.75rem |
| `--control-h-lg` | 2.25rem | 2rem |
| `--row-h` | 3rem | 2.5rem |
| `--section-padding`, `--field-gap-y` | 1.5rem | 1rem |

Scope height overrides to `@media (pointer: fine)`. Coarse pointers get 2.75rem controls and hit areas and 3.25rem rows.

## Layout, type and motion

- Set `--page-padding`, `--region-gap`, `--section-gap` and `--field-gap-x` for spacing. Size regions with `--content-width`, `--aside-width`, `--column-min`, `--sidebar-width-open` and `--sidebar-width-rail`. Use `--field-width-*` for specialized inputs.
- Choose `--font-sans`, `--font-mono` or `--font-serif`. The [preset](https://github.com/halogenhq/halogen/blob/main/packages/core/css/preset.css) defines `text-count`, `text-small`, `text-label`, `text-section-title`, `text-page-title` and `text-stat`.
- Use `--control-transition` and `--duration-fast`, `--duration-base` or `--duration-slow` (100, 160 and 220 ms). Honor reduced motion.
- Use `--elevation-xs` through `--elevation-lg` for shadows. Layers ascend from `--layer-raised` through `sticky`, `shell`, `overlay` and `toast`.

## CSS hooks [#css-hooks]

Prefix each [hook](https://github.com/halogenhq/halogen/blob/main/packages/core/src/css-hooks.ts) below with `data-halogen-`. Select by presence unless a value is listed. Match `data-halogen-state` on the same element. Leave internal classes and DOM nesting out of selectors.

| Part | Value or state |
|---|---|
| `shell`, `environment` | `app` or `auth`, `line` or `badge` respectively |
| `layout`, `topbar`, `navigation`, `breadcrumbs`, `auth-card`, `page-header` | Presence |
| `sidebar`, `navigation-group`, `section` | `expanded` or `collapsed` |
| `navigation-item`, `tab` | `active` or `inactive`. A tab carries its name. |
| `sub-navigation`, `user-menu` | Position `start`, `end` or `top`. Menu state `open` or `closed`. |
| `card`, `tabs`, `modal`, `sheet`, `empty-state`, `badge` | Presence |
| `button`, `color` | `solid`, `outline`, `link`, `icon` or `badge`. Color carries the schema color. |
| `form`, `table`, `table-header` | Presence |
| `field` | Component name with `valid` or `invalid` |
| `table-row`, `table-cell` | Row state `selected` or `unselected`. A data cell carries its column name. Utility cells can carry an empty string. |

### Widgets and notifications

Select `widget` by name, `stat` and `chart-labels` by presence and `toast` by `success`, `warning`, `danger` or `info`. A chart reads the computed color, font and visibility of each category label when drawing the canvas.

```css
[data-halogen-chart-labels] {
    color: var(--foreground);
    font-weight: 500;
}
```
