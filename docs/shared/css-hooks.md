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

CSS hooks identify the panel parts a theme can restyle, such as navigation items, sections, buttons and table rows. Every renderer sets the same `data-halogen-*` attributes on those parts, so your selectors survive changes to a renderer's markup. Reach for a hook when a [design token](design-tokens.md) can't express the change.

```css {title="resources/css/halogen/theme.css"}
[data-halogen-navigation-item][data-halogen-state='active'] {
    font-weight: 600;
}

[data-halogen-button='solid'][data-halogen-color='danger'] {
    text-transform: uppercase;
}
```

## How a hook is written

A hook with an empty value marks a part by its presence: `[data-halogen-sidebar]`. A hook with a value says which part it is, and you select it by equality: `[data-halogen-widget='latest-orders']`, `[data-halogen-color='success']` or, for a color the panel registers, `[data-halogen-color='custom:teal']`.

A part that has state carries `data-halogen-state` beside its hook, and the tables below list the states each part allows. Select the state on the part's own element, as in `[data-halogen-section][data-halogen-state='collapsed']`, since its children can have states of their own.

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

`data-halogen-button` names an action trigger's view, as the action sets it or its place shows it: an action in a table's row is a `link`, one in a page's header a `solid` or `outline` button. Restyle a view through its value rather than through the renderer's classes.

`data-halogen-color` names the color a part is drawn in, with the value the schema gives it. A registered color keeps its prefix, as `custom:teal`, so its name never collides with one of the six. A badge without a color is drawn in gray, so every badge carries the attribute, `gray` included. A button, a link or a tab count without a color is drawn in the panel's neutral tones and omits the attribute, as does a toast without a tint. Select `[data-halogen-button='link']:not([data-halogen-color])` to restyle the neutral links alone, such as a row's actions.

## Forms and tables

| Attribute | Part | Value | States |
|---|---|---|---|
| `data-halogen-form` | A form's grid | Empty | |
| `data-halogen-field` | A field's wrapper, including its label, control, helper text and error | The component name, such as `TextInput` or a custom field's name | `valid`, `invalid` |
| `data-halogen-table` | A list's region, including controls and pagination | Empty | |
| `data-halogen-table-header` | A table's head | Empty | |
| `data-halogen-table-row` | A record's row | Empty | `selected`, `unselected` |
| `data-halogen-table-cell` | A record's cell | The column name, or empty for selection and actions | |

A field is `invalid` while it shows an error from a failed save or from its own rules, and `valid` otherwise.

## Widgets and notifications

| Attribute | Part | Value |
|---|---|---|
| `data-halogen-widget` | A widget and its heading | The widget's name |
| `data-halogen-stat` | One stat in a stats overview | Empty |
| `data-halogen-chart-labels` | A chart's category-axis label | Empty |
| `data-halogen-toast` | A toast | Its status: `success`, `warning`, `danger` or `info` |

A chart's category labels can depend on the day of the request. A screenshot check can hide them while it compares the chart's marks:

```css {title="e2e/screenshots.css"}
[data-halogen-chart-labels] {
    visibility: hidden;
}
```

Keep this rule in the screenshot environment alone: panel users need the chart's labels, and assistive technology its table.

## Density scopes

A table can use a different density from its panel. Read the inherited `--control-h`, `--row-h` and spacing tokens to follow the closest scope. An ancestor selector such as `[data-halogen-density='compact']` still matches a compact panel around a comfortable table, while the tokens carry the table's own setting.

```css {title="resources/css/halogen/theme.css"}
.stock-notice {
    min-block-size: var(--control-h);
    padding: var(--section-padding);
}
```

## Why the state has its own attribute

A renderer's components have state attributes of their own. UI SDK uses `data-open`, `data-pressed` and `data-disabled`, and the registry's sidebar has its own `data-state` values. Those attributes belong to the component and can change with it.

Halogen sets `data-halogen-state`, with the same words for each kind of part in every renderer. A theme that selects `data-state` or `data-slot` depends on one renderer's components and can break when they change.

## The stability rule

The [support policy](support-policy.md#what-plugins-and-themes-rely-on) covers CSS hooks with the other surfaces that plugins and themes rely on. A minor release can add a hook, a value or a state. A rename or a removal waits for a major release, with one minor release of overlap before a rename takes effect; before 1.0, that transition can span two successive minor releases.

The renderer owns the rest of its markup: classes, `data-slot` values, element names and element order. Use [render-hook places](render-hook-places.md) for markup you own, and tokens for color, spacing, density and motion, so that nested scopes keep their settings.

## How the hooks are checked

The [frontend conformance suite](frontend-conformance.md) checks the hooks on every schema corpus case a renderer draws. It fails on a missing hook on a field, a table header, a row, a cell, a tab, an empty state, a widget or a stat. It also fails on an unknown `data-halogen-*` attribute, and on a value or a state outside these tables, such as a `data-halogen-color` that is neither one of the six nor a kebab-case `custom:<name>`.

The browser suite checks the shell's hooks and states on The Forge, and its selector lint lets a scenario select panel markup through these hooks alone. Check a theme in the light and dark appearances, in both densities and in narrow containers.

## See also

- How-to: [Build a theme](themes.md)
- Reference: [Design tokens](design-tokens.md)
- Reference: [Renderer contract](renderer-contract.md)
- Testing: [Frontend conformance](frontend-conformance.md)
