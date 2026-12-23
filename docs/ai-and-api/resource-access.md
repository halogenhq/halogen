---
title: Choosing What AI Can Do
description: Choose which records, fields and actions the assistant and AI apps can use.
type: how-to
related:
  - ai-and-api/assistant
  - ai-and-api/mcp-server
  - ai-and-api/http-api
  - testing/plugins-and-apis
prerequisites:
  - ai-and-api/index
api:
  rust: halogen::ai::AiAccess
  go: halogenhq.dev/halogen/ai.Access
  php: Halogen\Ai\AiAccess
---

## Introduction

By default, the [assistant](assistant.md) and the AI apps that connect to your [MCP server](mcp-server.md) may read every resource. They can't change anything. You may open more, or less, in the resource's :rust[`ai`]:go[`AI`]:php[`ai`] method:

::include[../../rust/examples/shop/src/admin/resources/orders.rs#integrations/resource-access/orders]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/admin/orders.go#integrations/resource-access/orders]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/app/Admin/OrderResource.php#integrations/resource-access/orders]{meta='title="app/Admin/OrderResource.php"'}

With this method, a user may ask the assistant to ship an order or delete one. The order's notes stay private, even if the user can read them on the page.

One method covers both the assistant and the MCP server. The [HTTP API](http-api.md) has a method of its own. A resource with [data from another source](../resources/custom-data-sources.md) has the same method.

The user's own permissions still apply. Opening an operation here never lets a user do more than your [policies](../users/authorization.md) allow.

## Opening a resource

### Letting AI write records

:rust[`AiAccess::read`]:go[`ai.NewReadAccess`]:php[`AiAccess::read`] opens the lists, the records and the search. To let AI write as well, add the :rust[`create`]:go[`Create`]:php[`create`], :rust[`update`]:go[`Update`]:php[`update`] and :rust[`delete`]:go[`Delete`]:php[`delete`] methods you need. In this example, AI may add and edit categories, but not delete them:

::include[../../rust/examples/shop/docs/integrations/src/resource_access.rs#integrations/resource-access/writes]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/integrations/resource-access/admin/resources.go#integrations/resource-access/writes]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Integrations/CategoryResource.php#integrations/resource-access/writes]{meta='title="app/Admin/CategoryResource.php"'}

AI writes through the resource's form, so your validation rules check every value. If the form requires something that AI can't send, such as a file, AI can't create the record and is told which field is the reason. To open `delete`, the resource must have a delete button on its rows or in the header of a record's page. The default menu of a row includes one.

### Closing a resource

If AI has no business with a resource, start from :rust[`AiAccess::none`]:go[`ai.NewAccess`]:php[`AiAccess::none`] and add nothing:

::include[../../rust/examples/shop/docs/integrations/src/resource_access.rs#integrations/resource-access/closed]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/integrations/resource-access/admin/resources.go#integrations/resource-access/closed]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Integrations/CustomerResource.php#integrations/resource-access/closed]{meta='title="app/Admin/CustomerResource.php"'}

You may also add single operations to it. For example, AI could run an action on a resource whose records it can't list.

:::warning
Turning off a resource's View page doesn't hide its records from AI. To hide some records, use the policy's :rust[`view`]:go[`View`]:php[`view`] method. To hide all of them, close the resource.
:::

### Describing a resource

The model decides by itself which resource to look at. If the name isn't enough, explain what the resource holds using the :rust[`description`]:go[`Description`]:php[`description`] method. The first example on this page does so for orders.

## Hiding fields [#keep-fields-from-every-ai]

AI sees the same fields as the user it works for. A field that a user can't see because of :rust[`visible_for` or `visible_with`]:go[`VisibleFor` or `VisibleFunc`]:php[`visibleFor`] is hidden from AI too. A field that shows a related record also needs that record to be visible.

To hide a column from AI for everyone, pass it to the :rust[`without_fields`]:go[`WithoutFields`]:php[`withoutFields`] method, as the orders do with their notes. AI can't read the column, write it, search in it, filter by it or sort by it. It can't group by it or add it up either, and the assistant doesn't receive it when a user [shares a form](assistant.md#sharing-what-is-on-the-page).

Halogen also removes what could give the value away:

- If you exclude a foreign key, its relationship is hidden too.
- Columns and entries with a computed value are left out.
- A record is named by its :rust[`record_title_attribute`]:go[`RecordTitleAttribute`]:php[`recordTitle` column] or its key, and never by :rust[`record_title`]:go[`RecordTitleFunc`]:php[`recordTitleUsing`].
- Search results have no details, and the outcome of an action doesn't name its records.

Your own closures still see every column. If a filter, a tab or a computed column reads a field that you left out, AI may learn something about its value from the results.

:::warning
The assistant sends what it reads to your AI provider, and an AI app sends it to the company that makes it. Exclude every column that must not leave your application.
:::

## Opening actions

### Actions on a record or a selection

To let AI run an [action](../actions/index.md), pass it to the :rust[`action`]:go[`Action`]:php[`action`] method. For a [bulk action](../actions/bulk-actions.md), use :rust[`bulk_action`]:go[`BulkAction`]:php[`bulkAction`]. The orders above open one of each, so AI can ship one order or many.

The resource must also show the action to your team. An action goes among the row's actions, in the header of a page or in the toolbar, and a bulk action goes in the toolbar. If you open one that the resource doesn't have, the panel doesn't start and tells you which.

### Explaining an action to the model

The model only knows an action by its label. If that isn't clear, use :rust[`action_with`]:go[`ActionWith`]:php[`actionTool`] instead of :rust[`action`]:go[`Action`]:php[`action`]. It :rust[passes you a tool, whose `description` method]:go[takes a tool from `ai.NewActionTool`, whose `Description` method]:php[takes a tool from `ActionTool::make`, whose `description` method] tells the model what the action does and when to run it:

::include[../../rust/examples/shop/docs/integrations/src/resource_access.rs#integrations/resource-access/describe-action]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/integrations/resource-access/admin/restock.go#integrations/resource-access/describe-action]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Restocked/ProductResource.php#integrations/resource-access/describe-action]{meta='title="app/Admin/ProductResource.php"'}

This action opens a [modal](../actions/modals.md) that asks for a number of units. By default, the model fills in the same fields as the user. A delivery note counts cartons, so the example gives the model an input of its own with the tool's :rust[`input`]:go[`Input`]:php[`input`] method. You write a type for the input and convert it into what the modal takes:

::include[../../rust/examples/shop/docs/integrations/src/resource_access.rs#integrations/resource-access/tool-input]{meta='title="src/admin/actions/restock.rs"'}

::include[../../go/examples/shop/docs/integrations/resource-access/admin/restock.go#integrations/resource-access/tool-input]{meta='title="admin/restock.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Restocked/Delivery.php#integrations/resource-access/tool-input]{meta='title="app/Admin/Actions/Delivery.php"'}

After the conversion, the modal's rules check the result. The action still decides who may run it.

:::rust
With `#[serde(deny_unknown_fields)]`, the call is refused if the model sends a value that your type doesn't have. Without it, the extra value is ignored.
:::

:::go
The call is refused if the model sends a value that your type doesn't have. The function must return the modal's input type. If it returns another one, the panel doesn't start.
:::

:::php
The closure takes your class and returns the modal's values by field. The call is refused if the model sends a value that your class doesn't have.
:::

:::rust
`action_with` takes an action on a record. For a resource action or a bulk action, use `action` or `bulk_action` and choose a clear label.
:::

:::go
`ActionWith` takes an action on a record or on the whole resource. For a bulk action, use `BulkAction` and choose a clear label.
:::

:::php
`actionTool` takes an action on a record or on the whole resource. For a bulk action, use `bulkAction` and choose a clear label.
:::

### Linking related records

A [relation manager](../resources/managing-relationships.md) can link records that already exist, such as the tags of a product. Open it to AI using the :rust[`relation_manager`]:go[`RelationManager`]:php[`relationManager`] method:

::include[../../rust/examples/shop/docs/integrations/src/resource_access.rs#integrations/resource-access/relationships]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/integrations/resource-access/admin/tags.go#integrations/resource-access/relationships]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Linked/ProductResource.php#integrations/resource-access/relationships]{meta='title="app/Admin/ProductResource.php"'}

The resource must show the manager on its record pages or in their [sub-navigation](../resources/record-pages.md). AI may then attach and detach records, or associate and dissociate them, depending on the relationship. If a link holds values of its own, AI fills in the fields of your :rust[`join_row_form`]:go[`JoinRowForm`]:php[`joinRowForm`].

The user must be allowed to edit the owner, because the manager is part of its edit page. If you show the manager as a [page of its own](../resources/record-pages.md), being allowed to see the owner is enough. The policy of the related resource also checks each record. An access token needs the `write` scope for this.

### Actions outside a resource [#open-an-action-outside-a-resource]

Some actions belong to no resource. One may sit in the header of a [page or dashboard](../panels/custom-pages.md). :rust[Another may have no button at all, because only AI and scripts run it.]:go[Another may have no button at all, because only AI and scripts run it.]:php[Another may be in the user menu.]

:rust[For an action without a button, add it to the panel with `Panel::action`. Then open it on each service that may run it. This panel lets all three cancel the unpaid orders:]:go[For an action without a button, add it to the panel with `Actions` and `action.NewPanelAction`. Then open it on each service that may run it. This panel lets all three cancel the unpaid orders:]:php[Open it on each service that may run it, using the `action` method. This panel lets AI apps and scripts cancel the unpaid orders, as its user menu does:]

::include[../../rust/examples/shop/docs/integrations/src/resource_access.rs#integrations/resource-access/panel-action]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/resource-access/admin/panel.go#integrations/resource-access/panel-action]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Snippets.php#integrations/resource-access/panel-action]{meta='title="app/Providers/AdminPanelProvider.php"'}

You define such an action as you would an action of the [user menu](../panels/navigation.md#user-menu). Neither of them needs a record. For an action in a page's header, leave out the :rust[first line]:go[first line]:php[menu item] and open it on the service alone. The user then needs access to that page too.

Each action must be in one place, either one page or the :rust[panel. If you add an action to the panel and open it nowhere, the panel doesn't start.]:go[panel. If you add an action to the panel and open it nowhere, the panel doesn't start.]:php[user menu. If you open an action that is in neither, the panel doesn't start.]

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Resource access | `ResourceHooks::ai`, `StoreHooks::ai` | `Resource.AI`, `StoreResource.AI` | `Resource::ai` | Sets what the assistant and the MCP server may do. |
| Starting point | `AiAccess::read`, `AiAccess::none` | `ai.NewReadAccess`, `ai.NewAccess` | `AiAccess::read`, `AiAccess::none` | Opens reading, which is the default, or nothing. |
| Writes | `create`, `update`, `delete` | `Create`, `Update`, `Delete` | `create`, `update`, `delete` | Opens each operation separately. |
| Description | `description` | `Description` | `description` | Tells the model what the resource holds. |
| Hidden fields | `without_fields` | `WithoutFields` | `withoutFields` | Keeps columns out of everything AI reads and writes. |
| Actions | `action`, `bulk_action` | `Action`, `BulkAction` | `action`, `bulkAction` | Opens an action on a record, on a selection or on no record. |
| Action tool | `action_with`, with `description` and `input` | `ActionWith`, with `ai.NewActionTool`, `Description` and `Input` | `actionTool`, with `ActionTool::make`, `description` and `input` | Explains an action, or gives it a simpler input. |
| Relationships | `relation_manager` | `RelationManager` | `relationManager` | Opens linking and unlinking related records. |
| Panel action | `Panel::action` | `Panel.Actions` | `Panel::userMenuItems` | Adds an action that belongs to no resource. |
