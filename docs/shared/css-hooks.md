---
title: "CSS hooks"
description: Stable data attributes identifying panel regions, density scopes and chart labels for themes and browser checks.
type: reference
related:
  - shared/themes
  - shared/design-tokens
  - shared/renderer-contract
---

CSS hooks identify panel regions independently of a renderer's component tree. Match them in a theme when a token override alone can't express the change.

## Region hooks

| Attribute | Region | Value |
|---|---|---|
| `data-halogen-layout` | Layout root | Empty |
| `data-halogen-navigation` | Sidebar or top navigation | Empty |
| `data-halogen-sub-navigation` | Record or cluster sub-navigation | `start`, `end` or `top` |
| `data-halogen-page-header` | Page heading and actions | Empty |
| `data-halogen-table` | Whole table region, including controls and pagination | Empty |
| `data-halogen-form` | Form grid | Empty |
| `data-halogen-chart-labels` | Category-axis label | Empty |
| `data-halogen-density` | Layout or table density scope | `comfortable` or `compact` |

An empty hook is selected by presence, such as `[data-halogen-table]`. A valued hook can be selected by equality.

```css {title="resources/css/halogen/theme.css"}
[data-halogen-page-header] h1 {
    font-family: var(--font-serif);
}
```

The hook identifies a region, not every descendant's permanent markup. Keep selectors short and verify the result against each renderer you support.

## Density scopes

A table may choose a different density from its surrounding panel. Use inherited `--control-h`, `--row-h` and spacing tokens to follow the closest scope. An ancestor selector can still match a compact panel around a comfortable table, whereas inherited variables reflect the table's own setting.

```css {title="resources/css/halogen/theme.css"}
.stock-notice {
    min-block-size: var(--control-h);
    padding: var(--section-padding);
}
```

## Chart labels

A chart's category labels may depend on the request date. Screenshot checks can hide the marked text while preserving comparison of the chart marks:

```css {title="e2e/screenshots.css"}
[data-halogen-chart-labels] {
    visibility: hidden;
}
```

Apply such a rule only to the screenshot environment. Production charts need their labels and their accessible data representation.

## Selector boundaries

Renderer classes, `data-slot` values and internal primitive structure aren't shared CSS hooks. Use [render-hook places](render-hook-places.md) when you need markup you own. Use tokens for color, spacing, density and motion so nested regions keep their behavior.

Every renderer sets the same hooks on corresponding regions, including embedded tables and density overrides. Verify a theme in light and dark appearance, both densities and narrow containers.

## See also

- How-to: [Build a theme](themes.md)
- Reference: [Design tokens](design-tokens.md)
- Testing: [Frontend conformance](frontend-conformance.md)
