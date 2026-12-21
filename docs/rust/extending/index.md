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

Extend the part of the panel your store needs while retaining its routing, authorization and write pipeline. Choose the boundary first: a control, content in a named place, styling, a reusable feature or a renderer.

## Extension points

| Need | Choose |
|---|---|
| A stock control or record display | Custom field, column or entry |
| One component across renderers | Custom element |
| Content beside an existing region | Render hook |
| An application-specific screen | Custom page |
| Extra CSS and compiled utilities | Theme |
| A reusable set of registrations | Plugin |
| Records from another data source | Record store |
| Another frontend drawing the panel | Renderer |
| Different generated files | Generator templates |

A Rust declaration supplies the component name and serializable props. Its asset module supplies the browser implementation and declares that name in its manifest. Boot checks require compatible registrations; JavaScript isn't executed at boot.

## Server and browser responsibilities

These guides cover types, registration, embedding and packaging in the Rust application. Shared's guides cover drawing components, custom-element events, CSS and renderer behavior. Keep custom props described by their JSON Schema and generated frontend types.

## Why it works this way

Typed server declarations keep the record's column and props checked at compilation. Asset modules keep browser code independently buildable, while manifest checks expose missing registrations before requests. A custom element can serve different renderers without requiring a component implementation for each framework.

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
- Testing: [Test server extensions](../testing/extensions.md)
