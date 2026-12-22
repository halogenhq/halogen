---
title: Themes
description: Layer a preset over the panel, compile application styles with Tailwind or distribute a theme with its fonts and images.
type: how-to
api:
  rust: halogen::Theme
  go: halogenhq.dev/halogen.Theme
related:
  - extending/asset-modules
  - extending/custom-components
  - panels/branding
  - shared/design-tokens
---

A theme changes the panel's appearance with CSS while the renderer keeps drawing its components.

::include[../../rust/examples/shop/docs/extending/src/themes.rs#extending/themes/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/themes/layered/panel.go#extending/themes/2]{meta='title="admin/panel.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Preset | `theme_preset` | `ThemePreset` | Layers a packaged stylesheet over the base in registration order. |
| Base | `theme` | `Theme` | Replaces the renderer's stylesheet with a compiled public file. |
| Brand colours | `colors`, `primary` | `Colors`, `Primary` | Overrides preset colours by family. |
| Spacing | `density` | `Density` | Overrides the preset's density. |

:::rust
Add the theme crate as a dependency. Repeating the same theme type layers it once. Two distinct types sharing an ID fail the boot check.
:::

:::go
Import the theme module in your panel. Shop uses a local copy of Soft. Repeating an ID keeps the first preset.
:::

Use a preset when the application needs no frontend build. Compile the base when your own components use utilities missing from the shipped stylesheet. You can layer presets over either base.

## Style the panel [#style]

For softer corners across the panel, change `--radius`. To change one part, select its [CSS hook](../shared/design-tokens.md). Keep literal colours in [design tokens](../shared/design-tokens.md) so a component follows appearance changes.

```css {title="ui/src/theme.css"}
:root {
    --radius: 0.75rem;
}

[data-halogen-density='compact'] {
    --radius: 0.375rem;
}

[data-halogen-card]:hover {
    border-color: var(--primary);
}
```

### The theme contract

Version 2 lists the [tokens and hooks](https://github.com/halogenhq/halogen/blob/main/packages/core/css/theme-contract.json) a preset can use. Scope overrides to `:root`, `.dark` or a supported hook. A hook can select a state and take a pseudo-class or pseudo-element. Avoid the renderer's internal classes and markup.

### What the boot checks

Choose a plain ID outside `halogen` and `halogen-` that no asset module uses. The panel checks the contract version and serves `theme.css` under `/vendor/<id>/`. Package imported stylesheets, fonts and images at paths relative to the stylesheet. Paths must stay inside the package. External and data URLs must satisfy the panel's Content Security Policy.

## Compile a custom theme

```shell
laravel make:halogen-theme
npm install --save-dev tailwindcss @tailwindcss/cli @halogenhq/react
```

Keep the renderer import first to preserve cascade order. To include a preset from npm, import its stylesheet next and omit that preset from the panel. The source paths let Tailwind find utilities in host components and custom elements.

```css {title="resources/css/halogen/theme.css"}
@import '@halogenhq/react/app.css';
@source '../../js/halogen';
@source '../../../public/halogen';
```

```shell
npx @tailwindcss/cli -i resources/css/halogen/theme.css -o public/build/halogen/theme.css --minify
```

::include[../../rust/examples/shop/docs/extending/src/themes.rs#extending/themes/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/themes/compiled/panel.go#extending/themes/4]{meta='title="admin/panel.go"'}

Rebuild when the renderer or the classes in your components change.

## Package a preset [#write-a-theme-crate]

Generate a repository under `packages/`. Substitute your own vendor and repository.

:::rust
```shell
laravel make:halogen-theme Soft --crate --vendor acme --repository https://github.com/acme/acme-halogen-soft-theme
```

Copy `ui/src/` into `rust/dist/`. Include that directory in the crate and define `FILES` with `laravel::embed!("dist")`. The `Theme` implementation declares `ID`, `CONTRACT` and `ASSETS`. Set `DENSITY` and `colors()` for defaults.
:::

:::go
```shell
laravel make:halogen-theme Soft --module --vendor acme --repository https://github.com/acme/acme-halogen-soft-theme
```

Copy `ui/src/` into `go/dist/`. Embed the directory and pass its filesystem, rooted at `dist`, to `halogen.NewTheme` with the ID and contract version.
:::

::include[../../rust/examples/shop/docs/extending/src/themes.rs#extending/themes/7]{meta='title="rust/src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/themes/softtheme/theme.go#extending/themes/7]{meta='title="go/theme.go"'}

Keep the contract version literal. Check each token and selector against the target version before changing it.

## Check the theme

::include[../../rust/examples/shop/docs/extending/tests/samples/themes.rs#extending/themes/9]{meta='title="rust/tests/theme.rs"'}

::include[../../go/examples/shop/docs/extending/themes/softtheme/theme_test.go#extending/themes/9]{meta='title="go/theme_test.go"'}

Run :rust[`assert_theme_conforms`]:go[`halogentest.AssertThemeConforms`] against the renderer you support. The conformance check covers selectors, tokens, asset loading and contrast in both appearances at each density. Aim for at least 4.5:1 for text and 3:1 for boundaries, focus rings and chart marks. Run the generated Stylelint configuration over `ui/src/**/*.css` to catch literal colours outside tokens.

Ship the same CSS in the npm package and the :rust[crate]:go[Go module]. Keep their versions together and document which theme contract the release supports. The generated release workflow checks the npm version against the `vX.Y.Z` tag. Publish the first npm version manually before configuring trusted publishing.
