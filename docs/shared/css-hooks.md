---
title: "CSS hooks"
description: The frozen data-halogen-* attributes that name the panel's parts and their states, for themes, plugins and browser checks, in every renderer.
type: reference
related:
  - shared/themes
  - shared/design-tokens
  - shared/renderer-contract
  - shared/frontend-conformance
---

CSS hooks are the `data-halogen-*` attributes that name the parts of the panel a theme restyles: the sidebar, a navigation item, a section, a button of a color, a table's rows. Every renderer sets the same hooks on the same parts, so a theme that selects them keeps working when the renderer's markup changes. Use them when a [design token](design-tokens.md) can't express the change.

```css {title="resources/css/halogen/theme.css"}
[data-halogen-navigation-item][data-halogen-state='active'] {
    font-weight: 600;
}

[data-halogen-button='solid'][data-halogen-color='danger'] {
    text-transform: uppercase;
}
```

## How a hook is written

A hook with an empty value marks its part by its presence, such as `[data-halogen-sidebar]`. A hook with a value says which one the part is, such as `[data-halogen-widget='latest-orders']` or `[data-halogen-color='success']`, and is selected by equality.

A part that changes state carries `data-halogen-state` beside its hook, with the values that its row below lists. Select the state on the part's own element, as `[data-halogen-section][data-halogen-state='collapsed']`, since a part's children may be parts with states of their own.

## Shell

| Attribute | Part | Value | States |
|---|---|---|---|
| `data-halogen-shell` | The placeholder that the server paints before the renderer starts | `app` or `auth` | |
| `data-halogen-layout` | The panel's layout around every page | Empty | |
| `data-halogen-density` | A layout's or a table's density scope | `comfortable` or `compact` | |
| `data-halogen-sidebar` | The sidebar, docked or over the page | Empty | `expanded`, `collapsed` |
| `data-halogen-topbar` | The bar above the page | Empty | |
| `data-halogen-navigation` | The sidebar's or the topbar's navigation | Empty | |
| `data-halogen-navigation-group` | A group of navigation items | Empty | `expanded`, `collapsed` in the sidebar |
| `data-halogen-navigation-item` | A navigation item, and each of its children | Empty | `active`, `inactive` |
| `data-halogen-sub-navigation` | A record's or a cluster's sub-navigation | `start`, `end` or `top` | |
| `data-halogen-user-menu` | The user menu's trigger | Empty | `open`, `closed` |
| `data-halogen-breadcrumbs` | The breadcrumbs | Empty | |
| `data-halogen-auth-card` | The card of the login page and the other guest pages | Empty | |

## Content

| Attribute | Part | Value | States |
|---|---|---|---|
| `data-halogen-page-header` | A page's heading and its actions | Empty | |
| `data-halogen-section` | A section of a form, an infolist or a modal | Empty | `expanded`, `collapsed` |
| `data-halogen-card` | A card: a page's card of fields or entries, a widget's, a stat's and the guest pages' | Empty | |
| `data-halogen-tabs` | A list of tabs: a list page's and a record's relation managers' | Empty | |
| `data-halogen-tab` | One tab | The tab's name | `active`, `inactive` |
| `data-halogen-empty-state` | What a list or a widget shows without records | Empty | |
| `data-halogen-modal` | A dialog: an action's modal and every confirmation | Empty | |
| `data-halogen-sheet` | A panel that slides over the page: an action's slide-over, the notifications and the filters on a phone | Empty | |

## Actions and status

| Attribute | Part | Value |
|---|---|---|
| `data-halogen-button` | An action's trigger or a button of the panel | `solid`, `outline`, `ghost`, `link`, `icon` or `badge` |
| `data-halogen-badge` | A badge: a column's or an entry's, a status, and a tab's count | Empty |
| `data-halogen-color` | The color that a button, a badge or a toast is drawn in, beside its hook | `primary`, `gray`, `success`, `warning`, `danger` or `info` |

