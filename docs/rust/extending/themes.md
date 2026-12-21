---
title: Load a custom theme
description: Layer a theme crate over the panel's renderer, compile your components' utilities into the panel's stylesheet, or publish a theme of your own.
type: how-to
related:
  - shared/themes
  - shared/design-tokens
  - panels/branding
  - extending/custom-components
prerequisites:
  - concepts/schema-and-renderers
filament: Custom themes
---

Use a theme crate to restyle a panel without a frontend build in your application. Compile a theme of your own when your components need utilities that the renderer's stylesheet doesn't have. You can combine both.

The panel applies [design tokens](../../shared/design-tokens.md) in this order:

1. The renderer's stylesheet, or your compiled theme in its place.
2. The theme crates in registration order, each as its stylesheet and then the colors it declares.
3. The panel's own [colors](../../panels/branding.md#colors) and [brand fonts](../../panels/branding.md).

[Build and style a theme](../../shared/themes.md) covers the CSS. This page covers the crate, the panel and the test.

## Layer a theme crate

Add the crate that exports the `Soft` theme.

```shell
cargo add acme-halogen-soft-theme
```

Pass its type to `Panel::theme_preset`. This panel also keeps a blue of its own as the primary color, whatever the theme brings.

::include[../../../rust/examples/shop/docs/extending/src/themes.rs#extending/themes/2]{meta='title="src/admin/mod.rs"'}

The panel serves the crate's files under `/vendor/acme-halogen-soft-theme/` and links `theme.css` after the base stylesheet. The file's content hash is part of the Inertia version, so an upgrade of the crate reloads open pages on their next visit.

Several presets can share a panel, such as one for density over one for color. Registering a type twice applies it once. `Panel::density` overrides a theme's density.

### What the boot checks

The panel refuses to start with a theme that it can't draw. Each problem names the theme's type.

| Check | Rule |
|---|---|
| Contract | The theme targets the version of the [theme contract](../../shared/themes.md#the-theme-contract) that this Halogen draws. |
| ID | A plain name such as `soft-theme`, outside `halogen` and `halogen-`, that no other theme or asset module of the panel uses. |
| Files | `theme.css` is there, with every file it loads. Relative paths stay inside the theme, and a path into the application's public directory is refused. |
| Origins | The panel's [Content Security Policy](../deployment/csp.md#allow-the-sources-your-content-needs) allows each external or `data:` URL. Embed the file, or allow its origin with `content_security_policy`. |

A theme for another version of the contract stops the boot with the fix:

```text
the theme `Soft`: it targets version 3 of the theme contract, but this Halogen draws version 2: update Halogen to a release that draws version 3, or take the theme's release for version 2
```

[`halogen:doctor`](../deployment/doctor.md#list-the-panels-plugins) lists each panel's themes with the version they target.

## Compile a custom theme

Generate a stylesheet when Tailwind has to scan your application's components for classes.

```shell
laravel make:halogen-theme
```

The command writes `resources/css/halogen/theme.css` from the renderer's template and adds the `theme` call to the panel. It prints the line instead when it can't find the panel's builder. [Compile an application theme](../../shared/themes.md#import-the-renderer-stylesheet) explains the entry's import, sources and overrides.

`Panel::theme` takes the URL of the compiled file under `public`.

::include[../../../rust/examples/shop/docs/extending/src/themes.rs#extending/themes/4]{meta='title="src/admin/mod.rs"'}

Compile the entry, and again after each change to Halogen or your components.

```shell
npm install --save-dev tailwindcss @tailwindcss/cli @halogenhq/react
npx @tailwindcss/cli -i resources/css/halogen/theme.css -o public/build/halogen/theme.css --minify
```

Deploy `public/build/halogen/theme.css` with the application. The boot fails when the file is missing or outside the public directory.

The panel serves the file compressed, with its content hash as `?id=`, and the browser keeps it until the hash changes. Production reads and compresses it once. Debug mode reads it on each request. Theme crates still layer over it.

## Write a theme crate

Generate the `Soft` theme under `packages/` with a vendor and its repository.

```shell
laravel make:halogen-theme Soft --crate --vendor acme --repository https://github.com/acme/acme-halogen-soft-theme
```

The vendor gives the crate and its asset namespace the name `acme-halogen-soft-theme`. Without `--vendor`, the crate is `halogen-soft-theme` and its ID `soft-theme`.

The theme is a repository with [a plugin's layout](../plugins/publish.md#lay-out-the-crate), and the paths on this page start at its root.

| Path | Contents |
|---|---|
| `ui/src/theme.css` | The stylesheet, a starting override of `--radius` |
| `ui/package.json`, `ui/README.md` | The npm package of the same stylesheet, at the crate's version |
| `rust/Cargo.toml` | The crate's metadata, `keywords = ["halogen", "halogen-theme"]`, and `include` with `dist/` |
| `rust/src/lib.rs` | The type and its `impl Theme` |
| `rust/dist/` | A copy of `ui/src/`, which the crate embeds |
| `rust/tests/theme.rs` | The conformance check, and a test that a panel serves and links the theme |
| `rust/README.md`, `rust/LICENSE` | The install section, the compatibility table and the license |
| `README.md`, `CHANGELOG.md`, `LICENSE` | The table of languages and their packages, the changelog and the MIT license |
| `stylelint.config.mjs` | The lint that keeps literal colors in tokens |
| `.github/` | The checks of each pull request, the plugin directory's check of the theme on each Halogen release that it allows, the release of both packages on a version's tag, and weekly updates |

The command prints the `cargo add --dev` line that brings the renderer for the tests, and the `theme_preset` call for the application where you try the theme.

### Declare the theme

`Theme` takes an ID, the version of the theme contract and the embedded files. `Soft` also defaults to the compact density and brings a violet primary.

::include[../../../rust/examples/shop/docs/extending/src/themes.rs#extending/themes/7]{meta='title="rust/src/lib.rs"'}

| Item | Holds |
|---|---|
| `ID` | The name under which the panel serves the theme's files |
| `CONTRACT` | The version of the theme contract that the stylesheet is written for, as a literal |
| `ASSETS` | The files, embedded with `laravel::embed!("dist")` |
| `DENSITY` | The panel's density, unless the panel sets one |
| `colors()` | Brand colors, from which Halogen derives each family's shades for both appearances |

`CONTRACT` has no default. Change it when you have moved the stylesheet to the next version's tokens and hooks, never to silence the boot check.

### Write the stylesheet

Set the corners on `:root`, the dark focus ring on `.dark`, and the compact row height on its density. The media query leaves touch screens their taller rows.

```css {title="ui/src/theme.css"}
:root {
    --radius: 0.75rem;
}

.dark {
    --ring: #ddd6fe;
}

@media (pointer: fine) {
    [data-halogen-density='compact'] {
        --row-h: 2.25rem;
    }
}
```

Put a font or an image in `ui/src/` beside the stylesheet and load it by a relative path, such as `url(fonts/soft-sans.woff2)`. Target a part of the panel by its [CSS hook](../../shared/design-tokens.md#css-hooks), never by the renderer's elements, classes or `data-slot` values.

Copy the files into the crate after each change, and commit both. CI fails when they differ.

```shell
cd ui
npm run build
```

:::note[Coming from Filament]
Filament applications compile a theme with Vite and select it with `viteTheme`. A Halogen theme crate contains the finished stylesheet and fonts, which the panel serves.
:::

## Check the theme

`assert_theme_conforms` checks the theme over a renderer's stylesheet, here React's.

::include[../../../rust/examples/shop/docs/extending/tests/samples/themes.rs#extending/themes/9]{meta='title="rust/tests/theme.rs"'}

It reports every broken rule together:

| Rule | Example of a failure |
|---|---|
| The stylesheet sets only tokens of its contract's version. | `--glow`, or `--corner-radius` for `--radius` |
| Its rules select only the root, `.dark` and the version's hooks. | `h2`, `.card`, `#main`, `[data-slot='card']` |
| Text reaches 4.5:1 on its surface, and boundaries, focus rings and chart marks 3:1. | A pale `--primary-text` in light mode |
| The files load under the default Content Security Policy, from the theme alone. | A font from another origin |

The contrast check resolves the tokens, with the theme's `colors()`, in light and dark and in both densities. It reads the rules outside media queries, so look at the others in the browser.

### Lint the colors

The `styles` job of the generated `ui.yml` runs [stylelint](https://stylelint.io) on `ui/src`. It refuses a literal color anywhere but in a custom property's value, since a literal ignores the dark appearance and the panel's brand colors. Run it before you push, at the repository's root.

```shell
npx stylelint@18.2.0 'ui/src/**/*.css'
```

[Keep literal colors in tokens](../../shared/themes.md#keep-literal-colors-in-tokens) shows what to write instead.

## Publish the crate and its npm package

Keep the theme in a repository of its own. The generated CI runs the conformance test, the lint and Clippy, and checks that the crate and the npm package both carry the stylesheet. Its `compatibility.yml` runs the [plugin directory's](../plugins/publish.md#list-it-in-the-plugin-directory) check of a theme, `assert_theme_conforms` on each Halogen release that the crate allows, on each change and each week, as the directory's own runs do before they list the theme's marks.

Publish the first version of each package by hand, then configure `release.yml` as its trusted publisher on crates.io and npm. Tag every version, the first one included.

```shell
git tag v0.1.0
git push origin v0.1.0
```

The release stops unless `CHANGELOG.md` has a section of the version and both manifests are at it. Then it publishes each package whose registry doesn't have the version.

The npm package is for applications that [compile their own stylesheet](../../shared/themes.md#add-a-preset-to-the-build). It exports the theme's CSS as `acme-halogen-soft-theme/theme.css`.

A move to the next version of the theme contract is a breaking release of the theme. Name the Halogen minors that each release runs on in the compatibility table of the crate's README.

## See also

- How-to: [Build and style a theme](../../shared/themes.md)
- Reference: [Asset modules](asset-modules.md)
- How-to: [Integrate custom fields](custom-components.md)
- Testing: [Frontend conformance](../../shared/write-a-renderer.md#frontend-conformance)
