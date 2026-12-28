# Lifecycle Hooks

Change form values, stop a write or replace the way a resource creates, saves and deletes records.

## Introduction

A lifecycle hook runs your code before or after Halogen changes a record. For example, your team may delete customers, but not while a customer still has orders to ship.

The `BeforeDelete` hook can check this. If you return an error, Halogen stops before moving the customer to the trash:

```go title="admin/customers.go"
import (
	"context"
	"net/http"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers keeps a customer whose order hasn't shipped yet, so that the
// order keeps its address.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny:     policies.ViewAnyCustomers,
			Create:      policies.CreateCustomer,
			Update:      policies.UpdateCustomer,
			Delete:      policies.DeleteCustomer,
			Restore:     policies.RestoreCustomer,
			ForceDelete: policies.ForceDeleteCustomer,
		}).
		SoftDeletes(func(c *models.Customer) **time.Time { return &c.DeletedAt }).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		BeforeDelete(keepOpenOrders).
		Form(func(c *models.Customer) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required().MaxLength(255))
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Sortable().Searchable())
		})
}

func keepOpenOrders(ctx context.Context, customer *models.Customer) error {
	open, err := model.Query[models.Order]().
		WhereEq("customer_id", customer.ID).
		WhereIn("status", []models.OrderStatus{models.OrderStatusPending, models.OrderStatusProcessing}).
		Count(ctx)
	if err != nil {
		return err
	}
	if open > 0 {
		return web.Errorf(http.StatusConflict, "%s has %d orders to ship. Ship or cancel them first.", customer.Name, open)
	}

	return nil
}

```

The [policy](../users/policies.md) decides who may delete a customer at all. The hook then decides whether this customer can go. It runs whether a delete [moves the customer to the trash](deleting-records.md) or removes them for good.

## Changing the values a form shows

You may change the values that a form starts with using the `MutateBeforeFill` hook. For example, if an order has shipped but has no shipping time, you may suggest the time the customer placed it:

```go title="admin/orders.go" preview="Order 10263 with the time it was placed filled in under Shipped at."
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders starts the shipment time of an order that left without one at
// the time it was placed.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		MutateBeforeFill(func(_ context.Context, data *form.FormData[models.Order], order *models.Order) error {
			left := order.Status == models.OrderStatusShipped || order.Status == models.OrderStatusDelivered
			if left && order.ShippedAt == nil {
				data.Set(&data.Record().ShippedAt, &order.PlacedAt)
			}
			return nil
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Required().MaxLength(20),
				form.NewDateTimePicker(&o.ShippedAt),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

```

The user can correct the suggestion before saving. Nothing is written until they save.

## Changing validated values

To change what Halogen writes, use `MutateBeforeCreate` when creating a record and `MutateBeforeSave` when editing one. Both run after validation.

For example, someone marks an order as shipped but leaves the shipping time blank. You may fill in the current time for them. Read the status with `FormData.Get` and set the time with `Set`:

```go title="admin/orders.go"
import (
	"context"
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders dates an order that the form ships without a time.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		MutateBeforeCreate(func(_ context.Context, data *form.FormData[models.Order]) error {
			stampShipment(data)
			return nil
		}).
		MutateBeforeSave(func(_ context.Context, data *form.FormData[models.Order], _ *models.Order) error {
			stampShipment(data)
			return nil
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Required().MaxLength(20),
				form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).Searchable().Required(),
				form.NewTextInput(&o.Total).Required().MinValue(0),
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
				form.NewDateTimePicker(&o.PlacedAt).Required(),
				form.NewToggleButtons(&o.Status).EnumOptions(models.OrderStatuses...),
				form.NewDateTimePicker(&o.ShippedAt),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

func stampShipment(data *form.FormData[models.Order]) {
	order := data.Record()
	status, _ := data.Get(&order.Status)
	shippedAt, sent := data.Get(&order.ShippedAt)
	if status == models.OrderStatusShipped && sent && shippedAt == nil {
		data.Set(&order.ShippedAt, new(time.Now()))
	}
}

```

Use the fields of `data.Record()` with `Get` and `Set`. The second value from `Get` tells you whether the form has a value for the field. If it does, a `nil` shipping time means it was left empty.

### Reading extra input

Sometimes a form asks for something that you don't store, such as whether to email the customer a confirmation. This is called [extra input](../forms/fields.md).

