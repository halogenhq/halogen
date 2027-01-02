# Choosing What AI Can Do

Choose which records, fields and actions the assistant and AI apps can use.

## Introduction

The [assistant](assistant.md) and the AI apps that connect to your [MCP server](mcp-server.md) reach only the resources you open to them. To open one, add the `AI` method to the resource and choose what AI may do there:

```go title="admin/orders.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the resource of the orders, which AI reads, ships and deletes.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextarea(&o.Notes))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number), table.NewTextColumn(&o.Status))
		}).
		RecordActions(action.NewRecordAction(MarkAsShipped{}), action.NewDeleteAction()).
		ToolbarActions(action.NewBulkAction(MarkSelectedAsShipped{})).
		AI(func(o *models.Order) *ai.Access {
			return ai.NewReadAccess().
				Description("Orders awaiting shipment or already with the carrier.").
				Delete().
				Action[MarkAsShipped]().
				BulkAction[MarkSelectedAsShipped]().
				WithoutFields(&o.Notes)
		})
}

```

A user may then ask the assistant about the orders, and ask it to ship one or delete one. The order's notes stay hidden from AI, even if the user can read them on the page.

A resource without this method is closed. The assistant can't read its records, and a message can't share its list, its form or a page of a record. If a user asks about it, the assistant says that it isn't open.

This method covers the assistant and the MCP server together. The [HTTP API](http-api.md) has a method of its own. You may use both on a resource with [data from another source](../resources/custom-data-sources.md) too.

The user's own permissions still apply. Opening an operation here never lets a user do more than your [policies](../users/authorization.md) allow.

## Opening a resource

`ai.NewReadAccess` opens the lists, the records and the search, and nothing that changes a record.

### Letting AI write records

To let AI write as well, add the `Create`, `Update` and `Delete` methods you need. Here, AI may add and edit categories, but not delete them:

```go title="admin/categories.go"

func categories() *Resource[models.Category] {
	return Categories().AI(func(*models.Category) *ai.Access {
		return ai.NewReadAccess().Create().Update()
	})
}

```

AI writes through the resource's form, so your validation rules check every value. If the form requires something AI can't send, such as a file, AI can't create the record. It is told which field is the reason.

Before you open `delete`, the resource needs a delete button on its rows or in the header of a record's page. The default menu of a row has one.

### Opening the whole panel

If AI may read most of your panel, you may open every resource at once. Call `OpenToAI` in the panel's `ResourcesFunc` method:

```go title="admin/panel.go"

func openToAI(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.ResourcesFunc(func(_ halogen.PanelResource[models.User], additions *halogen.ResourceAdditions[models.User]) *halogen.ResourceAdditions[models.User] {
		return additions.OpenToAI()
	})
}

```

AI may then read every resource without an `AI` method, including those you add later. A resource with the method keeps what the method says.

### Closing a resource

In a panel that you opened as a whole, some resources may be none of AI's business. Start those from `ai.NewAccess` and add nothing:

```go title="admin/customers.go"

func customers() *Resource[models.Customer] {
	return Customers().AI(func(*models.Customer) *ai.Access {
		return ai.NewAccess()
	})
}

```

You may also add single operations to it. For example, AI could run an action on a resource whose records it can't list.

:::warning
Turning off a resource's View page doesn't hide its records from AI. To hide some records, use the policy's `View` method. To hide all of them, close the resource.
:::

### Opening the resource of a plugin

A [plugin](../plugins/index.md) can't open its own resources, so you decide which ones AI may use. This panel opens the suppliers of a plugin and nothing else:

```go title="admin/panel.go"

func openSuppliers(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.ResourcesFunc(func(resource halogen.PanelResource[models.User], additions *halogen.ResourceAdditions[models.User]) *halogen.ResourceAdditions[models.User] {
		if resource.Labels().Slug == "suppliers" {
			return additions.OpenToAI()
		}
		return additions
	})
}

```

If the plugin gave the resource an `AI` method, you open all that the method names, which may include writes and actions. The plugin's README should list them. Without the method, you open reading.

### Describing a resource

The model decides by itself which resource to look at. If the name isn't enough, use the `Description` method to say what the resource holds. The first example on this page does so for orders.

## Hiding fields

AI sees the same fields as the user it works for. If `VisibleFor` or `VisibleFunc` hides a field from a user, it hides the field from AI too. A field that shows a related record also needs that record to be visible.

