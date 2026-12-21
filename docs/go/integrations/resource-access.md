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

One declaration rules both of the panel's AI interfaces: the [assistant](assistant.md) and the [MCP server](mcp-server.md). It never widens what a user may do. The user's policies still decide each record, and a client's scopes or the assistant's approvals come on top.

## Declare what a resource opens

A resource opens its reads to AI unless its `AI` function says otherwise, so review each resource before you turn on either interface. `ai.NewAccess()` opens nothing: it keeps a resource out of discovery and refuses every tool on it.

The resource's `AI` setter takes a function of the model's probe that returns an `*ai.Access`, so the probe's fields name the columns. A resource over a [record store](../../resources/record-stores.md) has the same setter. These are Shop's orders:

::include[../../../go/examples/shop/admin/orders.go#integrations/resource-access/orders]{meta='title="admin/orders.go"'}

The assistant and MCP clients read the orders, delete them, and run `MarkAsShipped` on one order and `MarkSelectedAsShipped` on a selection. `WithoutFields(&o.Notes)` keeps the orders' notes from all of them, an admin's included.

| Setter | Effect |
|---|---|
| `ai.NewReadAccess()` | Opens discovery, lists and reads, and search where the resource has it. A resource without `AI` opens this |
| `ai.NewAccess()` | Opens nothing |
| `Create`, `Update`, `Delete` | Open each write on its own |
| `Action[A]` | Opens an action that the resource runs on a record or on none |
| `ActionWith[A](tool)` | Opens an action with a tool of its own: its description and its input |
| `BulkAction[A]` | Opens a bulk action of the resource's toolbar |
| `RelationManager(&o.Items)` | Opens what the relation manager over that relationship links to a record and unlinks from it |
| `Description(text)` | Tells the model what the records are and when to use them |
| `WithoutFields(&o.Notes)` | Keeps the columns from every AI, an admin's included |

`ActionWith[A](ai.NewActionTool())` gives an action of the resource's records a tool of its own. The tool's `Description` tells the model what the action does and when to run it. Its `Input` takes a function from a type of yours to the modal's input, as `func(in ShipOn) ShipInput`, so the model fills a simpler shape than the panel's modal. `describe-resources` gives the tool's description, and your type's JSON Schema as the action's input. A member that your type doesn't declare is refused, and the modal's rules check the input that your function returns. The action's `Authorize` and `Handle` stay its own. The Forge's `Publish` tells the model that it publishes now, or at the time that the editor gives.

`RelationManager` takes the probe's field of a relationship whose manager the resource lists in `RelationManagers` or its record sub-navigation. `run-action` then takes the relation's name in `relationship`, the key of the record whose relation changes in `record`, and the related records in `keys`, with `attach`, `associate`, `detach` or `dissociate` as its `action`. An attach writes its join rows with `input`, as the manager's [`JoinRowForm`](../../resources/relation-managers.md#show-the-join-rows-columns) takes them. `describe-resources` lists each relation that the user reaches, with the actions that its manager offers and the join row's input. A detach and a dissociate wait for the user's confirmation, as the panel's modal asks for it. The manager runs as on the record's edit page: the record's `Update` and the related resource's policy decide, and a credential needs the `write` scope. The Forge opens the posts' tags, so an editor's agent tags a post.

`Register` refuses an access that opens what the resource doesn't run. An action must be in `RecordActions`, a page's header actions or `ToolbarActions`, a bulk action in `ToolbarActions`, and a relation manager in `RelationManagers` or the record sub-navigation. A tool's `Input` must return the modal's input type. A delete needs `action.NewDeleteAction` among the record actions or a record page's header actions, or `Register` returns this problem under the resource's name:

```text
its AI access opens deleting a record, which the resource doesn't run: show action.NewDeleteAction in its RecordActions or a record page's header actions
```

## Keep fields from every AI

A record leaves out what the panel hides from the user:

- A field that the form, the table or the View page hides.
- An entry that `VisibleFor` hides from this user, or that `VisibleFunc` hides for this record.
- The related record of a relationship field that the user may not see.

`WithoutFields` goes further. It takes a column out of the results, the search, the filters, the sorts, the groups and the summaries, keeps the write tools from setting it, and closes the ways around it:

- A foreign key takes its relationship along. Without `&o.CustomerID`, no AI reads the customer's name, or searches, filters, sorts or groups by it.
- A function of the resource may read any column, so computed columns and entries leave the results. A record's values come as its model serializes them, beside the entries of the relationships that stay.
- The value of `RecordTitleAttribute` stands in for the title that `RecordTitleFunc` computes, or the route key where that attribute is kept out too. The global search titles its matches the same way, without details.
- A run's outcomes carry no record title, queued or not.
- The assistant never sends a kept field to its provider, in a tool's result, a shared record or a shared form.

## Open an action outside a resource

An action that belongs to no resource is one page's header action, or an [`action.Panel`](../actions/placing-actions.md#in-the-user-menu) that `action.NewPanelAction` wraps and the panel's `Actions` adds. Each interface opens it on its own:

- `mcp.New().Action[A]()` lets MCP clients run it through `run-action` without `resource`, under an `actions` scope over every resource.
- `assistant.New().Action[A]()` lets the assistant propose it, for its user to approve.

A header action passes the page's access check first. The action's own `Authorize` then decides.

`Register` looks for the action in exactly one place, one page's header or the panel. It returns a problem when no page runs it and the panel doesn't add it, when several pages run it, and when a page runs it and the panel adds it too:

```text
halogen: the admin panel: its MCP server opens the rebuild-index action, which no page of the panel runs and the panel doesn't add: add it to a page's HeaderActions, or to the panel with Actions
```

The assistant's problem starts with "its assistant opens". An action that `Actions` adds and that none of the HTTP API, the MCP server and the assistant opens is a problem too.

## See also

- How-to: [Serve an MCP server](mcp-server.md)
- How-to: [Add the in-panel assistant](assistant.md)
- Reference: [AI tools, results and confirmation](../../shared/ai-tools.md)
- Testing: [Test the MCP server](../testing/mcp.md)
