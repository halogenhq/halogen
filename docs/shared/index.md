---
title: "Shared contracts and frontend"
description: Wire contracts, browser extensions, client protocols and project policies that Halogen shares across every language it runs on.
type: explanation
related:
  - shared/schema
  - extending/custom-components
  - shared/frontend-conformance
  - shared/support-policy
prerequisites:
  - concepts/schema-and-renderers
---

This section covers what Halogen sends to the browser, what every renderer does with it, the protocols that clients outside the browser speak, and the project's policies. Server declarations, toolchain commands and backend tests live in each language's pages.

Start from the boundary that you work on. To read a response or write a client, use the wire contract. To draw custom content, style a theme or write a renderer, use the frontend reference and guides. To reach the panel from a script, an AI client or an interface of your own, use the client protocols.

A resource schema carries `v: 1`, and any renderer draws it, whichever language built it. A record's values keep their columns' names, and a component's props stay the application's data. `contract/v1` states those boundaries as JSON Schema, so no language's types define them. [Declarations, the schema and the renderer](../rust/concepts/schema-and-renderers.md) explains the boundary between the server and the browser.

## Wire contract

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
- [Icon names and drawings](icons.md)

## Frontend reference

- [Renderer requirements](renderer-contract.md)
- [Custom element properties, events and lifecycle](element-contract.md)
- [Asset modules, manifests and loading](asset-module-contract.md)
- [Render hook places](../extending/render-hooks.md#places)
- [@halogenhq/core](javascript-core.md)
- [@halogenhq/react](javascript-react.md)
- [CSS hooks](css-hooks.md)
- [Design tokens and styling primitives](design-tokens.md)
- [Keyboard shortcuts](../panels/command-palette.md#keyboard-shortcuts)
- [Accessibility behavior and responsibilities](accessibility.md)

## Frontend guides

- [Draw custom fields, columns, entries and hook content](../extending/custom-components.md#draw)
- [Build a custom element](../extending/custom-elements.md#build)
- [Draw a custom page](../panels/pages.md#draw-a-custom-page)
- [Build and style a theme](../extending/themes.md#style)
- [Implement a renderer](write-a-renderer.md)
- [Test frontend contracts and accessibility](frontend-conformance.md)

[Frontend conformance](frontend-conformance.md) explains how the suites check what every renderer shares.

## Client protocols

- [AI tools, results and confirmation](../integrations/mcp-server.md#ai-tools), what MCP clients and the assistant call
- [HTTP API requests and responses](../integrations/http-api.md#requests-and-responses), what scripts send and read
- [Assistant protocol](assistant-protocol.md), the assistant's routes and its stream
- [Connect an MCP client](../integrations/mcp-server.md#connect-clients)

## Project

- [Glossary](glossary.md)
- [Release and support policy](support-policy.md)
- [Changelog](changelog.md)
- [Contribute to Halogen](contributing.md)
- [Report a vulnerability](security-policy.md)

## See also

- Explanation: [How a panel handles a request](../rust/concepts/request-lifecycle.md)
- Explanation: [One panel, three interfaces](../integrations/index.md#three-doors)
- Reference: [@halogenhq/core](javascript-core.md)
- Reference: [Release and support policy](support-policy.md)
