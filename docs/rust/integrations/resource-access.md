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

One declaration rules both of the panel's AI interfaces: the [assistant](assistant.md) and the [MCP server](mcp-server.md). It never widens what a user may do. The user's policies still decide each record, and a client's scopes or the assistant's approvals come on top.

## Declare what a resource opens

A resource opens its reads to AI unless its `fn ai` says otherwise, so review each resource before you turn on either interface. `AiAccess::none()` keeps a resource out of discovery and refuses every tool on it.

`fn ai() -> AiAccess<Self>` is a method of the resource's `ResourceHooks` implementation, the one that `#[halogen::resource]` marks, beside `form` and `table`. A resource over a [record store](../../resources/record-stores.md) declares it in its `StoreHooks`. These are Shop's orders:

::include[../../../rust/examples/shop/src/admin/resources/orders.rs#integrations/resource-access/orders]{meta='title="src/admin/resources/orders.rs"'}

The assistant and MCP clients read the orders, delete them, and run `MarkAsShipped` on one order and `MarkSelectedAsShipped` on a selection. `without_fields` keeps the orders' notes from all of them, an admin's included.

| Method | Effect |
|---|---|
| `read()` | Opens discovery, lists and reads, and search where the resource has it. A resource without `fn ai` opens this |
| `none()` | Opens nothing |
| `create()`, `update()`, `delete()` | Opens each write on its own |
| `action::<A>()` | Opens an action that the resource runs on a record or on none |
| `action_with::<A>(..)` | Opens an action with a tool of its own: its description and its input |
| `bulk_action::<A>()` | Opens a bulk action of the resource's toolbar |
| `relation_manager::<M>()` | Opens what the relation manager `M` links to a record and unlinks from it |
| `description(..)` | Tells the model what the records are and when to use them |
| `without_fields([..])` | Keeps columns from every AI, an admin's included |

`action_with::<A>(|tool| ..)` gives an action of the resource's records a tool of its own. `description(..)` tells the model what the action does and when to run it. `input::<T>()` takes `T`, an `Input` that converts into the action's, in place of the modal's input, so the model fills a simpler shape than the panel's modal. The modal's rules check the input that `T` converts into, and the action's `authorize` and `handle` stay its own. `describe-resources` gives the action's description, and `T`'s JSON Schema as its input. The Forge's `Publish` tells the model that it publishes now, or at the time that the editor gives.

`relation_manager::<M>()` opens a manager that the resource lists in `relation_managers` or `record_sub_navigation`. `run-action` then takes the relation's name in `relationship`, the key of the record whose relation changes in `record`, and the related records in `keys`, with `attach`, `associate`, `detach` or `dissociate` as its `action`. An attach writes its join rows with `input`, as the manager's `join_row_form` takes them. `describe-resources` lists each relation that the user reaches, with the actions that its manager offers and the join row's input. A detach and a dissociate wait for the user's confirmation, as the panel's modal asks for it. The manager runs as on the record's edit page: the record's `update` and the related resource's policy decide, and a credential needs the `write` scope. The Forge opens the posts' tags, so an editor's agent tags a post.

The panel fails to boot when `fn ai` opens what the resource doesn't run. An action must be in `record_actions`, a page's header actions or `toolbar_actions`, a bulk action in `toolbar_actions`, and a relation manager in `relation_managers` or `record_sub_navigation`. A delete needs `DeleteAction` among the record actions or a record page's header actions, or the boot names the resource:

```text
OrderResource's `ai` opens deleting a record, which the resource doesn't run: show `DeleteAction` in `record_actions` or a record page's header actions
```

## Keep fields from every AI

A record leaves out what the panel hides from the user:

- A field that the form, the table or the View page hides.
- An entry that `visible_for` hides from this user, or that `visible_with` hides for this record.
- The related record of a relationship field that the user may not see.

`without_fields` goes further. It takes a column out of the results, the search, the filters, the sorts, the groups and the summaries, keeps the write tools from setting it, and closes the ways around it:

- A foreign key takes its relationship along. Without `customer_id`, no AI reads the customer's name, or searches, filters, sorts or groups by it.
- A closure may read any column, so computed columns and entries leave the results. A record's values come as its model serializes them, beside the entries of the relationships that stay.
- The value of `record_title_attribute` stands in for the title that `record_title` computes, or the route key where that attribute is kept out too. The global search titles its matches the same way, without details.
- A run's outcomes carry no record title, queued or not.
- The assistant never sends a kept field to its provider, in a tool's result, a shared record or a shared form.

## Open an action outside a resource

An action that belongs to no resource is one page's header action, or a [`PanelAction`](../actions/placing-actions.md#in-the-user-menu) that `Panel::action::<A>()` adds. Each interface opens it on its own:

- `Mcp::action::<A>()` lets MCP clients run it through `run-action` without `resource`, under an `actions` scope over every resource.
- `Assistant::action::<A>()` lets the assistant propose it, for its user to approve.

A header action passes the page's access check first. The action's own `authorize` then decides.

The boot looks for the action in exactly one place, one page's header or the panel. It fails when no page runs it and the panel doesn't add it, when several pages run it, and when a page runs it and the panel adds it too:

```text
its MCP server opens the action `rebuild-index`, which no page of the panel runs and the panel doesn't add: add it to a page's header actions, or to the panel with `Panel::action`
```

The assistant's problem starts with "its assistant proposes". An action that `Panel::action` adds and that none of the HTTP API, the MCP server and the assistant opens fails the boot too.

## See also

- How-to: [Serve an MCP server](mcp-server.md)
- How-to: [Add the in-panel assistant](assistant.md)
- Reference: [AI tools, results and confirmation](../../shared/ai-tools.md)
- Testing: [Test the MCP server](../testing/mcp.md)
