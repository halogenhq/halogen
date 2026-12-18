---
title: Choose what each resource opens to AI
description: Declare in one fn ai what the assistant and MCP clients may read, write and run on a resource, and keep fields from both.
type: how-to
related:
  - integrations/mcp-server
  - integrations/assistant
  - shared/ai-tools
  - testing/mcp
prerequisites:
  - integrations
---

One declaration rules both of the panel's AI interfaces: the [in-panel assistant](assistant.md) and the [MCP server](mcp-server.md). It never widens what a user may do. The user's policies still decide each record, and a client's scopes or the assistant's approvals come on top.

## Declare what a resource opens

A resource opens its reads to AI unless its `fn ai` says otherwise, so review each one before you turn on either interface. `AiAccess::none()` keeps a resource out of discovery and refuses every tool on it.

Declare `fn ai() -> AiAccess<Self>` beside `form` and `table` in the `#[halogen::resource]` implementation. A resource over a [record store](../resources/record-stores.md) declares it in its `StoreHooks`.

::include[../../../rust/examples/shop/src/admin/resources/orders.rs#integrations/resource-access/orders]{meta='title="src/admin/resources/orders.rs"'}

The assistant and MCP clients read the orders, delete them and run both shipping actions of `crate::admin::actions`. `without_fields` keeps the order's notes from all of them, an admin's included.

| Method | Effect |
|---|---|
| `read()` | Opens discovery, lists, reads and search where the resource has it |
| `none()` | Starts with every operation closed |
| `create()`, `update()`, `delete()` | Opens each write on its own |
| `action::<A>()` | Opens a record action, or an action on the resource as a whole |
| `bulk_action::<A>()` | Opens an action on a selection |
| `description(..)` | Tells the model when to use the resource |
| `without_fields([..])` | Keeps columns from every AI, an admin's included |

The boot check refuses an access that opens an action, a bulk action or a delete that the resource doesn't run. A delete needs `DeleteAction` among the resource's record actions or a record page's header actions.

## Keep fields from every AI

A record leaves out what the panel hides from the user: a field that the form, the table or the View page hides, an entry whose `visible_for` or `visible_with` refuses this record, and the related record of a hidden relationship field. `without_fields` goes further. It takes a column out of the results, the search, the filters, the sorts, the groups and the summaries, and closes the ways around it:

- A foreign key takes its relationship along. Without `user_id`, no AI reads that user's name, or searches, filters, sorts or groups by it.
- A closure may read any column, so computed columns and entries leave the results. A record's values come as its model serializes them, beside the entries of the relationships that stay.
- The value of `record_title_attribute` stands in for the title that `record_title` computes, or the route key where that attribute is kept out too. The global search titles its matches the same way, without details.
- A run's outcomes carry no title, queued or not.
- The assistant never sends a kept field to its provider, in a tool's result, a shared record or a shared form.

## Open an action outside a resource

An action that belongs to no resource opens through the interface that runs it: one page's header action, or a [`PanelAction`](../actions/placing-actions.md) that `Panel::action::<A>()` adds.

- `Mcp::action::<A>()` lets MCP clients run it without `resource`, under an `actions` scope over every resource.
- `Assistant::action::<A>()` lets the assistant propose it, for its user to approve.

The action's own `authorize` decides, after the page's for a header action. The panel fails to boot when the assistant names an action that no page or panel adds, or that several do.

## See also

- How-to: [Serve an MCP server](mcp-server.md)
- How-to: [Add the in-panel assistant](assistant.md)
- Reference: [AI tools, results and confirmation](../../shared/ai-tools.md)
- Testing: [Test the MCP server](../testing/mcp.md)
