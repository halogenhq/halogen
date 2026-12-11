---
title: Load a custom theme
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

Load a stylesheet that combines the panel's styles with your components' utilities. Use [panel branding](../panels/branding.md) for logo, colors, fonts and density before adding CSS.

## Generate the theme

```shell
laravel make:halogen-theme
```

The selected renderer supplies the theme entry and stylesheet import. The command also adds the panel registration when it can locate it, or prints the line to add.

The CSS entry, source scanning, token overrides and component styling are documented in Shared's [theme guide](../../shared/themes.md). Keep the renderer's base stylesheet import in that entry so replacing its output retains the panel's styles.

## Register the compiled stylesheet

Point the panel at a path in the application's public directory:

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

`Panel::theme` replaces the renderer's main `app.css`; additional stylesheets use `stylesheet`. The theme path must be a public URL path, and the compiled file must exist when the application starts.

## Build the theme

Build the entry into the registered destination:

```shell
npm install --save-dev tailwindcss @tailwindcss/cli @halogenhq/react
npx @tailwindcss/cli -i resources/css/halogen/theme.css -o public/build/halogen/theme.css --minify
```

Use the CLI's watch mode during development. The output includes utilities for both panel and application components, so rebuild when either changes. Add source locations for components outside the generated directories as described in Shared.

A deployment can build CSS in CI and carry it into the server artifact. A server using the prebuilt stylesheet needs no Node process. Deploy the exact file the panel registration names.

## Version the output

The server hashes local theme content and incorporates it into Inertia's asset version. A later visit detecting a changed version performs a full reload. Production caches local asset reads; debug mode reads development files again.

Keep the server artifact and its public files from the same release. A renamed file with an unchanged registration fails startup rather than silently reverting to another theme.

## Check the result

Inspect light and dark modes, supported densities, narrow containers, focus indicators and text contrast after rebuilding. Shared's [design tokens](../../shared/design-tokens.md) and [CSS hooks](../../shared/css-hooks.md) define the styling surface.

Server boot verifies the path and deployment file. It doesn't prove that custom CSS preserves readable contrast or keyboard focus.

## See also

- How-to: [Integrate custom fields](custom-components.md)
- Reference: [Asset modules](asset-modules.md)
- Explanation: [Declarations and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Frontend conformance](../../shared/frontend-conformance.md)
