---
title: Load a custom theme
description: Layer a theme module over the panel's renderer, compile your components' utilities into the panel's stylesheet, or publish a theme of your own.
type: how-to
related:
  - shared/themes
  - shared/design-tokens
  - panels/branding
  - extending/custom-components
prerequisites:
  - concepts/schema-and-renderers
---

Use a theme module to restyle a panel without a frontend build in your application. Compile a theme of your own when your components need utilities that the renderer's stylesheet doesn't have. You can combine both.

The panel applies [design tokens](../../shared/design-tokens.md) in this order:

1. The renderer's stylesheet, or your compiled theme in its place.
2. The theme modules in the order the panel lists them, each as its stylesheet and then the colors it declares.
3. The panel's own [colors](../../panels/branding.md#colors) and [brand fonts](../../panels/branding.md).

[Build and style a theme](../../shared/themes.md) covers the CSS. This page covers the Go module, the panel and the test.

## Layer a theme module [#layer-a-theme-crate]

Add the module that exports the Soft theme.

```shell
go get github.com/acme/acme-halogen-soft-theme/go
```

Pass its value to `Panel.ThemePreset`. This panel also keeps a blue of its own as the primary color, whatever the theme brings. Shop holds a copy of the theme under `docs`, which the sample imports in place of the module's path.

