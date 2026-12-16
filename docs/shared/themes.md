---
title: "Build and style a theme"
description: Build a panel stylesheet from the renderer, scan application utilities and override tokens for both appearances.
type: how-to
related:
  - shared/design-tokens
  - shared/css-hooks
  - shared/accessibility
prerequisites:
  - shared/renderer-contract
---

A theme compiles the panel's stylesheet and your component utilities into one CSS file. Token overrides give custom content and built-in controls the same visual language.

Use the [edition theme guide](../rust/extending/themes.md) to generate the build script and attach the resulting stylesheet to the panel. The browser work below assumes that generated `build:theme` script and the React renderer.

## Import the renderer stylesheet

```css {title="resources/css/halogen/theme.css"}
@import '@halogenhq/react/app.css';

@source '../../js/halogen';
@source '../../../public/halogen';

:root {
    --radius: 0.75rem;
}

[data-halogen-page-header] h1 {
    font-family: var(--font-serif);
}
```

The import belongs first. It supplies the UI SDK layer ordering, Tailwind, core's preset and tokens, and the renderer's source scan. The panel separately links its fonts stylesheet.

The relative `@source` paths include application components and public custom elements. Adjust them to the files you actually ship. Avoid interpolated class names whose complete utility never appears in a scanned source.

## Override token roles

Set theme variables after the import. A color family includes solid, foreground, hover, subtle and text roles. Override the roles used by the components you style and inspect each state in light and dark appearance.

```css {title="resources/css/halogen/theme.css"}
@import '@halogenhq/react/app.css';
@source '../../js/halogen';

:root {
    --font-serif: Georgia, 'Times New Roman', serif;
    --section-gap: 2rem;
}

.dark {
    --section-gap: 2rem;
}
```

The examples are alternative whole theme entries. Keep a single renderer import in the application's chosen file. Panel branding may also set colors and fonts; verify the resulting cascade rather than maintaining independent values inside components.

[Design tokens](design-tokens.md) lists colors, densities, typography, layers and motion. Use `--control-h` and `--section-padding` so a nested comfortable table can retain its own density inside a compact panel.

## Compose panel primitives

Custom React content uses the exported primitives and patterns. Their utilities read the theme variables. Prefer `Section`, `PageHeader`, `Toolbar`, `Banner`, `DescriptionList` and `StatusBadge` where their behavior matches the region.

Use documented [CSS hooks](css-hooks.md) to select structural regions. Internal classes and `data-slot` values belong to the renderer. A render hook gives you markup you own when token or region styling isn't sufficient.

## Build the stylesheet

```shell
npm run build:theme
```

Deploy the generated CSS together with the application assets. A theme replaces the panel's main stylesheet, so it needs the full renderer import rather than only application overrides. Asset-module CSS can load after it for extension-specific rules; CSS layers and specificity still determine precedence.

## Verify appearance and interaction

Check light and dark, both densities, narrow containers, zoom and coarse-pointer targets. Keep text at 4.5:1 contrast and interactive boundaries and focus at 3:1 on their intended surfaces. Review disabled, hover, invalid and selected states as well as the resting page.

Reduced-motion rules and sticky focus offsets remain part of the theme. Changing animation or spacing must not hide focus, remove hit areas or trap content under headers. Run the frontend conformance workflow against the themed renderer and perform a keyboard pass on custom content.

## See also

- Reference: [Design tokens](design-tokens.md)
- Reference: [CSS hooks](css-hooks.md)
- Reference: [React patterns](javascript-react.md#patterns)
- Testing: [Frontend conformance](frontend-conformance.md)
