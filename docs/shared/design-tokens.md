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

Every renderer sets the same [hooks](https://github.com/halogenhq/halogen/blob/main/packages/core/src/css-hooks.ts). Select an empty one by presence. Match its state, `data-halogen-state`, on the same element. Leave internal classes and DOM nesting out of selectors.

| Attribute | Part | Value | States |
|---|---|---|---|
| `data-halogen-shell` | Placeholder the server sends before the renderer starts | `app` or `auth` | |
| `data-halogen-layout` | Panel layout around the page | Empty | |
| `data-halogen-density` | Density scope on a layout or table | `comfortable` or `compact` | |
| `data-halogen-sidebar` | Sidebar docked beside the page or open over it | Empty | `expanded`, `collapsed` |
| `data-halogen-topbar` | Bar above the page | Empty | |
| `data-halogen-environment` | Mark of the application's environment: the line along the top of the window, or the badge that names it | `line` or `badge` | |
| `data-halogen-navigation` | Navigation in the sidebar or topbar | Empty | |
| `data-halogen-navigation-group` | Group of navigation items | Empty | `expanded`, `collapsed` in the sidebar |
| `data-halogen-navigation-item` | Navigation item at any level | Empty | `active`, `inactive` |
| `data-halogen-sub-navigation` | Sub-navigation for a record or cluster | `start`, `end` or `top` | |
| `data-halogen-user-menu` | Trigger for the user menu | Empty | `open`, `closed` |
| `data-halogen-breadcrumbs` | Breadcrumb trail | Empty | |
| `data-halogen-auth-card` | Card on login and other guest pages | Empty | |
| `data-halogen-page-header` | Page heading and actions | Empty | |
| `data-halogen-section` | Section of a form, infolist, modal or the profile page | Empty | `expanded`, `collapsed` |
| `data-halogen-card` | Card around fields, entries, a widget, a stat or guest page content | Empty | |
| `data-halogen-tabs` | Tabs for a list or a record's relation managers | Empty | |
| `data-halogen-tab` | Individual tab | Tab name | `active`, `inactive` |
| `data-halogen-empty-state` | Empty state of a list or widget with no records | Empty | |
| `data-halogen-modal` | Dialog, including an action modal or confirmation | Empty | |
| `data-halogen-sheet` | Panel over the page, such as an action slide-over, notifications or filters on a phone | Empty | |
| `data-halogen-button` | Action trigger or panel button | `solid`, `outline`, `link`, `icon` or `badge` | |
| `data-halogen-badge` | Column or entry badge, status badge or tab count | Empty | |
| `data-halogen-color` | Color on the same element as a button, badge, toast or environment line hook | `primary`, `gray`, `success`, `warning`, `danger`, `info` or `custom:<name>` | |
| `data-halogen-form` | Form grid | Empty | |
| `data-halogen-field` | Wrapper around a field's label, control, helper text and error | Component name, such as `TextInput` or a custom field's name | `valid`, `invalid` |
| `data-halogen-table` | List region with its controls and pagination | Empty | |
| `data-halogen-table-header` | Table head | Empty | |
| `data-halogen-table-row` | Row for one record | Empty | `selected`, `unselected` |
| `data-halogen-table-cell` | Cell in a record's row | Column name, or empty for selection and actions | |
| `data-halogen-widget` | Widget including its heading | Widget name | |
| `data-halogen-stat` | One stat in a stats overview | Empty | |
| `data-halogen-chart-labels` | Each label on a chart's category axis, inside the chart's canvas | Empty | |
| `data-halogen-toast` | Toast notification | `success`, `warning`, `danger` or `info`, according to its status | |

### Chart labels

A chart reads the computed color, font and visibility of each category label when drawing the canvas.

```css
[data-halogen-chart-labels] {
    color: var(--foreground);
    font-weight: 500;
}
```
