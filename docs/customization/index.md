---
title: Introduction
description: Choose where to add a control, place content, change the panel's appearance or share a feature across applications.
type: explanation
related:
  - extending/custom-components
  - extending/themes
  - extending/plugins
  - panels/pages
---

Start with the part of the panel that needs to change. Shop needs a way to edit stock in batches and a way to tell admins which products to reorder. The stepper belongs to a field. The notice belongs in the sidebar. Both use the same panel and product policies.

## Choose an extension point

| What you need | Where to start |
|---|---|
| A control that changes one form value | Bind a [custom component](custom-components.md) to the column. |
| The same control across renderers | Write a [custom element](custom-elements.md) that speaks the panel's property and event contract. |
| A notice beside existing content | Choose a [render hook](render-hooks.md#places) and supply its props. |
| A screen with its own URL | Register a [custom page](../panels/pages.md#custom-pages). |
| Different colours, spacing or type | Apply a [theme](themes.md). |
| Browser code for a component or an entire panel | Register an [asset module](asset-modules.md) or [package a renderer](asset-modules.md#renderer-integration). |
| Different files from the make commands | Override the [generator templates](../reference/commands.md#generators). |

## Plugins

[Install a plugin](plugins.md) when another package already provides the feature. [Build one](build-a-plugin.md) when several registrations belong together. Shop's Stock alerts plugin supplies the sidebar notice, the download it links to and a place to store each product's reorder point. [Publish a plugin](publish-a-plugin.md) to share it with other applications.

## Why the panel separates data and display

Like Filament, Halogen lets a plugin register resources and insert content at named render hooks. In Halogen the server sends a component name and JSON props. The renderer finds the component in the browser's registry. A panel can check the name against a module's manifest at boot without running JavaScript.

Keep authorization and queries on the server. For example, the server checks who may see the stock count before it sends the figure. The browser decides how to draw it. Moving the notice above the navigation changes neither the query nor the rule that guards the download.
