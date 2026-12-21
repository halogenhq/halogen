---
title: "CSS hooks"
description: Select panel parts and their states with the data-halogen-* attributes that every renderer provides for themes, plugins and browser checks.
type: reference
related:
  - extending/themes
  - shared/design-tokens
  - shared/renderer-contract
  - shared/frontend-conformance
  - shared/support-policy
---

Use a CSS hook to style a specific part of the panel when a [design token](design-tokens.md) can't express the change.

## How a hook is written

| To select | Example |
|---|---|
| A part marked by an empty attribute | `[data-halogen-sidebar]` |
| A named widget | `[data-halogen-widget='latest-orders']` |
| A built-in color | `[data-halogen-color='success']` |
| A color the panel registers | `[data-halogen-color='custom:teal']` |
| A part in a particular state | `[data-halogen-section][data-halogen-state='collapsed']` |

Every renderer puts the same `data-halogen-*` hooks on these parts. Together with the design tokens they are the [theme contract](../extending/themes.md#the-theme-contract), so a packaged theme selects these attributes, the root and `.dark`, and nothing else.

Match the hook and its state on the same element. A space between the selectors would match a descendant with a state of its own.

This theme gives the active navigation item more weight and displays the text of solid danger buttons in uppercase.

```css {title="resources/css/halogen/theme.css"}
[data-halogen-navigation-item][data-halogen-state='active'] {
    font-weight: 600;
}

[data-halogen-button='solid'][data-halogen-color='danger'] {
    text-transform: uppercase;
}
```

## Shell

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

## Content

| Attribute | Part | Value | States |
|---|---|---|---|
| `data-halogen-page-header` | Page heading and actions | Empty | |
| `data-halogen-section` | Section of a form, infolist, modal or the profile page | Empty | `expanded`, `collapsed` |
| `data-halogen-card` | Card around fields, entries, a widget, a stat or guest page content | Empty | |
| `data-halogen-tabs` | Tabs for a list or a record's relation managers | Empty | |
| `data-halogen-tab` | Individual tab | Tab name | `active`, `inactive` |
| `data-halogen-empty-state` | Empty state of a list or widget with no records | Empty | |
| `data-halogen-modal` | Dialog, including an action modal or confirmation | Empty | |
| `data-halogen-sheet` | Panel over the page, such as an action slide-over, notifications or filters on a phone | Empty | |

## Actions and status

| Attribute | Part | Value |
|---|---|---|
| `data-halogen-button` | Action trigger or panel button | `solid`, `outline`, `link`, `icon` or `badge` |
| `data-halogen-badge` | Column or entry badge, status badge or tab count | Empty |
| `data-halogen-color` | Color on the same element as a button, badge, toast or environment line hook | `primary`, `gray`, `success`, `warning`, `danger`, `info` or `custom:<name>` |

Select an action's view with `data-halogen-button`. The action can specify its view or take the default for its location. A row action normally appears as a `link`, while a page header uses `solid` or `outline` buttons.

The color hook uses the schema value. Registered colors keep the `custom:` prefix so their names stay distinct from the six built-in colors. Column, entry and status badges carry the color hook even when they use the default `gray`.

Buttons, links and tab counts without a color use neutral tones and omit the color hook. An untinted toast also omits it. To style only neutral links, including row actions, use `[data-halogen-button='link']:not([data-halogen-color])`.

## Forms and tables

| Attribute | Part | Value | States |
|---|---|---|---|
| `data-halogen-form` | Form grid | Empty | |
| `data-halogen-field` | Wrapper around a field's label, control, helper text and error | Component name, such as `TextInput` or a custom field's name | `valid`, `invalid` |
| `data-halogen-table` | List region with its controls and pagination | Empty | |
| `data-halogen-table-header` | Table head | Empty | |
| `data-halogen-table-row` | Row for one record | Empty | `selected`, `unselected` |
| `data-halogen-table-cell` | Cell in a record's row | Column name, or empty for selection and actions | |

A field has the `invalid` state while it displays an error from its rules or a failed save. Otherwise it has the `valid` state.

## Widgets and notifications

| Attribute | Part | Value |
|---|---|---|
| `data-halogen-widget` | Widget including its heading | Widget name |
| `data-halogen-stat` | One stat in a stats overview | Empty |
| `data-halogen-chart-labels` | Each label on a chart's category axis, inside the chart's canvas | Empty |
| `data-halogen-toast` | Toast notification | `success`, `warning`, `danger` or `info`, according to its status |

A chart draws on a canvas, which CSS doesn't reach. The canvas holds an element for each label of its category axis, and the drawing writes each label in its element's color, font and visibility. A rule for this hook restyles the labels that the chart draws.

A trend chart can show different dates each day. To compare the plotted marks across screenshots, hide the category labels in the screenshot stylesheet. The chart leaves them out of the drawing and keeps their room.

```css {title="e2e/screenshots.css"}
[data-halogen-chart-labels] {
    visibility: hidden;
}
```

Keep that rule out of the panel theme. Readers need the labels to interpret the chart, and assistive technology reads the chart's table of values.

## Density scopes

A comfortable table can sit inside a compact panel. In that table, an ancestor selector such as `[data-halogen-density='compact']` still matches the outer panel. Use inherited [density tokens](design-tokens.md#density) such as `--control-h`, `--row-h` and the spacing tokens to follow the closest scope. This rule styles a class of the application's own component:

```css {title="resources/css/halogen/theme.css"}
.stock-notice {
    min-block-size: var(--control-h);
    padding: var(--section-padding);
}
```

## Why the state has its own attribute

Each renderer can use components with their own state attributes. UI SDK uses `data-open`, `data-pressed` and `data-disabled`. The registry's sidebar uses `data-state`. Those attributes can change when the renderer replaces a component.

Select `data-halogen-state` alongside the part's hook. Every renderer uses the same words for that part's states, even when the underlying components differ.

## The stability rule

The [support policy](support-policy.md#what-plugins-and-themes-rely-on) covers hook names, values and states. The hooks on this page belong to [version 2 of the theme contract](support-policy.md#the-theme-contracts-version), which a minor release can extend. Renaming or removing one starts the next version, and a panel refuses a packaged theme for a version that it doesn't draw.

**Before 1.0**, a minor release can start a version, without overlap or alias. Check the release's [upgrade guide](../rust/upgrade/index.md) for replacements before you update your selectors.

**From 1.0**, renames and removals wait for a major release. A rename gives you one minor release of overlap, in which every renderer sets both names. For a removal, that minor names the replacement.

The renderer controls element names and order, classes and `data-slot` values. Use [render hook places](../extending/render-hooks.md#places) to insert markup you own. Use tokens for color, spacing, density and motion so nested scopes retain their settings.

## How the hooks are checked

The [frontend conformance suite](frontend-conformance.md) checks each schema corpus case a renderer draws. It reports missing hooks on forms, fields, tables, headers, rows, cells, tabs, empty states, widgets and stats. It also rejects unknown `data-halogen-*` attributes and invalid values or states. For example, a custom color needs the `custom:` prefix followed by a kebab-case name.

The browser suite checks the shell's hooks and states on The Forge. Its selector lint restricts CSS selectors for panel markup to these hooks. Test your theme in light and dark appearances, at both densities and in narrow containers.

## See also

- [Build a theme](../extending/themes.md#style) (how-to)
- [Design tokens](design-tokens.md) (reference)
- [Renderer contract](renderer-contract.md) (reference)
- [Frontend conformance](frontend-conformance.md) (testing)
