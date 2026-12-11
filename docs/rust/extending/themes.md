---
title: Write a custom theme
description: Compile your components' Tailwind utilities with the panel's in one stylesheet, override the design tokens, and build with the panel's own primitives.
type: how-to
related:
  - shared/css-hooks
  - extending/custom-components
  - panels/branding
  - panels/colors
prerequisites:
  - concepts/schema-and-renderers
filament: Custom themes
---

Compile your components' utilities with the panel's stylesheet and override its design tokens in a custom theme.

Before you start: use [Brand a panel](../panels/branding.md) for names, logos, colors, fonts and density configured in Rust. A theme supplies additional CSS and utilities.

## Generate the theme

```shell
laravel make:halogen-theme
```

The command writes an entry from the renderer's template:

```css {title="resources/css/halogen/theme.css"}
@import '@halogenhq/react/app.css';

/* Your components and custom elements, whose classes Tailwind compiles beside Halogen's. */
@source '../../js/halogen';
@source '../../../public/halogen';
```

It also loads the compiled stylesheet on the panel, or prints the registration if it can't insert it:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .theme("/build/halogen/theme.css")
}
# fn main() {}
```

The theme replaces the renderer's `app.css`. Its import brings in Tailwind, core's preset and tokens, and the renderer's component sources. Keep this import first: the React stylesheet declares the `ui-sdk` layer before the other layers, giving utilities precedence over the primitives' library CSS.

## Build the theme

```shell
npm install --save-dev tailwindcss @tailwindcss/cli @halogenhq/react
npx @tailwindcss/cli -i resources/css/halogen/theme.css -o public/build/halogen/theme.css --minify
```

Use `--watch` during development. Build for each deploy, or commit the output for builds without Node. Rebuild whenever Halogen or your components change, because the theme contains utilities for both.

The panel requires a public URL path and checks that the compiled file exists at startup. Its content hash joins Inertia's asset version, so a changed theme causes a reload on a subsequent version check.

## Compile your components' utilities

The renderer disables automatic source detection. The generated entry explicitly scans these directories for renderer components and [custom elements](custom-elements.md):

| Directory | Holds |
|---|---|
| `resources/js/halogen` | The renderer's components, which a build bundles into an [asset module](asset-modules.md) |
| `public/halogen` | Custom elements, which the panel loads as they are |

Add `@source` lines for components elsewhere. Missing directories are skipped, so the theme can build before you generate components.

Utilities such as `bg-primary`, `text-muted-foreground` and `border-border` read the inherited design tokens. The `dark:` variant follows the panel's mode. A single Tailwind compilation orders base and variant utilities together; this is why the theme replaces the renderer's stylesheet.

## Override the tokens

Place overrides below the import and source declarations:

```css {title="resources/css/halogen/theme.css"}
@import '@halogenhq/react/app.css';

@source '../../js/halogen';
@source '../../../public/halogen';

:root {
    --radius: 0.5rem;
    --card: oklch(0.99 0.004 260);
}

.dark {
    --card: oklch(0.2 0.01 260);
}
```

| Tokens | Examples |
|---|---|
| Colors, with shadcn/ui's names | `--background`, `--foreground`, `--primary`, `--muted-foreground`, `--border`, `--input`, `--ring`, `--card` |
| Halogen's colors | `--success`, `--warning`, `--danger`, `--info`, `--gray`, each with `-foreground`, `-hover`, `-subtle` and `-text`; `--inset`, `--border-strong` |
| Layout | `--page-padding`, `--region-gap`, `--section-gap`, `--section-padding`, `--field-gap-x`, `--field-gap-y`, `--content-width`, `--aside-width`, `--column-min` |
| Shell | `--topbar-height`, `--sidebar-width-open`, `--sidebar-width-rail` |
| Density | `--control-h`, `--control-h-sm`, `--control-h-lg`, `--hit`, `--row-h`, `--nav-item-h` |
| Shape and depth | `--radius`, `--elevation-xs` to `--elevation-lg` |
| Layers | `--layer-raised`, `--layer-sticky`, `--layer-shell`, `--layer-overlay`, `--layer-toast` |

Mode changes affect colors and shadows. Density and pointer type affect control sizes. The panel's generated brand colors and fonts are applied after the theme; configure those in Rust so the panel derives their shades and contrast.

:::warning
Changing tokens can reduce contrast. Check text against its background at 4.5:1, and control boundaries and focus rings at 3:1, in both modes and densities.
:::

## Use the panel's primitives

For React components, import the panel's primitives from `@halogenhq/react`. The package exports shadcn-style components and their parts, including `Button`, `InputGroup`, `Dialog`, `Select`, `Table`, `Tabs`, `Tooltip` and `Icon`.

Components supporting composition take `render`, for example `<Button render={<a href="/admin/products" />}>Products</Button>`. Compound parts still require their roots: place `DialogContent` inside `Dialog`. Popovers, menus, selects, tooltips and dialogs use the browser's top layer.

The package also exports page patterns:

| Pattern | Draws |
|---|---|
| `PageHeader` | Breadcrumbs, then a title and description beside the actions |
| `Section` | A region under a heading, as a card, a tighter card, or its content alone |
| `Toolbar` | A row of actions that moves what doesn't fit into a "More" menu |
| `ActionButton` | An action's button in one of the schema's colors |
| `FilterTrigger` | Filters behind one button that counts the active ones |
| `SelectionBar` | The bar that replaces a list's toolbar while records are selected |
| `EmptyState` | An icon, a heading, a description and an action, where a region holds nothing |
| `Banner` | A message across a region in a tone, read out as it appears when it warns |
| `DescriptionList` | Labels and their values, side by side once there's room |
| `StickyActionBar` | A form's buttons held at the bottom of the window |
| `StatusBadge` | A record's state in a color's subtle tint, with an icon |
| `ResponsiveDialog`, `ResponsiveDialogContent` | A dialog from the `sm` breakpoint up, and a sheet from the bottom below it |

Use container queries for layout within a region. Use `useIsBelow('sm')` only for a decision based on the window, such as presenting a dialog as a sheet.

:::note
Import primitives through `@halogenhq/react`. Direct imports from `@ui-sdk/react` or `@ui-sdk/core` have no import-map entries and fail to load with the generated extension build.
:::

Custom elements provide their own markup and can use the same tokens. React primitives require a React component.

## Restyle a part of the panel

Target [CSS hooks](../../shared/css-hooks.md) for the panel's structural regions:

```css {title="resources/css/halogen/theme.css"}
[data-halogen-page-header] h1 {
    font-family: var(--font-serif);
}
```

Renderer classes and internal markup aren't the styling contract. Hook attributes identify the corresponding region across renderers.

## See also

- Reference: [CSS hooks](../../shared/css-hooks.md)
- How-to: [Brand a panel](../panels/branding.md)
- Reference: [Colors](../panels/colors.md)
- How-to: [Write a custom field, column or entry](custom-components.md)
