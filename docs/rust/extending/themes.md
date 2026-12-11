---
title: Load a custom theme
description: Layer a theme crate over the panel's renderer, compile your components' utilities into the panel's stylesheet, or publish a theme of your own.
type: how-to
related:
  - shared/themes
  - shared/design-tokens
  - shared/css-hooks
  - panels/colors
  - extending/custom-components
prerequisites:
  - concepts/schema-and-renderers
filament: Custom themes
---

A panel's look comes in three layers, which the page applies in this order:

1. The renderer's stylesheet, or a custom theme that you compile from it with your components' utilities.
2. The theme crates that `Panel::theme_preset` layers over it, in the order the panel adds them.
3. The panel's own [colors](../panels/colors.md) and fonts from [branding](../panels/branding.md).

Each layer overrides the [design tokens](../../shared/design-tokens.md) of the one before it, so a theme crate restyles every built-in page and your own components alike, in light and dark mode.

## Layer a theme crate

A theme crate exports a type that implements `halogen::Theme`. Add the crate, then name the type on the panel:

```shell
cargo add acme-halogen-soft-theme
```

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# mod acme_halogen_soft_theme {
#     use halogen::Theme;
#     use laravel::embed::Embedded;
#
#     pub struct Soft;
#
#     impl Theme for Soft {
#         const ID: &'static str = "acme-halogen-soft-theme";
#         const ASSETS: Embedded = laravel::embed!("public");
#     }
# }
use halogen::{Colors, Panel};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .theme_preset::<acme_halogen_soft_theme::Soft>()
        .colors(Colors::new().primary("#1447e6"))
}
# fn main() {}
```

The panel serves the theme's files from the crate under `/vendor/acme-halogen-soft-theme/`, so the application needs no Node and no build step. The page links the theme's `theme.css` after the renderer's stylesheet, at its content hash, which joins the panel's Inertia version: a deploy that changes the theme reloads the pages that browsers have open. The theme's own colors follow its stylesheet, and the panel's `colors` and fonts come last, so here the primary color is the panel's, whatever the theme sets.

Themes combine. Add a theme of density after a theme of colors, and the page layers both in that order; adding one type twice layers it once. A theme may set a default density, which applies unless the panel sets its own with `density`.

The panel fails to boot, naming the theme, when:

- its ID isn't a plain name, or is Halogen's `halogen` or a renderer's `halogen-{id}`;
- two themes share an ID, or a theme and an asset module share a namespace;
- its files have no `theme.css`;
- its stylesheet loads a file that its files lack, a path outside them or one of the application's public directory;
- its stylesheet loads a font, an image or a stylesheet from an origin, or a `data:` URL, that the panel's [Content Security Policy](../../shared/security-policy.md) doesn't allow for that kind of file. Allow the origin with `content_security_policy`, or embed the file in the theme.

## Compile a custom theme

A custom theme replaces the renderer's stylesheet with one that Tailwind compiles from it and from your components, so that a class only your component uses is in the panel's stylesheet. Generate its entry:

```shell
laravel make:halogen-theme
```

The command writes `resources/css/halogen/theme.css` from the renderer's template, which imports the renderer's stylesheet as its first rule. It adds the stylesheet to the panel when it finds the panel's builder, or prints the line to add. Shared's [theme guide](../../shared/themes.md) covers the entry's sources, token overrides and component styling.

Point the panel at the compiled file in the public directory:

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

Build it with the Tailwind CLI, and again whenever Halogen or one of your components changes:

```shell
npm install --save-dev tailwindcss @tailwindcss/cli @halogenhq/react
npx @tailwindcss/cli -i resources/css/halogen/theme.css -o public/build/halogen/theme.css --minify
```

The page loads the file at its content hash, which joins the Inertia version. Production reads the file once; debug mode reads it on each request. The panel fails to boot when the path isn't one of the public directory, or when the file isn't there as the server starts, so deploy the compiled file with the binary that names it. Theme crates layer over a custom theme as they do over the renderer's stylesheet.

## Write a theme crate

Generate a crate under `packages/`:

```shell
laravel make:halogen-theme Soft --crate --vendor acme --repository https://github.com/acme/acme-halogen-soft-theme
```

Without `--vendor`, the crate is `halogen-soft-theme`, the name of an official theme. The theme's ID, which names the namespace of its files, is the crate's name without `halogen-`. The command writes:

| File | Contents |
|---|---|
| `Cargo.toml` | The crate's metadata, `keywords = ["halogen", "halogen-theme"]`, and `include` with `dist/` |
| `src/lib.rs` | The type and its `impl Theme` |
| `dist/theme.css` | The stylesheet, a starting override of `--radius` |
| `tests/theme.rs` | The conformance check, and a test that a panel serves and links the theme |
| `package.json` | The npm package of the same stylesheet, at the crate's version |
| `README.md`, `CHANGELOG.md`, `LICENSE-MIT`, `LICENSE-APACHE` | The install section, the compatibility table, the changelog and both licences |
| `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `.github/dependabot.yml` | The checks of each pull request, the release of both packages on a version's tag, and weekly updates |

