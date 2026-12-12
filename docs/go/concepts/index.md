---
title: How Halogen fits together
description: Follow a Shop order through a Go resource, the panel’s policies and the renderer that draws its pages.
type: explanation
related:
  - concepts/request-lifecycle
  - concepts/authorization
  - concepts/schema-and-renderers
---

An order starts as a Go model. To let staff find it, inspect its items and mark it shipped, declare a resource and register it with the panel. The panel adds the routes and checks who can use them.

## The parts and their owners

| Part | What you declare | Example in Shop |
|---|---|---|
| Panel | The access ability, renderer and resources for one area | `admin.Panel()` at `/admin` |
| Resource | The forms, lists and operations for a model | `admin.Orders()` over `models.Order` |
| Field | An input bound to a model field | `form.NewTextInput(&o.Number)` |
| Column | The value shown in a table cell | The customer's name |
| Layout | How controls or entries share the available space | Order details beside Status |
| Action | A task, its authorization and its handler | `MarkAsShipped` |
| Infolist | The values a reader can inspect on a View page | The order total and shipping address |
| Widget | A summary on a page | Revenue by week |
| Renderer | The package that draws the page in the browser | `react.New()` |

Adding a field to the model doesn't create a control for it. The resource's form decides how staff enter it, and its policy decides which operations they can perform.

## Guides

- [How a panel handles a request](request-lifecycle.md) follows a visit through middleware, the resource query and the policy.
- [Declarations, the schema and the renderer](schema-and-renderers.md) explains what the server sends the browser.
- [Types, boot checks and request checks](type-safety.md) explains when you learn that a field or a registration is invalid.
- [Security boundaries and responsibilities](security.md) identifies the decisions your application makes.

## Reference

Use the [shared schema reference](../../shared/schema.md) to read a declaration as the renderer receives it. [Form values and their lifecycle](../forms/form-state.md) follows the values that change while the user edits a record.

## Why it works this way

Shop uses Laravel for Go's existing models and authentication. The resource adds the decisions specific to the admin panel. For example, a user can have permission to view a delivered order and still be unable to ship it again.

Halogen sends the browser a versioned description of the page and the data for this request. That lets the same renderer draw both editions' pages while Go handlers retain the model and user types.

## See also

- How-to: [Decide who may use a panel](../users-and-access/panel-access.md)
- How-to: [Write an action](../actions/write-an-action.md)
- Testing: [Test forms](../testing/forms.md)
