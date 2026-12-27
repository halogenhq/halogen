---
title: Customization
description: Choose how to change the look of a panel, add your own content to its pages or draw a part of it yourself.
type: explanation
related:
  - customization/custom-components
  - customization/panel-controls
  - customization/themes
  - plugins/index
  - panels/custom-pages
---

## Introduction

Halogen draws the pages of your panel from the fields, columns and actions that you describe on the server. You may change how those pages look, add your own content to them, or replace a part with a component you wrote.

Each section below covers one kind of change, from the smallest to the largest.

## Changing the look

To set your own color, logo or font, use the methods of the panel described in [Appearance](../panels/appearance.md). You don't need any CSS.

To go further, such as changing the shape of the buttons, write a [theme](themes.md). A theme is a stylesheet that changes Halogen's [design tokens](design-tokens.md), the CSS variables that every part of the panel reads.

## Adding content to a page

A [render hook](render-hooks.md) adds a component of yours at a named place of the panel, such as under the login form or beside the search field. The rest of the page stays the same.

If your content needs its own address, add a [custom page](../panels/custom-pages.md) instead. It gets a link in the sidebar, and you choose who may open it. To add numbers or a chart to a dashboard or a list, write a [widget](../widgets/index.md).

## Drawing a part yourself

A field of Halogen may fit even if no column holds its value. A [related value](custom-components.md#storing-a-value-in-another-table) loads and saves it in your own code, and you write no JavaScript.

When no field, column or filter fits your data, you may write a [custom component](custom-components.md). For a field, you draw the control, and Halogen adds the label, validates the value and saves it.

You may write a component in one of two ways:

- **For your panel's [renderer](../getting-started/installation.md#choosing-a-renderer).** The renderer is the package that draws the panel with React, Vue or Svelte. You write the component in the same framework, and may use [the panel's own controls](panel-controls.md) and Tailwind classes. This is the best choice for your own application.
- **As a [custom element](custom-elements.md).** You write it in plain JavaScript without a build step, or with a small library that you bundle. It works with every renderer, which makes it the best choice for a plugin that you share.

## Sharing your changes

You may put several changes in a plugin, which a panel adds with one line. See how to [install a plugin](../plugins/index.md), [build your own](../plugins/build-a-plugin.md) or [publish one](../plugins/publish-a-plugin.md).

## Changing what the commands generate

Commands such as `make:halogen-resource` write files from templates. If you make the same edits after each command, [change the templates](../reference/commands.md#generators) instead.

## What stays on the server

Components run in the browser, where a user can read everything that you send them. Load your data and check permissions on the server, and send only what the user may see. For example, count the products that run low on the server and send the number, instead of sending the products.

## Writing your own renderer [#renderer-integration]

You may write a renderer to draw the whole panel your own way, or with a framework that Halogen has no renderer for. This is a large task: a renderer draws every page and component of Halogen.

:::rust
Create a crate that implements `Renderer` and embeds the files that your frontend builds. This renderer uses Solid:
:::

:::go
Create a module with a type that implements `halogen.Renderer`, and embed the files that your frontend builds. This renderer uses Solid:
:::

:::php
Create a Composer package with a class that implements `Renderer`, and include the files that your frontend builds. This renderer uses Solid:
:::

::include[../../rust/examples/shop/docs/extending/tests/samples/asset_modules.rs#extending/asset-modules/renderer-integration-1]{meta='title="src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/asset-modules/solid/solid.go#extending/asset-modules/renderer-integration-1]{meta='title="solid.go"'}

::include[../../php/examples/shop/docs/solid/src/Solid.php#extending/asset-modules/renderer-integration-1]{meta='title="src/Solid.php"'}

:::rust
The sample embeds a small bundle from its tests and leaves its templates empty. In your crate, embed `dist`, and fill each template with the file that a command should write.
:::

:::go
`Bundle` returns the files of your package and how a panel loads them. `Register` is the method of every Laravel Go package. Here it serves the files, using the `Serve` method of `RendererBundle`.
:::

:::php
The `bundle` method returns the files of your package and how a panel loads them.
:::

Your renderer sets these values:

| Value | Rust | Go | PHP | Holds |
|---|---|---|---|---|
| Name | `ID` | `ID` | `id` | A short name in lowercase, which the [asset modules](custom-components.md#targets) for this renderer use too. |
| Type | `PATH` | | | The path of your type, which commands write into the panel. |
| npm package | `PACKAGE`, `STYLESHEET` | `Package`, `Stylesheet` | `package` | The package that components import, and the stylesheet that a theme imports. |
| Files | `ASSETS`, `DIST` | `Assets` | `directory` | The built files:rust[, and their directory during development]. |
| Shared code | `SHARED_MODULES` | `SharedModules` | `sharedModules` | The packages that components share with the panel, each with its file. |
| Pages | `PAGES`, `EXTENSION` | `Pages`, `Extension` | `pages`, `extension` | The directory and the file extension of your pages, so that the panel can load the first one early. |
| Server script | `SSR` | | `serverModule` | The file that [draws the pages on the server](../shared/renderer-contract.md#render-on-the-server), if you have one. |
| Templates | `STUBS` | `Stubs` | `stubs` | The six [templates](../reference/commands.md#generators) that commands write components from. |

A component must use the same copy of a package as the panel. List the packages of your framework in :rust[`SHARED_MODULES`]:go[`SharedModules`]:php[`sharedModules`]. Halogen shares four more packages, and your bundle must have a file for each:

| Package | File |
|---|---|
| `@halogenhq/core` | `runtime/halogen-core.js` |
| `@halogenhq/core/registry` | `runtime/halogen-core-registry.js` |
| `@inertiajs/core` | `runtime/inertia-core.js` |
| `@tiptap/core` | `runtime/tiptap-core.js` |

The bundle must also contain `app.js`, `app.css`, `fonts.css`, `manifest.json` and `version.json`. See the [renderer contract](../shared/renderer-contract.md) for everything that your code does in the browser.

:::rust
To use the renderer, call `.renderer::<Solid>()` on a panel. You may test it using `assert_renderer_conforms`, which fails if a file, page or template is missing:
:::

::include[../../rust/examples/shop/docs/extending/tests/samples/asset_modules.rs#extending/asset-modules/renderer-integration-2]{meta='title="tests/conforms.rs"'}

:::go
To use the renderer, call `.Renderer(solid.New())` on a panel. Halogen checks the bundle when the application starts. You may test it using `halogentest.AssertRendererConforms(t, solid.New())`, which fails if a file, page or template is missing.
:::

:::php
To use the renderer, call `->renderer(Solid::class)` on a panel, which then serves the files. You may test it using `assertRendererConforms(Solid::class)` of `InteractsWithPanels`, which fails if a file, page or template is missing.
:::