`data-halogen-color` names the color a part is drawn in. A link is drawn in `primary` and a badge in `gray` unless they set a color, so they always carry one; a button without a color, a tab's count without one and a toast without a tint carry none.

## Forms and tables

| Attribute | Part | Value | States |
|---|---|---|---|
| `data-halogen-form` | A form's grid | Empty | |
| `data-halogen-field` | A field's wrapper: its label, control, helper text and error | The field's component, such as `TextInput` or a custom field's name | `valid`, `invalid` |
| `data-halogen-table` | A list's whole region, with its controls and pagination | Empty | |
| `data-halogen-table-header` | A table's head | Empty | |
| `data-halogen-table-row` | A record's row | Empty | `selected`, `unselected` |
| `data-halogen-table-cell` | A record's cell | The column's name, or empty for the selection and the actions | |

A field is `invalid` while it shows an error, from a failed save or from its own rules, and `valid` otherwise.

## Widgets and notifications

| Attribute | Part | Value |
|---|---|---|
| `data-halogen-widget` | A widget, with its heading | The widget's name |
| `data-halogen-stat` | One stat of a stats overview | Empty |
| `data-halogen-chart-labels` | A chart's category-axis label | Empty |
| `data-halogen-toast` | A toast | Its status: `success`, `warning`, `danger` or `info` |

A chart's category labels may follow the date of the request. A screenshot check can hide them and still compare the chart's marks:

```css {title="e2e/screenshots.css"}
[data-halogen-chart-labels] {
    visibility: hidden;
}
```

Keep that rule to the screenshot environment: the panel's charts need their labels, and their table for assistive technology.

## Density scopes

A table may set a density other than its panel's. Read the inherited `--control-h`, `--row-h` and spacing tokens to follow the closest scope: an ancestor selector such as `[data-halogen-density='compact']` still matches a compact panel around a comfortable table, while the tokens carry the table's own setting.

```css {title="resources/css/halogen/theme.css"}
.stock-notice {
    min-block-size: var(--control-h);
    padding: var(--section-padding);
}
```

## Why the state has its own attribute

A renderer draws on components that set state attributes of their own: UI SDK marks its parts with `data-open`, `data-pressed` and `data-disabled`, and the registry's sidebar sets `data-state` to its own words. Those belong to the component and change with it, so Halogen names its states in `data-halogen-state`, which no component sets, with one set of words per kind of part in every renderer. A theme that selects `data-state` or `data-slot` reads one renderer's components, which a renderer's update may change.

## The stability rule

The hooks are part of what [plugins and themes rely on](../rust/getting-started/compatibility.md#what-plugins-and-themes-rely-on). A hook, a value or a state joins in a minor release. A rename or a removal waits for a major release, after a minor release that sets the old name and the new one side by side, so that a theme can move to the new name before the old one goes.

Everything else of a renderer's markup is its own: its classes, its `data-slot` values, its element names and the order of its elements. Use [render-hook places](render-hook-places.md) for markup you own, and tokens for color, spacing, density and motion, so nested scopes keep their settings.

## How the hooks are checked

The [frontend conformance suite](frontend-conformance.md) checks the hooks in every case of the schema corpus that a renderer draws. It fails when a form's fields, a list's header, rows and cells, its tabs and its empty state, or a widget and its stats go without their hook, and when the page carries a `data-halogen-*` attribute that isn't a hook in these tables, or a value or a state that its hook doesn't take. The browser suite checks the shell's hooks and their states on The Forge, and its selector lint lets a scenario select the panel's markup by these hooks alone.

Check a theme in the light and the dark appearance, in both densities and in narrow containers.

## See also

- How-to: [Build a theme](themes.md)
- Reference: [Design tokens](design-tokens.md)
- Reference: [Renderer contract](renderer-contract.md)
- Testing: [Frontend conformance](frontend-conformance.md)
