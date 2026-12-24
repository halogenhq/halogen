---
title: Introduction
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

Halogen draws your panel from what you describe on the server. You choose the fields, columns and actions, and it takes care of the pages. Sometimes this isn't enough. Your team may need a map to pick an address, or a notice that no page has a place for.

You may change a panel in several ways, from one color to a whole page. Start with the part of the panel you want to change.

## Changing the look

Most teams only need their own color and logo. You may set both on the panel, without writing any CSS. [Appearance](../panels/appearance.md) shows how.

If you want to change the shape of buttons or the space between them, write a [theme](themes.md). A theme is a stylesheet that changes Halogen's [design tokens](design-tokens.md), such as the radius of the corners.

## Adding content to a page

:::rust
A [render hook](render-hooks.md) puts your own content at a place that Halogen names, such as under the login form or beside the search field. The rest of the page stays as it is.

If the content needs an address of its own, add a [custom page](../panels/custom-pages.md) instead. It has a link in the sidebar and a policy that decides who may open it.
:::

:::go
A [render hook](render-hooks.md) puts your own content at a place that Halogen names, such as under the login form or beside the search field. The rest of the page stays as it is.

If the content needs an address of its own, add a [custom page](../panels/custom-pages.md) instead. It has a link in the sidebar and a policy that decides who may open it.
:::

:::php
A [custom page](../panels/custom-pages.md) shows your own content at an address of its own. It has a link in the sidebar and an ability that decides who may open it.

To add numbers or a chart to a dashboard or a list, write a [widget](../widgets/index.md).
:::

## Drawing a part yourself

If no field, column or filter fits your data, you may write a [custom component](custom-components.md). You draw the control, and Halogen adds the label, validates the value and saves it.

There are two ways to write one:

- A component for your panel's [renderer](../getting-started/installation.md#choosing-a-renderer), the package that draws the panel with React, Vue or Svelte. You write it in the same framework, with [the panel's own controls](panel-controls.md) and Tailwind classes. Choose this for your own application.
- A [custom element](custom-elements.md) is plain JavaScript that needs no build step. It works in every panel, whichever renderer draws it, so choose it for a plugin that you want to share.

## Sharing your changes

When several of these changes belong together, you may put them in a plugin. A panel then adds them all with one line. You may [install a plugin](../plugins/index.md) that someone else wrote, [build your own](../plugins/build-a-plugin.md), or [publish it](../plugins/publish-a-plugin.md) for others.

## Changing what the commands generate

Commands such as `make:halogen-resource` write files from templates. If you change the same lines after every command, you may [change the templates](../reference/commands.md#generators) instead.

## What stays on the server

Your components run in the browser, so a user can read everything they receive. Load the data and check permissions on the server, and send only what the user may see. For example, a notice about low stock receives a number that the server counted. The browser only decides how to draw it.

## Writing your own renderer [#renderer-integration]

If you want to draw the whole panel in your own way, or with a framework that Halogen has no renderer for, you may write a renderer. This is a large task, because it has to draw every page and component that Halogen has.

:::rust
Implement `Renderer` in a crate of its own, which embeds the files that your frontend builds. This one draws the panel with Solid:
:::

:::go
Implement `halogen.Renderer` in a module of its own, which embeds the files that your frontend builds. This one draws the panel with Solid:
:::

:::php
Implement `Renderer` in a Composer package of its own, which holds the files that your frontend builds. This one draws the panel with Solid:
:::

::include[../../rust/examples/shop/docs/extending/tests/samples/asset_modules.rs#extending/asset-modules/renderer-integration-1]{meta='title="src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/asset-modules/solid/solid.go#extending/asset-modules/renderer-integration-1]{meta='title="solid.go"'}

::include[../../php/examples/shop/docs/solid/src/Solid.php#extending/asset-modules/renderer-integration-1]{meta='title="src/Solid.php"'}

:::rust
This sample embeds a small bundle from its tests, and its templates are empty. In your crate, embed `dist`, and fill each template with the file that a command should write.
:::

:::go
Besides `Bundle`, a renderer has the `Register` method that every Laravel Go package has. Halogen calls `Bundle` to learn which files your package holds and how a panel loads them.
:::

:::php
Halogen calls `bundle` to learn which files your package holds and how a panel loads them.
:::

These values describe your package:

| Value | Rust | Go | PHP | Holds |
|---|---|---|---|---|
| Name | `ID` | `ID` | `id` | A short name in lowercase, which its [asset modules](custom-components.md#targets) use too. |
| Type | `PATH` | Not needed | Not needed | The path of your type, which commands write into the panel. |
| npm package | `PACKAGE`, `STYLESHEET` | `Package`, `Stylesheet` | `package` | The package that components import, and the stylesheet that a theme imports. |
| Files | `ASSETS`, `DIST` | `Assets` | `directory` | The built files:rust[, and their directory during development]. |
| Shared code | `SHARED_MODULES` | `SharedModules` | `sharedModules` | The packages that components share with the panel, each with its file. |
| Pages | `PAGES`, `EXTENSION` | `Pages`, `Extension` | `pages`, `extension` | The directory and the file extension of your pages, so the panel can load the first one early. |
| Server script | `SSR` | Not needed | `serverModule` | The file that [draws the pages on the server](../shared/renderer-contract.md#render-on-the-server), if you have one. |
| Templates | `STUBS` | `Stubs` | `stubs` | The six [templates](../reference/commands.md#generators) that commands write components from. |

A component must run on the same copy of a package as the panel. :rust[`SHARED_MODULES`]:go[`SharedModules`]:php[`sharedModules`] lists the packages of your framework. Halogen adds four packages of its own to that list, and your bundle must have a file for each:

| Package | File |
|---|---|
| `@halogenhq/core` | `runtime/halogen-core.js` |
| `@halogenhq/core/registry` | `runtime/halogen-core-registry.js` |
| `@inertiajs/core` | `runtime/inertia-core.js` |
| `@tiptap/core` | `runtime/tiptap-core.js` |

The bundle must also include `app.js`, `app.css`, `fonts.css`, `manifest.json` and `version.json`. The [renderer contract](../shared/renderer-contract.md) lists everything that your code must do in the browser.

:::rust
Use it in a panel with `.renderer::<Solid>()`. Then test it using `assert_renderer_conforms`, which fails if a file, page or template is missing:
:::

::include[../../rust/examples/shop/docs/extending/tests/samples/asset_modules.rs#extending/asset-modules/renderer-integration-2]{meta='title="tests/conforms.rs"'}

:::php
Use it in a panel with `->renderer(Solid::class)`. The panel serves the files. Then test it using `assertRendererConforms(Solid::class)` of `InteractsWithPanels`, which fails if a file, page or template is missing.
:::

:::go
`Register` serves the files, with the `Serve` method of `RendererBundle`. Use the renderer in a panel with `.Renderer(solid.New())`, which calls the `Check` method of `RendererBundle` when the application starts. Then test it using `halogentest.AssertRendererConforms(t, solid.New())`, which fails if a file, page or template is missing.
:::
