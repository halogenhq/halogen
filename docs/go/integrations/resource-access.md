---
title: Choose what each resource opens to AI
description: Declare with one AI function what the assistant and MCP clients may read, write and run on a Go resource, and keep fields from both.
type: how-to
related:
  - integrations/mcp-server
  - integrations/assistant
  - shared/ai-tools
  - testing/mcp
prerequisites:
  - integrations
---

One declaration rules both of the panel's AI interfaces: the in-panel assistant and the [MCP server](mcp-server.md). It never widens what a user may do. The user's policies still decide each record, and a client's scopes or the assistant's approvals come on top.

## Declare what a resource opens

A resource opens its reads to AI unless its `AI` function says otherwise, so review each one before you turn on either interface. `ai.NewAccess()` opens nothing: it keeps a resource out of discovery and refuses every tool on it.

A resource declares its access with `AI`, beside `Form` and `Table`, and one over a [record store](../resources/record-stores.md) has the same setter. These are Shop's orders:

::include[../../../go/examples/shop/admin/orders.go#integrations/resource-access/orders]{meta='title="admin/orders.go"'}

The assistant and MCP clients read the orders, delete them and run both shipping actions. `WithoutFields(&o.Notes)` keeps the orders' notes from all of them, an admin's included.

| Setter | Effect |
|---|---|
| `ai.NewReadAccess()` | Opens discovery, lists and reads, and search where the resource has it |
| `ai.NewAccess()` | Starts with every operation closed |
| `Create`, `Update`, `Delete` | Open each write on its own |
| `Action[A]` | Opens an action of one record, or of the resource as a whole |
| `BulkAction[A]` | Opens an action on a selection |
| `Description(text)` | Tells the model what the records are and when to use them |
| `WithoutFields(&o.Notes)` | Keeps the columns from every AI, an admin's included |

`Register` refuses an access that opens an action, a bulk action or a delete that the resource doesn't run. A delete needs `action.NewDeleteAction` among the resource's `RecordActions` or a record page's header actions.

## Keep fields from every AI

A record leaves out what the panel hides from the user: a field that the form, the table or the View page hides, an entry whose `VisibleFor` or `VisibleFunc` refuses this record, and the related record of a hidden relationship field. `WithoutFields` goes further. It takes a column out of the results, the search, the filters, the sorts, the groups and the summaries, and closes the ways around it:

- A foreign key takes its relationship along. Without `&o.UserID`, no AI reads that person's name, or searches, filters, sorts or groups by it.
- A function of the resource may read any column, so computed columns and entries leave the results. A record's values come as its model serializes them, beside the entries of the relationships that stay.
- The value of `RecordTitleAttribute` stands in for the title that `RecordTitleFunc` computes, or the route key where that attribute is kept out too. The global search titles its matches the same way, without details.
- A run's outcomes carry no title, queued or not.
- The assistant never sends a kept field to its provider, in a tool's result or a shared form.

## Open an action outside a resource

`mcp.New().Action[A]()` opens an action that belongs to no resource to MCP clients: a page's header action, or an [`action.Panel`](../actions/placing-actions.md) that the panel's `Actions` adds. A client runs it without `resource`, under an `actions` scope over every resource. The action's own `Authorize` decides, after the page's for a header action.

## See also

- How-to: [Serve an MCP server](mcp-server.md)
- Reference: [AI tools, results and confirmation](../../shared/ai-tools.md)
- Testing: [Test the MCP server](../testing/mcp.md)
- How-to: [Choose the assistant's provider](providers.md)
