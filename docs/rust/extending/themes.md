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

Use a theme crate to restyle a panel without a frontend build in your application. Compile a custom stylesheet when your own components need extra utilities. You can combine both approaches.

The panel applies [design tokens](../../shared/design-tokens.md) in this order.

1. The renderer's stylesheet or your compiled replacement supplies the base.
2. `Panel::theme_preset` adds theme crates in registration order.
3. The panel's [colors](../panels/colors.md) and [brand fonts](../panels/branding.md) take precedence.

## Layer a theme crate

Add the crate that exports the `Soft` theme.

```shell
cargo add acme-halogen-soft-theme
```

In `panel`, select the React renderer and pass the theme type to `theme_preset`. Set the panel's primary color to `#1447e6`.

::include[../../../rust/examples/shop/docs/extending/src/themes.rs#extending/themes/2]{meta='title="src/admin/mod.rs"'}

The panel serves the crate's files under `/vendor/acme-halogen-soft-theme/`. It links `theme.css` after the base stylesheet and applies the theme's colors, then the panel's blue. The stylesheet's content hash contributes to the Inertia version. A change triggers a reload on the next visit.

You can layer a density preset over a color preset. Registering one type twice applies it once. `Panel::density` overrides a theme's default.

The panel reports the theme at boot if any of these checks fail.

- Use a plain ID outside the reserved `halogen` and `halogen-` namespaces.
- Give each theme its own ID and keep it distinct from asset module namespaces.
- Include `theme.css` and every local file it references. Paths must stay inside the theme, including when the application has a matching public file.
- Check external fonts, images, stylesheets and `data:` URLs against the panel's [Content Security Policy](../../shared/security-policy.md). Embed the file or configure the appropriate origin with `content_security_policy`.

## Compile a custom theme

Generate a stylesheet when Tailwind needs to scan your application's components for classes.

```shell
laravel make:halogen-theme
```

The command writes `resources/css/halogen/theme.css` using the renderer's template. The first rule imports the renderer's stylesheet. The command updates the panel builder when it can find it. Otherwise it prints the line to add. See [Themes](../../shared/themes.md) for sources and token overrides.

Point `Panel::theme` at the compiled file under `public`.

::include[../../../rust/examples/shop/docs/extending/src/themes.rs#extending/themes/4]{meta='title="src/admin/mod.rs"'}

Compile the entry after changes to Halogen or your components.

```shell
npm install --save-dev tailwindcss @tailwindcss/cli @halogenhq/react
npx @tailwindcss/cli -i resources/css/halogen/theme.css -o public/build/halogen/theme.css --minify
```

Deploy `public/build/halogen/theme.css` with the application. A missing file or a path outside the public directory fails the boot check. The panel serves the file itself, compressed, at its own URL with its content hash as `?id=`, where the browser keeps it until the hash changes. Production reads and compresses the file once, and debug mode reads it on each request. The hash also joins the Inertia version. Preset crates still layer over the compiled file.

## Write a theme crate

Generate the `Soft` package under `packages/` with a vendor and repository.

```shell
laravel make:halogen-theme Soft --crate --vendor acme --repository https://github.com/acme/acme-halogen-soft-theme
```

The vendor gives the crate and its asset namespace the name `acme-halogen-soft-theme`. Omitting `--vendor` produces `halogen-soft-theme`. The generator strips a leading `halogen-` when it derives the ID, giving `soft-theme` in that case.

| File | Contents |
|---|---|
| `Cargo.toml` | The crate's metadata, `keywords = ["halogen", "halogen-theme"]`, and `include` with `dist/` |
| `src/lib.rs` | The type and its `impl Theme` |
| `dist/theme.css` | The stylesheet, a starting override of `--radius` |
| `tests/theme.rs` | The conformance check, and a test that a panel serves and links the theme |
| `package.json` | The npm package of the same stylesheet, at the crate's version |
| `README.md`, `CHANGELOG.md`, `LICENSE-MIT`, `LICENSE-APACHE` | The install section, the compatibility table, the changelog and both licences |
| `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `.github/dependabot.yml` | The checks of each pull request, the release of both packages on a version's tag, and weekly updates |

Use the printed `cargo add --dev` command to add the renderer for tests. Register the printed `theme_preset` call in the application where you try the theme.

In the crate, define `FILES` as an `Embedded` constant using `laravel::embed!("dist")`. `Soft` uses that directory for `ASSETS`, defaults to compact density and supplies a violet primary color.

::include[../../../rust/examples/shop/docs/extending/src/themes.rs#extending/themes/7]{meta='title="packages/acme-halogen-soft-theme/src/lib.rs"'}

Set the base radius on `:root`, the dark focus ring on `.dark` and the compact row height on the density selector.

```css {title="packages/acme-halogen-soft-theme/dist/theme.css"}
:root {
    --radius: 0.75rem;
}

.dark {
    --ring: #ddd6fe;
}

[data-halogen-density='compact'] {
    --row-h: 2.25rem;
}
```

Put a font or an image in `dist/` beside the stylesheet and reference it by a relative path, such as `url(fonts/soft-sans.woff2)`.

Use [CSS hooks](../../shared/css-hooks.md) to target individual parts. Check each mode and density. Theme crates carry styles and assets only. Choose fonts licensed for redistribution.

:::note[Coming from Filament]
Filament applications compile a theme with Vite and select it with `viteTheme`. A Halogen theme crate contains the compiled stylesheet and fonts for the panel to serve.
:::

## Check the theme

Import the crate's `Soft` type and the renderer the theme supports. `the_theme_conforms` checks the theme over React's stylesheet.

::include[../../../rust/examples/shop/docs/extending/tests/samples/themes.rs#extending/themes/9]{meta='title="packages/acme-halogen-soft-theme/tests/theme.rs"'}

`assert_theme_conforms` resolves the base tokens, theme CSS and theme colors in both modes and densities. It reports all failures together.

- Text needs 4.5:1 contrast. Boundaries, focus rings and chart marks need 3:1 under core's `css/contrast.json` rules.
- The renderer must define each token the theme overrides.
- Files must load under the default content security policy. Package dependencies locally.

## Publish the crate and its npm package

Publish the npm package for applications that compile their own stylesheet. It exports the same CSS as the crate. Import it after the renderer.

```css {title="resources/css/halogen/theme.css"}
@import '@halogenhq/react/app.css';
@import 'acme-halogen-soft-theme/theme.css';
```

The Tailwind CLI leaves relative URLs in imported stylesheets unchanged. For a theme with its own fonts, use `theme_preset` so the panel serves the files beside the stylesheet.

Keep the crate in its own repository. The generated CI checks that both packages ship `dist/theme.css` at the same version. Configure trusted publishing for each registry after its initial token-based release. A release tag such as `v0.1.0` then publishes both packages.

## See also

- Reference: [Asset modules](asset-modules.md)
- How-to: [Integrate custom fields](custom-components.md)
- Explanation: [Declarations and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Frontend conformance](../../shared/frontend-conformance.md)
