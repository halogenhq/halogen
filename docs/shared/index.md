---
title: Renderers and protocols
description: Choose the contract for reading a page, drawing its components or following a live conversation.
type: explanation
related:
  - shared/schema
  - shared/write-a-renderer
  - shared/glossary
---

Start with the response you want to handle. A list visit gives you an Inertia page. Its `resource` describes the table, `records` supplies one page of rows and `can` tells you which controls to show for each row.

## Why a wire contract

A Filament field can use a Blade view to draw its control. In Halogen the server describes the field as data. For example, a renderer can evaluate a visibility condition as the user types. The server can evaluate the same condition when the form arrives.

The [contract](https://github.com/halogenhq/halogen/blob/main/contract/README.md) gives both sides one definition of the data. Shared cases test how they interpret it. That lets you change the drawing of a field while keeping its value, validation and submission rules.

## Wire contract

- [Schema](schema.md) covers identifiers, versions and expressions.
- [Page props](pages.md) identifies what a visit can omit.
- [Records and queries](records.md) connects a list URL to its rows.
- [Routes and responses](routes.md) covers reads, writes, flash data and uploads.
- [Broadcasts](broadcasts.md) tells you when to reload.
- [Catalog and icons](catalog.md) locates messages and drawings.

## Renderers

For a single control, use the [element and asset module contract](element-contract.md). For styling, use [design tokens and CSS hooks](design-tokens.md). The [JavaScript packages](javascript-core.md) provide shared logic and components.

To draw the whole panel, read the [renderer contract](renderer-contract.md), then [build a renderer and run conformance](write-a-renderer.md).

## Protocols

Follow the [assistant protocol](assistant-protocol.md) to stream a reply, ask for approval and recover a conversation.

## Project

Check a term in the [glossary](glossary.md), look up [release support](support-policy.md) or [contribute a change](contributing.md).
