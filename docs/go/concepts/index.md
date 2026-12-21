---
title: How Halogen fits together
description: Follow a Shop order through a Go resource, the panel’s policies and the renderer that draws its pages.
type: explanation
related:
  - concepts/request-lifecycle
  - users-and-access/authorization
  - concepts/schema-and-renderers
---

An order starts as a Go model. To let staff find it, inspect its items and mark it shipped, [declare a resource](../../resources/index.md#create-a-resource) and register it on the panel. The panel adds the routes and checks who can use them. Start with the boundary you need to understand, then follow its guide.

## The parts and their owners

| Part | What you declare | Example in Shop |
|---|---|---|
| Panel | The access ability, renderer and resources for one area | `admin.Panel()` at `/admin` |
| Resource | The forms, lists and operations for a model or a record store | `admin.Orders()` over `models.Order` |
| Field | An input bound to a model field | `form.NewTextInput(&o.Number)` |
| Column | The value shown in a table cell | The customer's name |
| Layout | How controls or entries share the available space | Order details beside Status |
| Action | A task, its authorization and its handler | `MarkAsShipped` |
| Infolist | The values a reader can inspect on a View page | The order total and shipping address |
| Widget | A summary on a page | Revenue by week |
| Renderer | The package that draws the page in the browser | `react.New()` |

A model owns stored data, and a resource decides how the panel uses it. Adding a field to the model creates no control for it: the resource's form decides how staff enter it, and its policy decides which operations they can perform.

## Guides

- [How a panel handles a request](request-lifecycle.md) follows a visit through middleware, the resource's query and the policy.
- [Declarations, the schema and the renderer](schema-and-renderers.md) explains what the server sends the browser.
- [Types, boot checks and request checks](type-safety.md) says when you learn that a field or a registration is invalid.
- [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes) separates finding records from authorizing operations.
- [The life of a write](writes.md) follows validation, storage and events.
- [One panel, three interfaces](../../integrations/index.md#three-doors) compares pages, MCP and the HTTP API.
- [Where a panel spends its time](../../test-and-deploy/performance.md#where-the-time-goes) explains the costs of the database, the transfer and the browser.
- [Security boundaries and responsibilities](../../test-and-deploy/security.md) names the decisions your application makes.

## Reference

The [shared schema reference](../../shared/schema.md) reads a declaration as the renderer receives it. [Form values and their lifecycle](../../forms/index.md#form-state) follows the values that change while the user edits a record.

## Why it works this way

Shop uses Laravel Go's own models, policies and authentication, so the panel needs no second application stack. The resource adds the decisions specific to the panel. A user may view a delivered order and still be unable to ship it again.

Halogen sends the browser a versioned description of the page and the data for this request. The same renderer draws the pages of Go and Rust, while each language writes its declarations in its own idiom and its handlers keep the model and user types.

Read [Laravel foundations](../getting-started/new-to-laravel.md) first if those framework services are new to you. [Testing a panel](../../test-and-deploy/index.md) checks the resulting workflow.

## See also

- Tutorial: [Build the Shop](../tutorial/index.md)
- How-to: [Define and register a resource](../../resources/index.md#create-a-resource)
- Testing: [Test authorization](../../test-and-deploy/test-resources.md#authorization)