::include[../../../go/examples/shop/docs/extending/themes/layered/panel.go#extending/themes/2]{meta='title="admin/panel.go"'}

The panel serves the module's files under `/vendor/acme-halogen-soft-theme/` and links `theme.css` after the base stylesheet. The contents of that file and of the stylesheets it imports are part of the Inertia version, so an upgrade of the module reloads open pages on their next visit.

Several presets can share a panel, such as one for density over one for color. Adding one twice, or another of the same ID, layers the first alone. `Panel.Density` overrides a theme's density.

### What the boot checks

`laravel.New` refuses a panel whose theme it can't draw. Each problem names the panel and the theme's ID, and one start reports them all.

| Check | Rule |
|---|---|
| Contract | The theme targets the version of the [theme contract](../../shared/themes.md#the-theme-contract) that this Halogen draws. |
| ID | A plain name such as `soft-theme`, outside `halogen` and `halogen-`, that no embedded asset module of the panel uses. |
| Files | `theme.css` is there, with every file it loads. Relative paths stay inside the theme, and a path into the application's public directory is refused. |
| Origins | The panel's [Content Security Policy](../deployment/csp.md#allow-the-sources-your-content-needs) allows each external or `data:` URL. Embed the file, or allow its origin with `ContentSecurityPolicy`. |

A theme for another version of the contract stops the boot with the fix:

```text
halogen: the admin panel's theme soft-theme: it targets version 3 of the theme contract, but this Halogen draws version 2: update Halogen to a release that draws version 3, or take the theme's release for version 2
```

[`halogen:doctor`](../deployment/doctor.md#list-the-panels-plugins) lists each panel's themes with the version they target.

## Compile a custom theme

Generate a stylesheet when Tailwind has to scan your application's components for classes.

```shell
laravel make:halogen-theme
```

The command writes `resources/css/halogen/theme.css` from the renderer's template, then prints the build's commands and the `Theme` call for the panel. [Compile an application theme](../../shared/themes.md#import-the-renderer-stylesheet) explains the entry's import, sources and overrides.

`Panel.Theme` takes the URL of the compiled file under `public`.

::include[../../../go/examples/shop/docs/extending/themes/compiled/panel.go#extending/themes/4]{meta='title="admin/panel.go"'}

Compile the entry, and again after each change to Halogen or your components.

```shell
npm install --save-dev tailwindcss @tailwindcss/cli @halogenhq/react
npx @tailwindcss/cli -i resources/css/halogen/theme.css -o public/build/halogen/theme.css --minify
```

Deploy `public/build/halogen/theme.css` with the application, whose binary doesn't embed it. The application fails to start when the file is missing.

The panel serves the file compressed, with its content hash as `?id=`, and the browser keeps it until the hash changes. Production reads and compresses it once. Debug mode reads it again on each request. Theme modules still layer over it.

## Write a theme module [#write-a-theme-crate]

Generate the Soft theme under `packages/` with a vendor and its repository.

```shell
laravel make:halogen-theme Soft --module --vendor acme --repository https://github.com/acme/acme-halogen-soft-theme
```

The vendor gives the theme and its asset namespace the name `acme-halogen-soft-theme`. Without `--vendor`, the directory is `halogen-soft-theme` and the ID `soft-theme`. The Go module is the repository's `go/` directory, and its package is `softtheme`.

The theme is a repository with [a plugin's layout](../plugins/publish.md#lay-out-the-crate), and the paths on this page start at its root.

| Path | Contents |
|---|---|
| `ui/src/theme.css` | The stylesheet, a starting override of `--radius` |
| `ui/package.json`, `ui/README.md` | The npm package of the same stylesheet, at the module's version |
| `go/go.mod` | The module's path, with the version of Halogen that it requires |
| `go/theme.go` | `New`, which returns the theme with its embedded files |
| `go/dist/` | A copy of `ui/src/`, which the module embeds |
| `go/theme_test.go` | The conformance check, and a test that a panel serves and links the theme |
| `go/README.md` | The install section and the compatibility table |
| `README.md`, `CHANGELOG.md`, `LICENSE` | The table of languages and their packages, the changelog and the MIT license |
| `stylelint.config.mjs` | The lint that keeps literal colors in tokens |
| `.github/` | The checks of each pull request, the plugin directory's check of the theme on each Halogen release that it allows, the release of both packages on a version's tag, and weekly updates |

Run `go mod tidy` in `go/` to resolve the module's dependencies. The command prints the `go mod edit -replace` line for the application where you try the theme.

### Declare the theme

`halogen.NewTheme` takes an ID, the version of the theme contract and the embedded files. Soft also defaults to the compact density and brings a violet primary.

::include[../../../go/examples/shop/docs/extending/themes/softtheme/theme.go#extending/themes/7]{meta='title="go/theme.go"'}

| Item | Holds |
|---|---|
| The ID | The name under which the panel serves the theme's files |
| The contract | The version of the theme contract that the stylesheet is written for, as a literal |
| The files | An `fs.FS` whose root holds `theme.css`, here the embedded `dist` directory |
| `Density` | The panel's density, unless the panel sets one |
| `Colors` | Brand colors, from which Halogen derives each family's shades for both appearances |

Change the contract's version when you have moved the stylesheet to the next version's tokens and hooks, never to silence the boot check.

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

Copy the files into the module after each change, and commit both. CI fails when they differ.

```shell
cd ui
npm run build
```

:::note[Coming from Filament]
Filament applications compile a theme with Vite and select it with `viteTheme`. A Halogen theme module contains the finished stylesheet and fonts, which the panel serves.
:::

## Check the theme

`halogentest.AssertThemeConforms` checks the theme over a renderer's stylesheet, here React's. The generated test imports the theme by its module's path.

::include[../../../go/examples/shop/docs/extending/themes/softtheme/theme_test.go#extending/themes/9]{meta='title="go/theme_test.go"'}

It reports every broken rule together:

| Rule | Example of a failure |
|---|---|
| The stylesheet sets only tokens of its contract's version. | `--glow`, or `--corner-radius` for `--radius` |
| Its rules select only the root, `.dark` and the version's hooks. | `h2`, `.card`, `#main`, `[data-slot='card']` |
| Text reaches 4.5:1 on its surface, and boundaries, focus rings and chart marks 3:1. | A pale `--primary-text` in light mode |
| The files load under the default Content Security Policy, from the theme alone. | A font from another origin |

The contrast check resolves the tokens, with the theme's `Colors`, in light and dark and in both densities. It reads the rules outside media queries, so look at the others in the browser.

### Lint the colors

The `styles` job of the generated `ui.yml` runs [stylelint](https://stylelint.io) on `ui/src`. It refuses a literal color anywhere but in a custom property's value, since a literal ignores the dark appearance and the panel's brand colors. Run it before you push, at the repository's root.

```shell
npx stylelint@18.2.0 'ui/src/**/*.css'
```

[Keep literal colors in tokens](../../shared/themes.md#keep-literal-colors-in-tokens) shows what to write instead.

## Publish the module and its npm package [#publish-the-crate-and-its-npm-package]

Keep the theme in the repository whose `go/` directory the module path names. The generated CI formats, vets, lints and tests the module, checks its dependencies for vulnerabilities, lints the stylesheet, and checks that the npm package carries it. Its `compatibility.yml` runs the [plugin directory's](../plugins/publish.md#list-it-in-the-plugin-directory) check of a theme, `halogentest.AssertThemeConforms` on each Halogen release that the module allows, on each change and each week, as the directory's own runs do before they list the theme's marks.

Publish the first version of the npm package by hand, then configure `release.yml` as its trusted publisher on npm. Tag every version, the first one included.

```shell
git tag v0.1.0
git push origin v0.1.0
```

The release stops unless `CHANGELOG.md` has a section of the version and `ui/package.json` is at it. Then it tags the module `go/v0.1.0` on the same commit and asks the Go module proxy for it, which lists it on pkg.go.dev. It publishes the npm package when npm doesn't have the version.

The npm package is for applications that [compile their own stylesheet](../../shared/themes.md#add-a-preset-to-the-build). It exports the theme's CSS as `acme-halogen-soft-theme/theme.css`.

A move to the next version of the theme contract is a breaking release of the theme. Name the version of Halogen that each release was tested on in the compatibility table of the module's README.

## See also

- How-to: [Build and style a theme](../../shared/themes.md)
- Reference: [Asset modules](asset-modules.md)
- How-to: [Integrate custom fields](custom-components.md)
- Testing: [Frontend conformance](../../shared/write-a-renderer.md#frontend-conformance)