To hide a column from AI for everyone, pass it to the `WithoutFields` method, as the orders do with their notes. AI can't read, write, search, filter, sort, group or add up that column. The assistant doesn't receive it either when a user [shares a form](assistant.md#sharing-what-is-on-the-page).

On a resource where you hide a column, Halogen also removes what could give its value away:

- If you hide a foreign key, its relationship is hidden too.
- Columns and entries with a computed value are left out.
- A record is named by its `RecordTitleAttribute` or its key, and never by `RecordTitleFunc`.
- Search results have no details. The outcome of an action doesn't name its records.

Your own closures still see every column. If a filter, a tab or an action reads a field you hid, AI may learn something about its value from the results.

:::warning
The assistant sends what it reads to your AI provider, and an AI app sends it to the company that makes it. Hide every column that must not leave your application.
:::

### Naming what a discussion's answer reads

If the resource has a discussion, your team may ask the assistant there. Everyone who opens the record reads the answer, so it reads only the columns that you name with `DiscussionFields`. The page about collaboration explains [how to choose them](../panels/collaboration.md#discussion-fields).

## Opening actions

### Actions on a record or a selection

To let AI run an [action](../actions/index.md), pass it to the `Action` method. For a [bulk action](../actions/bulk-actions.md), use `BulkAction`. The orders above open one of each, so AI can ship one order or many.

The resource must also show the action to your team. An action goes on the rows, in the header of a page or in the toolbar, and a bulk action goes in the toolbar. If you open one that the resource doesn't have, the panel doesn't start. The message says which.

AI can't run the action that [copies a record](../actions/built-in-actions.md#copying-a-record), and the panel says so if you open it. Open `Create` instead, so AI can read a record and create another one like it.

The assistant asks the user before it runs an action, even one that changes nothing. If AI only has to look something up, such as where a parcel is, add a resource with [data from another source](../resources/custom-data-sources.md) and open it for reading. The assistant reads its records without asking.

### Explaining an action to the model

The model knows an action only by its label. If that isn't clear, use `ActionWith` instead of `Action`. It takes a tool from `ai.NewActionTool`, whose `Description` method tells the model what the action does and when to run it:

```go title="admin/products.go"
return Products().
	RecordActions(action.NewRecordAction(Restock{})).
	AI(func(*models.Product) *ai.Access {
		return ai.NewReadAccess().ActionWith[Restock](ai.NewActionTool().
			Description("Add a delivery to the stock. A carton holds 12 units.").
			Input(unitsIn))
	})
```

This action opens a [modal](../actions/modals.md) that asks for a number of units. By default, the model fills in the same fields as the user. A delivery note counts cartons, so the example gives the model an input of its own with the tool's `Input` method. You write a type for the input and convert it into what the modal takes:

```go title="admin/restock.go"

// Delivery is what the model reads from a delivery note.
type Delivery struct {
	Cartons int `json:"cartons"`
}

func unitsIn(delivery Delivery) RestockInput {
	return RestockInput{Quantity: delivery.Cartons * 12}
}

```

The modal's rules then check the result, and the action still decides who may run it.

The call is refused if the model sends a value that your type doesn't have. The function must return the modal's input type. If it returns another one, the panel doesn't start.

`ActionWith` takes an action on a record or on the whole resource. For a bulk action, use `BulkAction` and choose a clear label.

### Linking related records

A [relation manager](../resources/managing-relationships.md) can link records that already exist, such as the tags of a product. To open it to AI, use the `RelationManager` method:

```go title="admin/products.go"
return Products().
	RelationManagers(TagsManager()).
	AI(func(p *models.Product) *ai.Access {
		return ai.NewReadAccess().RelationManager(&p.Tags)
	})
```

The resource must show the manager on its Edit page or as a [page of its own](../resources/record-pages.md). A manager that appears only on the View page stays closed to AI. Depending on the relationship, AI may then attach and detach records, or associate and dissociate them. If a link holds values of its own, AI fills in the fields of your `JoinRowForm`.

The user must be allowed to edit the owner. If the manager is a page of its own, being allowed to see the owner is enough. The policy of the related resource also checks each record. An access token needs the `write` scope.

### Actions outside a resource

Some actions belong to no resource. One may be in the header of a [page or dashboard](../panels/custom-pages.md). Another may have no button at all, because only AI and scripts run it.

To add an action without a button to the panel, use `Actions` with `action.NewPanelAction`. Then open it on each service that may run it. This panel lets the assistant, AI apps and scripts cancel the unpaid orders:

```go title="admin/panel.go"

func withCancelUnpaidOrders(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.
		Actions(action.NewPanelAction(CancelUnpaidOrders{})).
		Assistant(assistant.New().Action[CancelUnpaidOrders]()).
		MCP(mcp.New().Action[CancelUnpaidOrders]()).
		API(api.New().Action[CancelUnpaidOrders]())
}

```

You write such an action like one of the [user menu](../panels/navigation.md#user-menu), because neither needs a record. For an action in a page's header, leave out the first line and open it on the service alone. The user then needs access to that page too.

Each action must be in one place, either one page or the panel. If you add an action to the panel and open it nowhere, the panel doesn't start.

## Available methods

| Option | Method | Does |
|---|---|---|
| Resource access | `Resource.AI`, `StoreResource.AI` | Sets what the assistant and the MCP server may do. |
| Starting point | `ai.NewReadAccess`, `ai.NewAccess` | Opens reading, or nothing. |
| Many resources | `ResourceAdditions.OpenToAI` | Opens the resources of the panel or of a plugin. |
| Writes | `Create`, `Update`, `Delete` | Opens each operation separately. |
| Description | `Description` | Tells the model what the resource holds. |
| Hidden fields | `WithoutFields` | Keeps columns out of everything AI reads and writes. |
| Discussions | `DiscussionFields` | Lets the assistant answer in a record's discussion, from the columns that you name. |
| Actions | `Action`, `BulkAction` | Opens an action on a record, on a selection or on no record. |
| Action tool | `ActionWith`, with `ai.NewActionTool`, `Description` and `Input` | Explains an action, or gives it a simpler input. |
| Relationships | `RelationManager` | Opens linking and unlinking related records. |
| Panel action | `Panel.Actions` | Adds an action that belongs to no resource. |
