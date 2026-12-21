---
title: How Halogen fits together
description: Understand the parts of a panel and the boundaries between declarations, requests, records and rendering.
type: explanation
related:
  - concepts/request-lifecycle
  - users-and-access/authorization
  - concepts/schema-and-renderers
---

Halogen connects your application's records to pages your team can use. A resource declares a form, a table and record operations; its panel supplies routes, access and navigation. Start with the boundary you need to understand, then follow its guide to implement the behaviour.

## The parts and their owners

| Part | Responsibility | Shop example |
|---|---|---|
| Panel | Application area with its access rule, renderer and registered pages | `/admin` |
| Resource | Record workflow over a model or record store | `OrderResource` |
| Field | Input bound to a typed model column | Order number |
| Column | A cell displayed in a table | Customer name |
| Layout component | Arrangement of fields or entries | Order details section |
| Action | Authorized operation with typed input | `MarkAsShipped` |
| Infolist | Read-only arrangement of entries | An order's View page |
| Widget | Summary or chart inside a page | Weekly revenue |
| Renderer | Browser implementation of the schema | `halogen_react::React` |

A model owns stored data. A resource determines how the panel uses it. Registering a model alone doesn't expose records or create panel routes.

## Guides

- [How a panel handles a request](request-lifecycle.md) follows a visit through middleware, scopes and policies.
- [Declarations, the schema and the renderer](schema-and-renderers.md) explains the server and browser boundary.
- [Types, boot checks and request checks](type-safety.md) locates each guarantee.
- [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes) separates finding records from authorizing operations.
- [The life of a write](writes.md) follows validation, persistence and events.
- [One panel, three interfaces](../../integrations/index.md#three-doors) compares pages, MCP and the HTTP API.
- [Where a panel spends its time](../../test-and-deploy/performance.md#where-the-time-goes) explains database, transfer and browser costs.
- [Security boundaries and responsibilities](../../test-and-deploy/security.md) identifies the application's obligations.

## Reference

Use the [shared schema reference](../../shared/schema.md) for wire definitions and [resource definition](../../resources/definition.md) for declaration options. The [panel configuration reference](../reference/configuration.md) owns panel defaults.

## Why it works this way

Halogen uses Laravel Rust's models, policies and services rather than requiring a second application stack. Its versioned schema separates server decisions from browser drawing. The same contract serves Rust and Go, and each language expresses declarations in its own idiom.

Read [Laravel foundations](../getting-started/new-to-laravel.md) before building if those framework services are unfamiliar. Use [testing](../../test-and-deploy/index.md) to check the resulting workflow.

## See also

- Tutorial: [Build the Shop](../tutorial/index.md)
- How-to: [Define and register a resource](../../resources/index.md#create-a-resource)
- Testing: [Test authorization](../../test-and-deploy/test-resources.md#authorization)
