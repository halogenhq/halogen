---
title: Choose an extension point
description: Choose a component, custom element, render hook, theme, plugin, record store or renderer for the part of Halogen you want to extend.
type: explanation
related:
  - extending/custom-components
  - plugins/build
  - concepts/schema-and-renderers
  - panels/pages
prerequisites:
  - concepts/schema-and-renderers
---

Extend the part of the panel your store needs and keep its routing, authorization and write path. Choose the boundary first: a control, content in a named place, styling, a reusable feature or a renderer.

## Extension points

| Need | Choose |
|---|---|
| A control or a record display that Halogen doesn't ship | [Custom field, column or entry](custom-components.md) |
| One component across renderers | [Custom element](custom-elements.md) |
| Content beside an existing region | [Render hook](render-hooks.md) |
| An application-specific screen | [Custom page](../../panels/pages.md#custom-pages) |
| Extra CSS and compiled utilities | [Theme](themes.md) |
| A reusable set of registrations | [Plugin](../plugins/build.md) |
| Records from another data source | [Record store](../../resources/record-stores.md) |
| Another frontend drawing the panel | [Renderer](renderer-integration.md) |
| Different generated files | [Generator templates](generators.md) |

A Go declaration supplies the component's name and props that encode as JSON. Its asset module supplies the browser implementation and lists that name in its manifest. The boot checks that every component a panel declares is listed by a module that the panel loads. It runs no JavaScript.

## Server and browser responsibilities

These guides cover the Go declarations, their registration, and embedding and packaging them in the application. Shared's guides cover drawing components, custom-element events, CSS and renderer behavior. Keep custom props described by their JSON Schema and by the frontend types generated from it.

## Why it works this way

A typed declaration over a field's pointer keeps the record's column checked: the compiler checks the pointer's type, and the boot checks that it is a column. Asset modules keep browser code buildable on its own, and the manifest check reports a missing registration before the first request. A custom element serves every renderer with one implementation, so a component needs no version for each framework.

Read [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md) before crossing that boundary.

## Guides

- [Integrate custom fields, columns and entries](custom-components.md)
- [Integrate custom elements](custom-elements.md)
- [Insert content with render hooks](render-hooks.md)
- [Load a custom theme](themes.md)
- [Package and register a renderer](renderer-integration.md)
- [Customize the generators](generators.md)

## Reference

- [Register and serve asset modules](asset-modules.md)

## See also

- How-to: [Integrate a custom page](../../panels/pages.md#custom-pages)
- How-to: [Build a plugin](../plugins/build.md)
- How-to: [Build a resource over other data](../../resources/record-stores.md)
- Testing: [Test server extensions and stores](../testing/extensions.md)
