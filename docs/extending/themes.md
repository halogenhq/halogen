---
title: Write a custom theme
description: Compile your components' Tailwind utilities with the panel's in one stylesheet, override the design tokens, and build with the panel's own primitives.
type: how-to
related:
  - extending/css-hooks
  - extending/custom-components
  - panels/branding
  - panels/colors
prerequisites:
  - core-concepts/frontend
filament: Custom themes
---

Style your own components with the same Tailwind utilities and design tokens as the panel, and change the panel's look beyond its brand colors and fonts.

Before you start: [Brand a panel](../panels/branding.md) sets the name, logo, colors, fonts and density in Rust, with no stylesheet of yours. Reach for a theme when your components need utilities of their own, or when you change the tokens themselves.

The renderer's stylesheet holds the Tailwind utilities that the renderer's own components use, and no others. Your [custom fields, columns and entries](custom-components.md), [custom elements](custom-elements.md), render hooks and pages need their utilities too. The custom theme is one Tailwind compile of the renderer's stylesheet and your components, which the panel loads in place of the renderer's own.

## Generate the theme

```shell
laravel make:halogen-theme
```

The command writes the theme's entry from the renderer's template, and loads the theme in the panel:

```css {title="resources/css/halogen/theme.css"}
@import '@halogenhq/react/app.css';

/* Your components and custom elements, whose classes Tailwind compiles beside Halogen's. */
@source '../../js/halogen';
@source '../../../public/halogen';
```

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

`@halogenhq/react/app.css` is the React renderer's whole stylesheet: Tailwind, the preset of `@halogenhq/core` that maps the design tokens to utilities and holds the patterns' CSS, the tokens themselves, and the renderer's components as a source, which Tailwind finds wherever npm installed the package. A renderer of another framework names its own stylesheet, which the template imports instead.

The import stays the entry's first rule. The stylesheet's first line declares the `ui-sdk` cascade layer, where the library under the React renderer's components keeps the little CSS they need. A layer declared first ranks below every later one, so each class of Halogen's and yours wins over that CSS, as long as nothing comes before the import.

## Build the theme

Install Tailwind's CLI beside the renderer's package, as the command prints, then compile the theme into the public directory:

```shell
npm install --save-dev tailwindcss @tailwindcss/cli @halogenhq/react
npx @tailwindcss/cli -i resources/css/halogen/theme.css -o public/build/halogen/theme.css --minify
```

Add `--watch` while you develop. Build it at each deploy, or commit the built file if your server runs without Node.

Rebuild the theme after each Halogen update, not only when your components change: it holds the classes of the renderer's components, which change with the renderer. The page loads the theme at its content hash, part of the panel's Inertia version, so a deploy that changes it reloads the pages that browsers hold open. The panel fails to boot when the theme's URL isn't a path of the public directory, or when the file is missing as the server starts.

## Compile your components' utilities

The renderer's stylesheet turns Tailwind's automatic source detection off, so the theme compiles the utilities of exactly the directories that its `@source` lines name:

| Directory | Holds |
|---|---|
| `resources/js/halogen` | The renderer's components, which a build bundles into an [asset module](asset-modules.md) |
| `public/halogen` | Custom elements, which the panel loads as they are |

These are where the generators write. Tailwind skips a directory that doesn't exist, so the theme builds before either holds a component. A component kept anywhere else needs an `@source` line of its own.

Your classes read the panel's variables: `bg-primary`, `text-muted-foreground`, `border-border` and `rounded-lg` follow the mode, the colors and the fonts, and the `dark:` variant follows the panel's theme. With every utility in one compile, Tailwind orders them as in any single stylesheet, so a plain class of yours never outranks a variant of the renderer's, such as the thicker border of a checked radio. A second stylesheet beside the renderer's would place its utilities later in the cascade, which is why the theme replaces the renderer's stylesheet rather than adding to it.

## Override the tokens

Every color, surface, line, font, radius, shadow, size and layer is a token: a CSS variable with one value for light mode and another for dark. Under its import, the theme may override any of them under `:root` and `.dark`:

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

The panel applies its [`colors`](../panels/colors.md) and fonts after the theme, so those win for the tokens they set. Change the brand color in Rust, where the panel derives every shade with its contrast checked, rather than in the theme.

:::warning
The default tokens give text a contrast of at least 4.5:1 with its background in both modes and densities, and every control's boundary and focus ring 3:1. A token you override loses that check: measure the contrast of what you change.
:::

## Use the panel's primitives

A React component builds with the components that the panel itself is built from, which `@halogenhq/react` exports, so it matches the panel in both modes, in its accent and in its density, with or without a theme. They are shadcn/ui's components in its `ui-sdk-nova` style, as the registry writes them, under their shadcn names and with their parts: `Alert`, `AlertDialog`, `Avatar`, `Badge`, `Breadcrumb`, `Button`, `Card`, `Checkbox`, `Collapsible`, `Combobox`, `Dialog`, `DropdownMenu`, `Field`, `Input`, `InputGroup`, `Label`, `Popover`, `RadioGroup`, `Select`, `Separator`, `Sheet`, `Skeleton`, `Switch`, `Table`, `Tabs`, `Textarea`, `ToggleGroup`, `Tooltip` and `Icon`.

Components that support element composition take `render`, as in `<Button render={<a href="/admin/products" />}>Products</Button>`. Compound components still need their roots, such as `Dialog` around `DialogContent`. Popovers, menus, selects, tooltips and dialogs open in the browser's top layer, so no ancestor's `overflow-hidden` clips them and no `z-index` has to lift them.

Above the primitives, the package exports the patterns that the panel's pages are composed of:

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

Lay a component out by its container's width with Tailwind's container queries, as the panel does. `useIsBelow('sm')` tells a component whether the window is narrower than a breakpoint, for the rare choice that the window decides, such as a sheet in place of a popover on a phone.

:::note
Never import `@ui-sdk/react` or `@ui-sdk/core` in a component. The import map has no entry for them, so such an import would load a second copy of UI SDK's core, which UI SDK forbids, and the template's build configuration fails it as the module loads. Compose what `@halogenhq/react` exports.
:::

A [custom element](custom-elements.md) can't use these React components. It builds its own markup, styled by the same tokens.

## Restyle a part of the panel

A theme may target the panel's own parts through its [CSS hooks](css-hooks.md), attributes whose names and places hold from one release to the next under every renderer:

```css {title="resources/css/halogen/theme.css"}
[data-halogen-page-header] h1 {
    font-family: var(--font-serif);
}
```

Target a hook rather than a renderer's class names or markup, which change with the renderer.

## See also

- Reference: [CSS hooks](css-hooks.md)
- How-to: [Brand a panel](../panels/branding.md)
- Reference: [Colors](../panels/colors.md)
- How-to: [Write a custom field, column or entry](custom-components.md)