Declare it with `FormWithExtra`. Inside a hook or a function that [replaces a write](#replacing-writes), read it using `form.Extra` with the request context:

```go title="admin/orders.go"
import (
	"context"
	"errors"
	"fmt"

	"go.laravel.com/db"
	"go.laravel.com/mail"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// OrderInput is what the order form asks besides the order's columns.
type OrderInput struct {
	// SendConfirmation emails the customer a confirmation of the order.
	SendConfirmation bool `json:"send_confirmation"`
}

// Orders is the customers' orders, whose create form asks whether to email
// the customer.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		FormWithExtra(func(o *models.Order, in *OrderInput) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Prefix("#").Required().MaxLength(20),
				form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).Searchable().Required(),
				form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
				form.NewDateTimePicker(&o.PlacedAt).Required(),
				form.NewToggle(&in.SendConfirmation).
					Label("Email the customer a confirmation").
					Default(true).
					VisibleOn(schema.OperationCreate),
			)
		}).
		AfterCreate(sendConfirmation).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

// sendConfirmation mails the customer their order's confirmation, unless the
// team turned it off.
func sendConfirmation(ctx context.Context, order *models.Order) error {
	if !form.Extra[OrderInput](ctx).SendConfirmation {
		return nil
	}
	customer, err := model.Find[models.Customer](ctx, order.CustomerID)
	if _, missing := errors.AsType[*db.NotFoundError](err); missing {
		return nil
	}
	if err != nil {
		return err
	}
	message := mail.Message{
		Subject: "Your order #" + order.Number,
		Text:    fmt.Sprintf("Hi %s,\n\nThanks for your order.", customer.Name),
	}

	return mail.To(mail.Addr(customer.Email, customer.Name)).Queue(ctx, message)
}

```

If you only need to supply a value when creating the record, use `FillOnCreateFunc` on a [hidden field](../forms/hidden.md). Here Halogen records the ID of the user entering the order:

```go title="admin/orders.go"
form.NewHidden(&o.UserID).FillOnCreateFunc(func(ctx context.Context) (*int64, error) {
	return &auth.User[models.User](ctx).ID, nil
}),
```

## Running checks before a write

Suppose the store publishes its category menu in the background. While it does, your team shouldn't change the categories. You may write the check once and share it across several hooks:

```go title="admin/menu.go"

func checkMenu(ctx context.Context) error {
	publishing, err := cache.Has(ctx, "storefront.publishing")
	if err != nil {
		return err
	}
	if publishing {
		return web.Errorf(http.StatusConflict, "Wait for the menu to finish publishing.")
	}
	return nil
}

```

`BeforeCreate` runs before a record is created, and `BeforeSave` before it's updated. `BeforeSave` receives the stored record before Halogen applies the changes.

For a [reorderable table](../tables/reordering.md), `BeforeReorder` receives the categories in the requested order, before Halogen writes their positions:

```go title="admin/menu.go"

func checkChanges(categories *halogen.Resource[models.Category, models.User]) {
	categories.BeforeCreate(checkMenu).
		BeforeSave(func(ctx context.Context, _ *models.Category) error {
			return checkMenu(ctx)
		}).
		BeforeReorder(func(ctx context.Context, _ []*models.Category) error {
			return checkMenu(ctx)
		})
}

```

## Working with the saved record

`AfterCreate` and `AfterSave` receive the saved record. Its related records, such as the items of a [repeater](../forms/repeater.md), are stored by then, so you may add them up here. After a reorder, `AfterReorder` receives the categories with their saved positions.

An after hook may run before the transaction commits. If you send mail, dispatch a job or call another service, use `db.AfterCommit` to wait until the change is certain. For example, you may clear the cached menu:

```go title="admin/menu.go"

func refreshMenu(ctx context.Context) error {
	return db.AfterCommit(ctx, func(ctx context.Context) error {
		return cache.Forget(ctx, "storefront.menu")
	})
}

```

Then call this function from each hook:

```go title="admin/menu.go"

func refreshAfterChanges(categories *halogen.Resource[models.Category, models.User]) {
	refresh := func(ctx context.Context, _ *models.Category) error {
		return refreshMenu(ctx)
	}
	categories.AfterCreate(refresh).AfterSave(refresh).
		AfterReorder(func(ctx context.Context, _ []*models.Category) error {
			return refreshMenu(ctx)
		})
}

```

### After deletion

The `AfterDelete` hook receives the deleted record. For example, you may clear the cached catalog when an admin removes a product:

```go title="admin/products.go"
import (
	"context"

	"go.laravel.com/cache"
	"go.laravel.com/db"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products takes a deleted product out of the storefront's cached catalog.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		AfterDelete(forgetCatalog).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Sortable().Searchable())
		})
}

func forgetCatalog(ctx context.Context, _ *models.Product) error {
	return db.AfterCommit(ctx, func(ctx context.Context) error {
		return cache.Forget(ctx, "storefront.catalog")
	})
}

```

## Rolling back a failed write

When the user submits a form, Halogen works in this order:

1. It checks permission. For an update, it also checks the [form lock](editing-records.md#locking-the-form) and any [submitted version](#stale-saves).
2. It validates the fields and calls the hook that changes the validated values.
3. It runs the before hook, writes the record and saves its related values. A record that this one belongs to is saved first.
4. It runs the after hook. An edit that changes the record dispatches [`RecordUpdated`](../reference/events.md).

An error stops the operation. If the write runs in a transaction, even an error in an after hook undoes it. Outside a transaction, an error can't undo a write that already succeeded.

By default, Halogen only opens a transaction for operations that need one, such as an update with a version. To use one for every create, save and delete in the panel, call `DatabaseTransactions`:

```go title="admin/panel.go"
DatabaseTransactions().
ResourceCreatePageRedirect(halogen.RedirectPageIndex).
ResourceEditPageRedirect(halogen.RedirectPageIndex)
```

You may leave a resource out using `WithoutDatabaseTransactions`. Operations that need a transaction still use one:

```go title="admin/tags.go"

func outsideTransaction(tags *halogen.Resource[models.Tag, models.User]) {
	tags.WithoutDatabaseTransactions()
}

```

## Replacing a write

If changing a few values isn't enough, you may write to the database yourself. Halogen still checks permission, validates the form, runs the hooks around your write and records the change.

### Creating a record

The `CreateRecordFunc` method replaces the insert. It receives the order with the form's values, before it's saved. Return the record you created so Halogen can open its page. In this example, the store assigns the next order number on the server:

```go title="admin/orders.go"
import (
	"context"
	"errors"
	"strconv"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders gives an order that the team enters the next number, as the
// store's own orders take.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		CreateRecordFunc(func(ctx context.Context, order *models.Order) (*models.Order, error) {
			number, err := nextNumber(ctx)
			if err != nil {
				return nil, err
			}
			order.Number = number
			return order, model.Create(ctx, order)
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).Required(),
				form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
				form.NewDateTimePicker(&o.PlacedAt).Required(),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

// nextNumber is the number after the last order's.
func nextNumber(ctx context.Context) (string, error) {
	last, err := model.Query[models.Order]().OrderByDesc("id").First(ctx)
	if _, missing := errors.AsType[*db.NotFoundError](err); err != nil && !missing {
		return "", err
	}
	number, err := strconv.ParseUint(last.Number, 10, 64)
	if err != nil {
		number = 10_000
	}

	return strconv.FormatUint(number+1, 10), nil
}

```

:::warning
Two people who place orders at the same time can read the same last number. If this can happen in your store, take the number from a database sequence or a locked counter, and add a unique index.
:::

### Updating a record

The `SaveRecordFunc` method replaces the update. Here the form only edits a tag's name, and the store updates the slug when the name changes:

```go title="admin/tags.go"

func updateSlugs(tags *halogen.Resource[models.Tag, models.User]) {
	tags.SaveRecordFunc(func(ctx context.Context, tag *models.Tag, values db.Values) error {
		if name, ok := values["name"].(string); ok {
			values["slug"] = str.Slug(name)
		}
		return model.Update(ctx, tag, values)
	})
}

```

Your function receives the stored record and the changes as `db.Values`. Return an error if the update fails.

### Deleting a record

The `DeleteRecordFunc` method replaces the delete. For example, your orders may have to keep pointing to the customer's row. Instead of deleting it, the store may erase the customer's personal data:

```go title="admin/customers.go"
import (
	"context"
	"fmt"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers erases a customer's personal data and keeps the row that their
// orders point to.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		DeleteRecordFunc(func(ctx context.Context, customer *models.Customer) error {
			return model.Update(ctx, customer, db.Values{
				"name":  "Erased customer",
				"email": fmt.Sprintf("erased-%d@shop.invalid", customer.ID),
				"phone": nil,
			})
		}).
		Form(func(c *models.Customer) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required().MaxLength(255))
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Sortable().Searchable())
		})
}

```

Even on a resource with soft deletes, the customer stays out of the trash unless your code sets the deletion time.

### Changing one action

You may also replace the write of a single button. In a [relation manager](managing-relationships.md), use `CreateFunc` for the create button and `SaveFunc` for the Edit modal. The function reads the extra input using `form.Extra`.

Here the manager makes a slug when your team adds a tag to a product. Renaming the tag from the product keeps its slug:

```go title="admin/tags.go"

func tagsManager() *halogen.RelationManager[models.Product, models.Tag, models.User] {
	return panels.NewRelationManager(func(p *models.Product) *[]models.Tag { return &p.Tags }).
		RecordTitleAttribute(func(t *models.Tag) *string { return &t.Name }).
		Form(func(t *models.Tag) *form.Form {
			return form.New(form.NewTextInput(&t.Name).Required())
		}).
		Table(func(t *models.Tag) *table.Table {
			return table.New(table.NewTextColumn(&t.Name))
		}).
		HeaderActions(action.NewCreateAction().CreateFunc(createTag), action.NewAttachAction()).
		RecordActions(action.NewEditAction().SaveFunc(renameTag), action.NewDetachAction())
}

func createTag(ctx context.Context, tag *models.Tag) (*models.Tag, error) {
	tag.Slug = str.Slug(tag.Name)
	return tag, model.Create(ctx, tag)
}

func renameTag(ctx context.Context, tag *models.Tag, values db.Values) error {
	return model.Update(ctx, tag, values)
}

```

Replacing the Edit button's save also works on a [simple resource](listing-records.md#simple-resources). If Edit opens a separate page, use `SaveRecordFunc` on the resource instead.

For the Delete button of a record, use `DeleteFunc`. A record may have this button on its row and in the header of its pages. Here both erase the customer's contact details. Deleting a selection still removes the customers:

```go title="admin/customers.go"
import (
	"context"
	"fmt"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers erases a customer from the Delete of a row and of the edit page, and
// deletes the customers of a selection.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		RecordActions(action.NewActionGroup(
			action.NewEditAction(),
			action.NewDeleteAction().DeleteFunc(erase),
		)).
		EditHeaderActions(
			action.NewViewAction(),
			action.NewDeleteAction().DeleteFunc(erase),
		).
		Form(func(c *models.Customer) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required().MaxLength(255))
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Sortable().Searchable())
		})
}

func erase(ctx context.Context, customer *models.Customer) error {
	return model.Update(ctx, customer, db.Values{
		"name":  "Erased customer",
		"email": fmt.Sprintf("erased-%d@shop.invalid", customer.ID),
		"phone": nil,
	})
}

```

All of a record's Delete buttons send the same request, so they must all delete in the same way. Otherwise, the panel doesn't start. Remember the Edit page: its header has a Delete button until you declare `EditHeaderActions`.

Give each button the same function. A closure or a method such as `r.erase` is a different value each time you write it, so keep it in a variable and pass that to each button. If no button should delete the usual way, use `DeleteRecordFunc` on the resource.

## Checking for concurrent edits

If two people edit the same record, Halogen notices before it runs the save hooks. See [handling conflicting edits](editing-records.md#stale-saves) to use a save counter, check an action's version and test what happens to the second save.

## Available methods

Choose the hook for the operation and the values you need.

| Option | Method | Does |
|---|---|---|
| Fill | `MutateBeforeFill` | Change the starting values without saving them. |
| Validated input | `MutateBeforeCreate`, `MutateBeforeSave` | Change the values before a write. |
| Values | `Record`, `Get`, `Set` | Read and change submitted fields. |
| Extra input | `FormWithExtra`, `form.Extra` | Read form values outside the model. |
| Hidden value | `FillOnCreateFunc` | Supply a value on creation. |
| Create | `BeforeCreate`, `AfterCreate` | Check creation or use the created record. |
| Save | `BeforeSave`, `AfterSave` | Work with the stored or saved record. |
| Delete | `BeforeDelete`, `AfterDelete` | Run before or after deletion. |
| Order | `BeforeReorder`, `AfterReorder` | Check the requested order or read saved positions. |
| Transactions | `DatabaseTransactions`, `WithoutDatabaseTransactions` | Set the panel default or opt out. |
| Commit | `db.AfterCommit` | Wait for a successful commit. |
| Resource | `CreateRecordFunc`, `SaveRecordFunc`, `DeleteRecordFunc` | Replace a model operation. |
| One action | `CreateFunc`, `SaveFunc`, `DeleteFunc` | Replace a manager's creation, a modal save or what the Delete buttons do. |
