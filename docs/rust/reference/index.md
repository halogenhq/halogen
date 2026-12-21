---
title: Server reference
description: Locate package APIs, environment settings, console commands and declaration diagnostics.
type: explanation
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

The server reference connects declarations to their public APIs and searchable diagnostics. Choose the feature guide when building a workflow; use this section when you need a signature, setting or error.

## Reference boundaries

Component options live beside their feature guides. The [shared contract](../../shared/schema.md) defines JSON for every language; docs.rs records Rust signatures and bounds. The compiler checks type relationships, boot checks declarations and requests enforce user-specific access.

## Why it works this way

Separate references keep each fact beside its owner: wire behavior in the neutral contract, language mechanics in each language's pages and component behavior beside its task. The Rust and Go pages keep matching anchors so readers can switch without translating method names into headings.

## Guides

- [Develop and check a contribution](../../shared/contributing.md#develop): workspace layout, commands and generated sources.

## Reference

- [Server API and package map](server-api.md)
- [Console commands](commands.md)
- [Configuration and environment](configuration.md)
- [Optional capabilities](optional-features.md)
- [Database compatibility and behavior](databases.md)
- [Server events](events.md)
- [Route registration and typed URLs](../../resources/labels-and-urls.md#routes)
- [Filament to Halogen](filament-map.md)

## Diagnostics

Start with [Diagnose a failed boot](boot-errors.md). Choose [panel configuration](boot-configuration.md), [resources and tenants](boot-resources.md), [forms](boot-forms.md), [tables and sources](boot-tables.md), [actions](boot-actions.md) or [compiler diagnostics](compile-errors.md).

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../../test-and-deploy/set-up-tests.md#smoke-tests)
- Reference: [Testing helpers and assertions](https://docs.rs/halogen/latest/halogen/testing/)
