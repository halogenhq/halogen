---
title: Choosing What AI Can Do
description: Choose which records, fields and actions the assistant and AI apps can use.
---

## Introduction

The [assistant](assistant.md) and the AI apps that connect to your [MCP server](mcp-server.md) reach only the resources you open to them. To open one, add the :rust[`ai`]:go[`AI`]:php[`ai`] method to the resource and choose what AI may do there:

::include[../../rust/examples/shop/docs/integrations/src/resource_access.rs#integrations/resource-access/orders]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/integrations/resource-access/orders/admin/orders.go#integrations/resource-access/orders]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Opened/OrderResource.php#integrations/resource-access/orders]{meta='title="app/Admin/OrderResource.php"'}

A user may then ask the assistant about the orders, and ask it to ship one or delete one. The order's notes stay hidden from AI, even if the user can read them on the page.

A resource without this method is closed. The assistant can't read its records, and a message can't share its list, its form or a page of a record. If a user asks about it, the assistant says that it isn't open.

This method covers the assistant and the MCP server together. The [HTTP API](http-api.md) has a method of its own. You may use both on a resource with [data from another source](../resources/custom-data-sources.md) too.

The user's own permissions still apply. Opening an operation here never lets a user do more than your [policies](../users/authorization.md) allow.

## Opening a resource

:rust[`AiAccess::read`]:go[`ai.NewReadAccess`]:php[`AiAccess::read`] opens the lists, the records and the search, and nothing that changes a record.

### Letting AI write records

To let AI write as well, add the :rust[`create`]:go[`Create`]:php[`create`], :rust[`update`]:go[`Update`]:php[`update`] and :rust[`delete`]:go[`Delete`]:php[`delete`] methods you need. Here, AI may add and edit categories, but not delete them:

::include[../../rust/examples/shop/docs/integrations/src/resource_access.rs#integrations/resource-access/writes]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/integrations/resource-access/admin/resources.go#integrations/resource-access/writes]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Integrations/CategoryResource.php#integrations/resource-access/writes]{meta='title="app/Admin/CategoryResource.php"'}

AI writes through the resource's form, so your validation rules check every value. If the form requires something AI can't send, such as a file, AI can't create the record. It is told which field is the reason.

Before you open `delete`, the resource needs a delete button on its rows or in the header of a record's page. The default menu of a row has one.

### Opening the whole panel

If AI may read most of your panel, you may open every resource at once. Call :rust[`open_to_ai`]:go[`OpenToAI`]:php[`openToAi`] in the panel's :rust[`resources_with`]:go[`ResourcesFunc`]:php[`resourcesUsing`] method:

::include[../../rust/examples/shop/docs/integrations/src/resource_access.rs#integrations/resource-access/open-panel]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/resource-access/admin/panel.go#integrations/resource-access/open-panel]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Snippets.php#integrations/resource-access/open-panel]{meta='title="app/Providers/AdminPanelProvider.php"'}

AI may then read every resource without an :rust[`ai`]:go[`AI`]:php[`ai`] method, including those you add later. A resource with the method keeps what the method says.

### Closing a resource

In a panel that you opened as a whole, some resources may be none of AI's business. Start those from :rust[`AiAccess::none`]:go[`ai.NewAccess`]:php[`AiAccess::none`] and add nothing:

::include[../../rust/examples/shop/docs/integrations/src/resource_access.rs#integrations/resource-access/closed]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/integrations/resource-access/admin/resources.go#integrations/resource-access/closed]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Integrations/CustomerResource.php#integrations/resource-access/closed]{meta='title="app/Admin/CustomerResource.php"'}

You may also add single operations to it. For example, AI could run an action on a resource whose records it can't list.

:::warning
Turning off a resource's View page doesn't hide its records from AI. To hide some records, use the policy's :rust[`view`]:go[`View`]:php[`view`] method. To hide all of them, close the resource.
:::

### Opening the resource of a plugin

A [plugin](../plugins/index.md) can't open its own resources, so you decide which ones AI may use. This panel opens the suppliers of a plugin and nothing else:

::include[../../rust/examples/shop/docs/integrations/src/resource_access.rs#integrations/resource-access/open-plugin]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/resource-access/admin/panel.go#integrations/resource-access/open-plugin]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Snippets.php#integrations/resource-access/open-plugin]{meta='title="app/Providers/AdminPanelProvider.php"'}

If the plugin gave the resource an :rust[`ai`]:go[`AI`]:php[`ai`] method, you open all that the method names, which may include writes and actions. The plugin's README should list them. Without the method, you open reading.

### Describing a resource

The model decides by itself which resource to look at. If the name isn't enough, use the :rust[`description`]:go[`Description`]:php[`description`] method to say what the resource holds. The first example on this page does so for orders.

## Hiding fields [#keep-fields-from-every-ai]

AI sees the same fields as the user it works for. If :rust[`visible_for` or `visible_with`]:go[`VisibleFor` or `VisibleFunc`]:php[`visibleFor`] hides a field from a user, it hides the field from AI too. A field that shows a related record also needs that record to be visible.

To hide a column from AI for everyone, pass it to the :rust[`without_fields`]:go[`WithoutFields`]:php[`withoutFields`] method, as the orders do with their notes. AI can't read, write, search, filter, sort, group or add up that column. The assistant doesn't receive it either when a user [shares a form](assistant.md#sharing-what-is-on-the-page).

On a resource where you hide a column, Halogen also removes what could give its value away:

- If you hide a foreign key, its relationship is hidden too.
- Columns and entries with a computed value are left out.
- A record is named by its :rust[`record_title_attribute`]:go[`RecordTitleAttribute`]:php[`recordTitle` column] or its key, and never by :rust[`record_title`]:go[`RecordTitleFunc`]:php[`recordTitleUsing`].
- Search results have no details.:rust[ The outcome of an action doesn't name its records.]:go[ The outcome of an action doesn't name its records.]

Your own closures still see every column. If a filter, a tab or an action reads a field you hid, AI may learn something about its value from the results.

:::warning
The assistant sends what it reads to your AI provider, and an AI app sends it to the company that makes it. Hide every column that must not leave your application.
:::

### Naming what a discussion's answer reads

If the resource has a discussion, your team may ask the assistant there. Everyone who opens the record reads the answer, so it reads only the columns that you name with :rust[`discussion_fields`]:go[`DiscussionFields`]:php[`discussionFields`]. The page about collaboration explains [how to choose them](../panels/collaboration.md#discussion-fields).

## Opening actions

### Actions on a record or a selection

To let AI run an [action](../actions/index.md), pass it to the :rust[`action`]:go[`Action`]:php[`action`] method. For a [bulk action](../actions/bulk-actions.md), use :rust[`bulk_action`]:go[`BulkAction`]:php[`bulkAction`]. The orders above open one of each, so AI can ship one order or many.

The resource must also show the action to your team. An action goes on the rows, in the header of a page or in the toolbar, and a bulk action goes in the toolbar. If you open one that the resource doesn't have, :rust[the panel doesn't start]:go[the panel doesn't start]:php[the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on]. The message says which.

AI can't run the action that [copies a record](../actions/built-in-actions.md#copying-a-record), and the panel says so if you open it. Open :rust[`create`]:go[`Create`]:php[`create`] instead, so AI can read a record and create another one like it.

The assistant asks the user before it runs an action, even one that changes nothing. If AI only has to look something up, such as where a parcel is, add a resource with [data from another source](../resources/custom-data-sources.md) and open it for reading. The assistant reads its records without asking.

### Explaining an action to the model

The model knows an action only by its label. If that isn't clear, use :rust[`action_with`]:go[`ActionWith`]:php[`actionTool`] instead of :rust[`action`]:go[`Action`]:php[`action`]. It :rust[passes you a tool, whose `description` method]:go[takes a tool from `ai.NewActionTool`, whose `Description` method]:php[takes a tool from `ActionTool::make`, whose `description` method] tells the model what the action does and when to run it:

::include[../../rust/examples/shop/docs/integrations/src/resource_access.rs#integrations/resource-access/describe-action]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/integrations/resource-access/admin/restock.go#integrations/resource-access/describe-action]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Restocked/ProductResource.php#integrations/resource-access/describe-action]{meta='title="app/Admin/ProductResource.php"'}

This action opens a [modal](../actions/modals.md) that asks for a number of units. By default, the model fills in the same fields as the user. A delivery note counts cartons, so the example gives the model an input of its own with the tool's :rust[`input`]:go[`Input`]:php[`input`] method. You write a type for the input and convert it into what the modal takes:

::include[../../rust/examples/shop/docs/integrations/src/resource_access.rs#integrations/resource-access/tool-input]{meta='title="src/admin/actions/restock.rs"'}

::include[../../go/examples/shop/docs/integrations/resource-access/admin/restock.go#integrations/resource-access/tool-input]{meta='title="admin/restock.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Restocked/Delivery.php#integrations/resource-access/tool-input]{meta='title="app/Admin/Actions/Delivery.php"'}

The modal's rules then check the result, and the action still decides who may run it.

:::rust
If the model sends a value that your type doesn't have, the value is ignored. To refuse the call instead, add `#[serde(deny_unknown_fields)]` to the type.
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

A [relation manager](../resources/managing-relationships.md) can link records that already exist, such as the tags of a product. To open it to AI, use the :rust[`relation_manager`]:go[`RelationManager`]:php[`relationManager`] method:

::include[../../rust/examples/shop/docs/integrations/src/resource_access.rs#integrations/resource-access/relationships]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/integrations/resource-access/admin/tags.go#integrations/resource-access/relationships]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Linked/ProductResource.php#integrations/resource-access/relationships]{meta='title="app/Admin/ProductResource.php"'}

The resource must show the manager on its Edit page or as a [page of its own](../resources/record-pages.md). A manager that appears only on the View page stays closed to AI. Depending on the relationship, AI may then attach and detach records, or associate and dissociate them. If a link holds values of its own, AI fills in the fields of your :rust[`join_row_form`]:go[`JoinRowForm`]:php[`joinRowForm`].

The user must be allowed to edit the owner.:rust[ If the manager is a page of its own, being allowed to see the owner is enough.]:go[ If the manager is a page of its own, being allowed to see the owner is enough.] The policy of the related resource also checks each record. An access token needs the `write` scope.

### Actions outside a resource [#open-an-action-outside-a-resource]

Some actions belong to no resource. One may be in the header of a [page or dashboard](../panels/custom-pages.md). :rust[Another may have no button at all, because only AI and scripts run it.]:go[Another may have no button at all, because only AI and scripts run it.]:php[Another may be in the user menu.]

:rust[To add an action without a button to the panel, use `Panel::action`. Then open it on each service that may run it.]:go[To add an action without a button to the panel, use `Actions` with `action.NewPanelAction`. Then open it on each service that may run it.]:php[Open such an action with the `action` method of each service that may run it.] This panel lets the assistant, AI apps and scripts cancel the unpaid orders:php[, as its user menu does]:

::include[../../rust/examples/shop/docs/integrations/src/resource_access.rs#integrations/resource-access/panel-action]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/resource-access/admin/panel.go#integrations/resource-access/panel-action]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Snippets.php#integrations/resource-access/panel-action]{meta='title="app/Providers/AdminPanelProvider.php"'}

You write such an action like one of the [user menu](../panels/navigation.md#user-menu), because neither needs a record. For an action in a page's header, leave out the :rust[first line]:go[first line]:php[menu item] and open it on the service alone. The user then needs access to that page too.

Each action must be in one place, either one page or the :rust[panel. If you add an action to the panel and open it nowhere, the panel doesn't start.]:go[panel. If you add an action to the panel and open it nowhere, the panel doesn't start.]:php[user menu. If you open an action that is in neither, the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on.]

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Resource access | `ResourceHooks::ai`, `StoreHooks::ai` | `Resource.AI`, `StoreResource.AI` | `Resource::ai` | Sets what the assistant and the MCP server may do. |
| Starting point | `AiAccess::read`, `AiAccess::none` | `ai.NewReadAccess`, `ai.NewAccess` | `AiAccess::read`, `AiAccess::none` | Opens reading, or nothing. |
| Many resources | `ResourceAdditions::open_to_ai` | `ResourceAdditions.OpenToAI` | `ResourceAdditions::openToAi` | Opens the resources of the panel or of a plugin. |
| Writes | `create`, `update`, `delete` | `Create`, `Update`, `Delete` | `create`, `update`, `delete` | Opens each operation separately. |
| Description | `description` | `Description` | `description` | Tells the model what the resource holds. |
| Hidden fields | `without_fields` | `WithoutFields` | `withoutFields` | Keeps columns out of everything AI reads and writes. |
| Discussions | `discussion_fields` | `DiscussionFields` | `discussionFields` | Lets the assistant answer in a record's discussion, from the columns that you name. |
| Actions | `action`, `bulk_action` | `Action`, `BulkAction` | `action`, `bulkAction` | Opens an action on a record, on a selection or on no record. |
| Action tool | `action_with`, with `description` and `input` | `ActionWith`, with `ai.NewActionTool`, `Description` and `Input` | `actionTool`, with `ActionTool::make`, `description` and `input` | Explains an action, or gives it a simpler input. |
| Relationships | `relation_manager` | `RelationManager` | `relationManager` | Opens linking and unlinking related records. |
| Panel action | `Panel::action` | `Panel.Actions` | `Panel::userMenuItems` | Adds an action that belongs to no resource. |
