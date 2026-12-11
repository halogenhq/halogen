---
title: "Shared contracts and frontend"
description: Wire contracts, browser extensions, client protocols and project policies shared by both Halogen editions.
type: explanation
related:
  - shared/schema
  - shared/custom-components
  - shared/frontend-conformance
  - shared/support-policy
prerequisites:
  - concepts/schema-and-renderers
---

The shared section describes what every Halogen edition sends to the browser and what every renderer does with it. It also covers client protocols and project policies. Server declarations, toolchain commands and backend tests live in the edition pages.

Choose the boundary you are working on first. Read the wire references to inspect a response or implement a client. Use the frontend guides to draw custom content, style a theme or implement a renderer. Client protocols cover scoped access outside a browser session.

A resource schema contains `v: 1`; the same schema can be rendered independently of the backend edition. Record values keep their column names, and extension props remain application data. The contract makes those boundaries explicit rather than deriving them from one language.

## Guides

- [Draw custom fields, columns, entries and hook content](custom-components.md)
- [Build a custom element](custom-elements.md)
- [Draw a custom page](custom-pages.md)
- [Build and style a theme](themes.md)
- [Implement a renderer](write-a-renderer.md)
- [Test frontend contracts and accessibility](frontend-conformance.md)
- [Connect an MCP client](connect-clients.md)
- [Contribute to Halogen](contributing.md)

## Reference

### Wire contract

- [Schema structure, identifiers and versioning](schema.md)
- [Page components and shared props](pages.md)
- [Records, permissions and paginators](records.md)
- [Query strings and saved-view state](query.md)
- [HTTP routes and endpoint behavior](routes.md)
- [Flash data, validation and errors](flash-and-errors.md)
- [Upload requests, tokens and values](uploads.md)
- [Channels, events and broadcast payloads](broadcasts.md)
- [Expressions and field-state evaluation](expressions.md)
- [Message catalog and translation keys](catalog.md)
- [Icon names and wire values](icons.md)

### Frontend reference

- [Renderer requirements](renderer-contract.md)
- [Custom element properties, events and lifecycle](element-contract.md)
- [Asset modules, manifests and loading](asset-module-contract.md)
- [Render hook places](render-hook-places.md)
- [@halogenhq/core](javascript-core.md)
- [@halogenhq/react](javascript-react.md)
- [CSS hooks](css-hooks.md)
- [Design tokens and styling primitives](design-tokens.md)
- [Keyboard shortcuts](keyboard-shortcuts.md)
- [Accessibility behavior and responsibilities](accessibility.md)

### Client protocols

- [MCP tools, results and confirmation](mcp-tools.md)
- [HTTP API requests and responses](http-api.md)

### Project

- [Glossary](glossary.md)
- [Release and support policy](support-policy.md)
- [Changelog](changelog.md)
- [Report a vulnerability](security-policy.md)

Start with [Declarations, the schema and the renderer](../rust/concepts/schema-and-renderers.md) for the server-to-browser boundary. [Frontend conformance](frontend-conformance.md) explains how the shared behavior is checked.


## See also

- Explanation: [How requests reach a page](../rust/concepts/request-lifecycle.md)
- Reference: [Core JavaScript exports](javascript-core.md)
- Reference: [Release support](support-policy.md)
