---
title: "CSS hooks"
description: The data-halogen-* attributes that identify panel parts and states for themes, plugins and browser checks across renderers.
type: reference
related:
  - shared/themes
  - shared/design-tokens
  - shared/renderer-contract
  - shared/frontend-conformance
---

CSS hooks identify the panel parts a theme can restyle, such as navigation items, sections, buttons and table rows. Every renderer sets the same `data-halogen-*` attributes on those parts, so selectors survive changes to the renderer's markup. Use a hook when a [design token](design-tokens.md) can't express the change.

```css {title="resources/css/halogen/theme.css"}
[data-halogen-navigation-item][data-halogen-state='active'] {
    font-weight: 600;
}

[data-halogen-button='solid'][data-halogen-color='danger'] {
    text-transform: uppercase;
}
```

## How a hook is written

An empty-valued hook marks a part by its presence: `[data-halogen-sidebar]`. A valued hook identifies which part it is, selected by equality: `[data-halogen-widget='latest-orders']`, `[data-halogen-color='success']` or, for a color the panel registers, `[data-halogen-color='custom:teal']`.

Parts with state carry `data-halogen-state` beside their hook. The tables list each part's allowed states. Select state on that part's own element, as in `[data-halogen-section][data-halogen-state='collapsed']`; its children can have independent states.

## Shell

| Attribute | Part | Value | States |
|---|---|---|---|
| `data-halogen-shell` | The server's placeholder before the renderer starts | `app` or `auth` | |
| `data-halogen-layout` | The panel layout around each page | Empty | |
| `data-halogen-density` | A layout's or table's density scope | `comfortable` or `compact` | |
| `data-halogen-sidebar` | The sidebar, docked or over the page | Empty | `expanded`, `collapsed` |
| `data-halogen-topbar` | The bar above the page | Empty | |
| `data-halogen-navigation` | Sidebar or topbar navigation | Empty | |
| `data-halogen-navigation-group` | A navigation group | Empty | `expanded`, `collapsed` in the sidebar |
| `data-halogen-navigation-item` | A navigation item, including each child item | Empty | `active`, `inactive` |
| `data-halogen-sub-navigation` | Record or cluster sub-navigation | `start`, `end` or `top` | |
| `data-halogen-user-menu` | The user menu trigger | Empty | `open`, `closed` |
| `data-halogen-breadcrumbs` | The breadcrumbs | Empty | |
| `data-halogen-auth-card` | The card on login and other guest pages | Empty | |

## Content

| Attribute | Part | Value | States |
|---|---|---|---|
| `data-halogen-page-header` | A page's heading and actions | Empty | |
| `data-halogen-section` | A section in a form, infolist or modal | Empty | `expanded`, `collapsed` |
| `data-halogen-card` | A card of fields or entries, a widget, a stat or a guest page | Empty | |
| `data-halogen-tabs` | Tabs on a list page or among a record's relation managers | Empty | |
| `data-halogen-tab` | One tab | The tab's name | `active`, `inactive` |
| `data-halogen-empty-state` | A list or widget without records | Empty | |
| `data-halogen-modal` | A dialog, including action modals and confirmations | Empty | |
| `data-halogen-sheet` | A panel over the page, including action slide-overs, notifications and filters on phones | Empty | |

## Actions and status

| Attribute | Part | Value |
|---|---|---|
| `data-halogen-button` | An action trigger or panel button | `solid`, `outline`, `ghost`, `link`, `icon` or `badge` |
| `data-halogen-badge` | A column or entry badge, a status or a tab count | Empty |
| `data-halogen-color` | The color of a button, badge or toast, beside its hook | `primary`, `gray`, `success`, `warning`, `danger`, `info`, or `custom:<name>` for a color the panel registers |

`data-halogen-color` identifies the color used to draw the part, with the value the schema gives it. A registered color keeps its prefix, as `custom:teal`, so its name never collides with one of the six. Links default to `primary` and badges to `gray`, so both carry a color. Buttons and tab counts without a color, and toasts without a tint, omit the attribute.

## Forms and tables

| Attribute | Part | Value | States |
|---|---|---|---|
| `data-halogen-form` | A form's grid | Empty | |
| `data-halogen-field` | A field's wrapper, including its label, control, helper text and error | The component name, such as `TextInput` or a custom field's name | `valid`, `invalid` |
| `data-halogen-table` | A list's region, including controls and pagination | Empty | |
| `data-halogen-table-header` | A table's head | Empty | |
| `data-halogen-table-row` | A record's row | Empty | `selected`, `unselected` |
| `data-halogen-table-cell` | A record's cell | The column name, or empty for selection and actions | |

A field is `invalid` while it displays an error from a failed save or its own rules. Otherwise, it is `valid`.

## Widgets and notifications

| Attribute | Part | Value |
|---|---|---|
| `data-halogen-widget` | A widget and its heading | The widget's name |
| `data-halogen-stat` | One stat in a stats overview | Empty |
| `data-halogen-chart-labels` | A chart's category-axis label | Empty |
| `data-halogen-toast` | A toast | Its status: `success`, `warning`, `danger` or `info` |

Chart category labels can depend on the request date. Screenshot checks can hide the labels while comparing the chart's marks:

```css {title="e2e/screenshots.css"}
[data-halogen-chart-labels] {
    visibility: hidden;
}
```

Keep this rule in the screenshot environment. Panel users need the chart's labels and its table for assistive technology.

## Density scopes

A table can use a different density from its panel. Read inherited `--control-h`, `--row-h` and spacing tokens to follow the closest scope. An ancestor selector such as `[data-halogen-density='compact']` still matches a compact panel surrounding a comfortable table. The tokens carry the table's setting.

```css {title="resources/css/halogen/theme.css"}
.stock-notice {
    min-block-size: var(--control-h);
    padding: var(--section-padding);
}
```

## Why the state has its own attribute

Renderer components have their own state attributes. UI SDK uses `data-open`, `data-pressed` and `data-disabled`; the registry's sidebar has its own `data-state` values. Those attributes belong to the component and can change with it.

Halogen uses `data-halogen-state` with the same words for each kind of part across renderers. Themes that select `data-state` or `data-slot` depend on one renderer's components and can break when those components change.

## The stability rule

The [support policy](support-policy.md#what-plugins-and-themes-rely-on) covers CSS hooks alongside the other surfaces plugins and themes rely on. A hook, value or state can be added in a minor release. Renames and removals wait for a major release, with one minor of overlap before a rename takes effect. Before 1.0, that transition can span two successive minor releases.

The renderer owns the rest of its markup: classes, `data-slot` values, element names and element order. Use [render-hook places](render-hook-places.md) for markup you own. Use tokens for color, spacing, density and motion so nested scopes retain their settings.

## How the hooks are checked

The [frontend conformance suite](frontend-conformance.md) checks hooks on every schema corpus case a renderer draws. It rejects missing hooks on fields, table headers, rows, cells, tabs, empty states, widgets and stats. It also rejects unknown `data-halogen-*` attributes and values or states outside these tables, including a `data-halogen-color` that isn't one of the six or a kebab-case `custom:<name>`.

The browser suite checks shell hooks and states on The Forge. Its selector lint permits panel markup selectors only through these hooks. Check themes in light and dark appearances, both densities and narrow containers.

## See also

- How-to: [Build a theme](themes.md)
- Reference: [Design tokens](design-tokens.md)
- Reference: [Renderer contract](renderer-contract.md)
- Testing: [Frontend conformance](frontend-conformance.md)
