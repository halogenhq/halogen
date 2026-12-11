---
title: CSS hooks
description: The data-halogen attributes that mark the panel's layout, navigation, headers, tables, forms, charts and density, stable across releases and renderers.
type: reference
related:
  - extending/themes
  - extending/renderer-integration
  - testing/browser-tests
prerequisites:
  - extending/themes
---

CSS hooks identify panel regions with `data-halogen-*` attributes shared by every renderer.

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
| `data-halogen-chart-labels` | Each label along a [chart](../rust/widgets/charts.md)'s category axis: a trend's buckets, a partition's groups, the points around a radar | Empty |

Match an empty attribute by presence, such as `[data-halogen-table]`. Match a valued attribute with a selector such as `[data-halogen-density='compact']`.

Use a hook in a theme to select a structural region:

```css {title="resources/css/halogen/theme.css"}
[data-halogen-page-header] h1 {
    font-family: var(--font-serif);
}
```

## `data-halogen-density`

The layout root carries `Panel::density`. A table can carry the user's own density choice from its column manager. Tokens such as `--control-h`, `--row-h` and `--nav-item-h` inherit from the closest density scope.

Size components with those tokens to respect nested table settings:

```css {title="resources/css/halogen/theme.css"}
.stock-alerts-notice {
    min-block-size: var(--control-h);
}
```

An ancestor selector for compact density can still match the layout when a nested table is comfortable. Inherited tokens reflect the nearer scope.

## `data-halogen-chart-labels`

Chart labels can contain dates relative to the test run. Hide the marked labels in screenshot tests to retain comparison of the chart itself:

```css {title="e2e/screenshots.css"}
[data-halogen-chart-labels] {
    visibility: hidden;
}
```

[Test in a browser](../rust/testing/browser-tests.md) explains how to load test styles.

## What isn't a hook

Classes, `data-slot` attributes and primitive markup belong to the renderer. Depending on them ties CSS to that implementation. Use a documented hook for panel regions or a [render hook](../rust/extending/render-hooks.md) to insert markup you control.

## The renderer's side

Set every hook on its corresponding region, including density scopes and chart labels. These attributes form part of [the renderer contract](../rust/extending/renderer-integration.md) and the reference app's browser checks.

## See also

- How-to: [Write a custom theme](../rust/extending/themes.md)
- Reference: [The renderer contract](../rust/extending/renderer-integration.md)
- How-to: [Test in a browser](../rust/testing/browser-tests.md)
