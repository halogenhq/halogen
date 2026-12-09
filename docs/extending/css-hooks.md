---
title: CSS hooks
description: The data-halogen attributes that mark the panel's layout, navigation, headers, tables, forms, charts and density, stable across releases and renderers.
type: reference
related:
  - extending/themes
  - extending/renderer-contract
  - testing/browser-tests
prerequisites:
  - extending/themes
---

The panel marks its main parts with `data-halogen-*` attributes, whose names and places hold from one release to the next and under every renderer, so a [theme](themes.md) or a test can target them without relying on a renderer's markup.

```css {title="resources/css/halogen/theme.css"}
[data-halogen-page-header] h1 {
    font-family: var(--font-serif);
}
```

## Hooks

| Attribute | Marks | Value |
|---|---|---|
| `data-halogen-layout` | The root of the layout, around the sidebar and the page | Empty |
| `data-halogen-density` | The layout's root, and a table whose rows have a density of their own | `comfortable` or `compact` |
| `data-halogen-navigation` | The navigation, in the sidebar or the top bar | Empty |
| `data-halogen-sub-navigation` | The sub-navigation of a record's or a cluster's pages | `start`, `end` or `top`, its position |
| `data-halogen-page-header` | A page's header: its heading, with the header actions | Empty |
| `data-halogen-table` | A table with its tabs, search, filters and pagination: a resource's list, a relation manager's, a table widget's or a schema page's | Empty |
| `data-halogen-form` | A form's grid of fields | Empty |
| `data-halogen-chart-labels` | Each label along a [chart](../dashboards-and-widgets/charts.md)'s category axis: a trend's buckets, a partition's groups, the points around a radar | Empty |

Match an empty attribute by its presence, as `[data-halogen-table]`, and one with a value by the value, as `[data-halogen-density='compact']`.

## `data-halogen-density`

`Panel::density` sets it on the layout's root, and the density tokens take their values under it: `--control-h`, `--row-h`, `--nav-item-h` and the others. Your own components follow the density when they size themselves with those tokens. A table carries its own value, which each user picks in the table's column manager, and the tokens inside it take the table's values, since CSS variables inherit from the closest element that sets them. Size with the tokens rather than with a selector on the attribute when that difference matters: a selector matches any marked ancestor, the layout's included.

```css {title="resources/css/halogen/theme.css"}
[data-halogen-density='compact'] .stock-alerts-notice {
    padding-block: 0.25rem;
}
```

## `data-halogen-chart-labels`

A chart's axis labels are often dates counted back from today, which change from one run of a screenshot test to the next. Hide them in the test's stylesheet rather than masking the whole chart:

```css {title="e2e/screenshots.css"}
[data-halogen-chart-labels] {
    visibility: hidden;
}
```

[Test in a browser](../testing/browser-tests.md) shows where such a stylesheet goes.

## What isn't a hook

Class names, `data-slot` attributes, element structure and the attributes of the renderer's primitives belong to the renderer, and change when it does. A rule that targets them may break on an update, and never applies under another renderer. Target a hook, or a [render hook](render-hooks.md) place where you add markup of your own.

## The renderer's side

Every renderer sets these attributes at the same places, as part of [the renderer contract](renderer-contract.md#what-a-renderer-draws). The reference app's browser tests check them under each renderer.

## See also

- How-to: [Write a custom theme](themes.md)
- Reference: [The renderer contract](renderer-contract.md)
- How-to: [Test in a browser](../testing/browser-tests.md)
