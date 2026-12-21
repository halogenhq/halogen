---
title: "Build and style a theme"
description: Restyle a panel on any renderer with design tokens and CSS hooks, as a packaged preset or as your application's own compiled stylesheet.
type: how-to
related:
  - shared/design-tokens
  - shared/support-policy
prerequisites:
  - shared/renderer-contract
---

A theme changes how a panel looks without changing what it does. It sets [design tokens](design-tokens.md), such as the corner radius and the primary color, and adds rules on the [CSS hooks](design-tokens.md#css-hooks) that every renderer puts on the panel's parts.

Halogen has two kinds of theme. Choose by who needs the look and whether your application builds CSS.

| Theme | What it is | Choose it when |
|---|---|---|
| Theme preset | A stylesheet, with its fonts and images, that a Rust crate or a Go module embeds and a panel layers over its renderer's | Several panels or applications share the look, or the application has no frontend build |
| Application theme | Your renderer's stylesheet, compiled by your application with the utilities of its own components | Your components use Tailwind utilities that the renderer's stylesheet doesn't have |

A panel can use both. The base comes first: the renderer's stylesheet, or the application theme that replaces it. The presets follow in the order the panel adds them, each as its stylesheet and then the brand colors it declares. The panel's own colors, fonts and density win over every theme.

## The theme contract

A preset works on every renderer because it relies on the theme contract alone. The contract lists what a preset may set and select:

| A preset may | Examples |
|---|---|
| Set a design token | `--radius`, `--primary`, `--sidebar-width-open` |
| Select the root or the dark appearance | `:root`, `.dark` |
| Select a density | `[data-halogen-density='compact']` |
| Select a part by its hook, with its state | `[data-halogen-section][data-halogen-state='collapsed']` |
| Add pseudo-classes and pseudo-elements to a hook | `[data-halogen-card]:hover`, `[data-halogen-button]::before` |

Everything else is the renderer's own markup: its elements, classes, IDs and `data-slot` values. A preset brings no component, script or markup either. Use a [render hook](render-hook-places.md) to add content to the panel.

The contract's layout options are tokens too. A preset sets the sidebar's width with `--sidebar-width-open` and `--sidebar-width-rail`, the content's width with `--content-width`, and the corners with `--radius`. It names its default density where it declares its ID.

### The contract's version

The contract has a version, an integer apart from Halogen's release. Version 2 is the one that Halogen draws. It differs from version 1 in its [chart labels' hook](design-tokens.md#widgets-and-notifications), whose labels a chart draws on a canvas in their element's color, font and visibility. A preset declares the version it targets, and the panel refuses to start with a preset for another version. The message names the theme, both versions and the fix:

```text
targets version 3 of the theme contract, but this Halogen draws version 2: update Halogen to a release that draws version 3, or take the theme's release for version 2
```

A minor release can add tokens and hooks to a version. A rename, a removal or a change of meaning starts the next version, so a preset never loads over a panel that ignores half of its rules. The [support policy](support-policy.md#the-theme-contracts-version) says when that can happen.

## Write a theme preset

[Generate the crate or the module](../rust/extending/themes.md#write-a-theme-crate), then edit its `theme.css`. This one softens the corners, brings a brand color for both appearances and tightens a compact table.

```css {title="dist/theme.css"}
:root {
    --radius: 0.75rem;

    --primary: #6d28d9;
    --primary-foreground: #ffffff;
    --primary-hover: #5b21b6;
    --primary-subtle: #f3effe;
    --primary-text: #6d28d9;
    --ring: #2e1065;
}

.dark {
    --primary: #7c3aed;
    --primary-foreground: #ffffff;
    --primary-hover: #6d28d9;
    --primary-subtle: #1a1230;
    --primary-text: #c4b5fd;
    --ring: #ddd6fe;
}

@media (pointer: fine) {
    [data-halogen-density='compact'] {
        --row-h: 2.25rem;
    }
}

[data-halogen-breadcrumbs] {
    letter-spacing: 0.01em;
}
```

A color family has five roles: the solid, the text on it, its hover, its subtle tint and its text on a surface. Set all five in both appearances, or declare one brand color beside the preset's ID and let Halogen derive the shades.

Set each token where the panel reads it. A color under `:root` replaces the renderer's dark value too, so give both appearances theirs. A control height or a row height belongs under its density, inside `@media (pointer: fine)`, so that touch targets keep their 44px. [Design tokens](design-tokens.md#where-to-set-a-token) has the rules.

Halogen keeps shadcn's token names. The `:root` and `.dark` blocks that shadcn's theme tools export are a working start.

### Ship fonts and images

Put a font or an image beside the stylesheet and load it by a relative path. The panel serves the preset's files from its own origin, under `/vendor/` and the preset's ID.

```css {title="dist/theme.css"}
@font-face {
    font-family: 'Soft Sans';
    font-weight: 100 900;
    font-display: swap;
    src: url(fonts/soft-sans.woff2) format('woff2');
}

:root {
    --font-sans: 'Soft Sans', ui-sans-serif, system-ui, sans-serif;
}
```

Ship only fonts whose licence allows redistribution. A file on another origin needs that origin in the panel's [Content Security Policy](../rust/deployment/csp.md#allow-the-sources-your-content-needs).

### Keep literal colors in tokens

A literal color in a rule ignores the dark appearance, the panel's brand colors and the presets layered after yours. Give the color to a token, or derive it from one.

| Write | Instead of |
|---|---|
| `border-color: var(--border-strong)` | `border-color: #85877f` |
| `background: color-mix(in oklab, var(--primary) 8%, transparent)` | `background: rgb(109 40 217 / 8%)` |
| `--chart-1: #7c3aed` | A hook's rule that fills the chart |

The generated repository checks this in CI with [stylelint](https://stylelint.io) and its `stylelint.config.mjs`. It accepts a hex code, a named color or a color function only as a custom property's value. Run the same check locally:

```shell
npx stylelint@18.2.0 'dist/**/*.css'
```

A Go module keeps its stylesheet in `go/dist`, so its path there is `'go/dist/**/*.css'`.

## Compile an application theme [#import-the-renderer-stylesheet]

An application theme is one Tailwind build. It imports the renderer's stylesheet, scans your components for utilities and adds your overrides. Every renderer's package exports its stylesheet as `app.css`. This is React's:

```css {title="resources/css/halogen/theme.css"}
@import '@halogenhq/react/app.css';

@source '../../js/halogen';
@source '../../../public/halogen';

:root {
    --radius: 0.75rem;
    --section-gap: 2rem;
}
```

The import stays the first rule. It brings the cascade layers in their order, Tailwind, the tokens and the classes of the renderer's components. The panel links the fonts' stylesheet on its own.

Each `@source` path is relative to the file. List the directories of your components and custom elements. Tailwind finds complete class names, so it misses one that your code assembles from parts.

Compile the file into your public directory, and again after each change to Halogen or your components:

```shell
npx @tailwindcss/cli -i resources/css/halogen/theme.css -o public/build/halogen/theme.css --minify
```

Deploy the compiled file with the application. It replaces the renderer's stylesheet, so a file with your overrides alone leaves the panel unstyled. Your language's [theme guide](../rust/extending/themes.md#compile-a-custom-theme) generates the entry and loads the result.

The stylesheet is yours, so the contract doesn't limit what it selects. Tokens and hooks remain the only names that keep their meaning across releases.

### Add a preset to the build

A preset's npm package exports the same stylesheet. Import it after the renderer's when you compile one file:

```css {title="resources/css/halogen/theme.css"}
@import '@halogenhq/react/app.css';
@import 'acme-halogen-soft-theme/theme.css';
```

The Tailwind CLI leaves the relative URLs of an imported stylesheet as they are. Layer a preset with fonts of its own on the panel instead, which serves the files beside the stylesheet.

### Style your own components

Give your components the utilities that read the tokens, such as `bg-card`, `text-muted-foreground`, `p-section` and `h-control`. They then follow the appearance, the brand colors and the nearest density. The renderer's [exported primitives and patterns](javascript-core.md#patterns) use them already.

## Check the result

Your language's [theme guide](../rust/extending/themes.md#check-the-theme) checks a preset's tokens, hooks, files and contrast. Then look at what a test can't judge:

1. Open a list, a form and a dialog in both appearances and both densities.
2. Compare the resting, hovered, focused, selected, invalid and disabled states.
3. Narrow the window to a phone's width and zoom the page to 200%.
4. Walk the page with the keyboard. The focus ring stays visible, and nothing sticky covers it.

Text needs a contrast of 4.5:1 on its surface. Boundaries, focus rings and chart marks need 3:1.

## See also

- Reference: [Design tokens](design-tokens.md)
- Reference: [CSS hooks](design-tokens.md#css-hooks)
- Reference: [What plugins and themes rely on](support-policy.md#what-plugins-and-themes-rely-on)
- Testing: [Frontend conformance](write-a-renderer.md#frontend-conformance)
