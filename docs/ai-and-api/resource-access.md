---
title: Choosing What AI Can Do
description: Choose which records, fields and actions the assistant and MCP clients can use.
type: how-to
related:
  - integrations/assistant
  - integrations/mcp-server
  - integrations/http-api
  - test-and-deploy/test-extensions
prerequisites:
  - integrations
api:
  rust: halogen::ai::AiAccess
  go: halogenhq.dev/halogen/ai.Access
---

Use one declaration to let the assistant and MCP clients ship orders while keeping order notes private.

::include[../../rust/examples/shop/src/admin/resources/orders.rs#integrations/resource-access/orders]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/admin/orders.go#integrations/resource-access/orders]{meta='title="admin/orders.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Resource access | `ResourceHooks::ai`, `StoreHooks::ai` | `Resource.AI`, `StoreResource.AI` | Sets AI access independently of the [HTTP API](http-api.md). |
| Read access | `AiAccess::read` | `ai.NewReadAccess` | Opens discovery, lists, records and available search. The default. |
| Closed resource | `AiAccess::none` | `ai.NewAccess` | Starts with no operations. |
| Writes | `create`, `update`, `delete` | `Create`, `Update`, `Delete` | Enables each operation separately. |
| Action | `action` | `Action` | Opens a record or resource action. |
| Custom tool | `action_with` | `ActionWith` | Gives a record action its own description and input. |
| Bulk action | `bulk_action` | `BulkAction` | Offers a toolbar action on a selection. |
| Relation manager | `relation_manager` | `RelationManager` | Allows the manager's link and unlink operations. |
| Description | `description` | `Description` | Tells the model when to use the resource. |
| Excluded fields | `without_fields` | `WithoutFields` | Keeps model columns out of reads and writes for everyone. |

## Keep fields from every AI

Review each resource before enabling either interface. Use the policy's :rust[`view`]:go[`View`] check to restrict access to individual records. Omitting a View page alone leaves records readable.

Entries follow :rust[`visible_for` and `visible_with`]:go[`VisibleFor` and `VisibleFunc`]. A relationship field also checks the related record's visibility. Exclude a column explicitly to remove it from shared context, writes, search, filters, sorting, groups and summaries as well. Excluding a foreign key also hides its relationship.

Computed columns and entries could reveal the excluded value, so Halogen omits them. Instead of :rust[`record_title`]:go[`RecordTitleFunc`], the tools use :rust[`record_title_attribute`]:go[`RecordTitleAttribute`] or the record key. Search results lose their details and action outcomes lose their titles.

## Describe an action

Register a record action in :rust[`record_actions`]:go[`RecordActions`] or a record page's header. Register bulk actions in :rust[`toolbar_actions`]:go[`ToolbarActions`]. The panel checks registration at boot. For example, deleting a record requires :rust[`DeleteAction`]:go[`action.NewDeleteAction`] among the record actions or a record page's header actions.

:::rust
Configure `ActionTool::description` in `action_with`. Use `input::<T>()` for a tool input that implements `Input` and converts into the modal input.
:::

:::go
Set `Description` on `ai.NewActionTool()` and pass the tool to `ActionWith`. Use `Input` with a conversion function. The boot check compares the function's result type with the modal input.
:::

The modal's validation rules apply after conversion. The original action still authorizes and handles the request.

## Change a relationship

Register the manager in :rust[`relation_managers` or `record_sub_navigation`]:go[`RelationManagers` or `RecordSubNavigation`]. The [tools](mcp-server.md#ai-tools) describe its supported operations and join row input. Changing a link requires `write`. The manager checks access to the owner and applies the related resource's policy to each key. For an attach, supply the fields from :rust[`join_row_form`]:go[`JoinRowForm`].

## Open an action outside a resource

Register the action in exactly one page header or on the panel with :rust[`Panel::action`]:go[`Actions` and `action.NewPanelAction`]. Expose it separately on the MCP server, assistant or API. A panel action with no caller fails the boot check. A page action also requires access to that page.