It prints the `cargo add --dev` line for the panel's renderer, which the tests check the theme against, and the `.theme_preset::<acme_halogen_soft_theme::Soft>()` line for the application you develop it in.

The type names its files, and may set a default density and brand colors, which Halogen derives into every shade as [`Colors`](../panels/colors.md) does:

```rust,standalone_crate {title="packages/acme-halogen-soft-theme/src/lib.rs"}
# const FILES: laravel::embed::Embedded = laravel::embed!("public");
use halogen::{Colors, Density, Theme};
use laravel::embed::Embedded;

/// The Soft theme: `.theme_preset::<acme_halogen_soft_theme::Soft>()`.
pub struct Soft;

impl Theme for Soft {
    const ID: &'static str = "acme-halogen-soft-theme";
    const ASSETS: Embedded = FILES;
    const DENSITY: Option<Density> = Some(Density::Compact);

    fn colors() -> Colors {
        Colors::new().primary("#7c3aed")
    }
}
# fn main() {}
```

Keep `ASSETS` as `laravel::embed!("dist")` in the crate; the sample's hidden setup supplies files only for compilation.

The stylesheet overrides tokens under `:root` for light mode, `.dark` for dark mode and `[data-halogen-density]` for a density, and restyles parts through their [CSS hooks](../../shared/css-hooks.md). Fonts go in `dist/`, loaded by a path relative to `theme.css`:

```css {title="packages/acme-halogen-soft-theme/dist/theme.css"}
@font-face {
    font-family: 'Soft Sans';
    font-display: swap;
    src: url(fonts/soft-sans.woff2) format('woff2');
}

:root {
    --radius: 0.75rem;
    --font-sans: 'Soft Sans', ui-sans-serif, system-ui, sans-serif;
}

.dark {
    --ring: #ddd6fe;
}

[data-halogen-density='compact'] {
    --row-h: 2.25rem;
}
```

A theme ships no components and no scripts, holds in both modes and every density, and ships only fonts whose licence lets it redistribute them. Halogen keeps shadcn's token names, so the `:root` and `.dark` blocks that shadcn's theme tools export are a working start.

:::note[Coming from Filament]
A Filament theme is a stylesheet that the application compiles with Vite and registers with `viteTheme`. A Halogen theme crate carries its compiled stylesheet and its fonts, which the panel serves with no build of yours.
:::

## Check the theme

`assert_theme_conforms` checks a theme against a renderer's stylesheet, the one the panel layers it over:

```rust,no_run,test_harness {title="packages/acme-halogen-soft-theme/tests/theme.rs"}
# mod acme_halogen_soft_theme {
#     use halogen::Theme;
#     use laravel::embed::Embedded;
#
#     pub struct Soft;
#
#     impl Theme for Soft {
#         const ID: &'static str = "acme-halogen-soft-theme";
#         const ASSETS: Embedded = laravel::embed!("public");
#     }
# }
use acme_halogen_soft_theme::Soft;
use halogen::testing::assert_theme_conforms;
use halogen_react::React;

#[test]
fn the_theme_conforms() {
    assert_theme_conforms::<Soft, React>();
}
```

It resolves the tokens as the browser does, the renderer's stylesheet first, then the theme's stylesheet and its colors, in light and dark mode and in both densities. It fails with every rule the theme breaks:

- a text color under 4.5:1 against what it sits on, or a boundary, a focus ring or a chart mark under 3:1, by the rules of `@halogenhq/core`'s `css/contrast.json`, which core's own tokens pass;
- a token that the renderer's stylesheet doesn't define;
- a file that the panel couldn't serve under its default Content Security Policy, so a conforming theme loads nothing from another origin.

## Publish the crate and its npm package

The crate alone serves an application with no Node. The npm package exports the same stylesheet as `<package>/theme.css`, for an application that compiles a custom theme and imports the theme after the renderer's stylesheet instead of layering the crate:

```css {title="resources/css/halogen/theme.css"}
@import '@halogenhq/react/app.css';
@import 'acme-halogen-soft-theme/theme.css';
```

The Tailwind CLI leaves the relative URLs of an imported stylesheet as they are, so a theme with fonts of its own is layered with `theme_preset`, which serves them.

Publish from a repository of the crate's own. CI checks that both packages carry `dist/theme.css` at one version. A tag such as `v0.1.0` publishes the crate to crates.io and the package to npm through trusted publishing, once a first release with a token of each registry has named the repository as its trusted publisher.

## See also

- Reference: [Asset modules](asset-modules.md)
- How-to: [Integrate custom fields](custom-components.md)
- Explanation: [Declarations and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Frontend conformance](../../shared/frontend-conformance.md)
