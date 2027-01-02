# Editing Records

Change the Edit page, save a section on its own and handle two people editing the same record.

## Introduction

When someone opens a record for editing, Halogen checks the policy's `Update` ability and fills the [resource's form](index.md) with the record's values. Create uses the same form, but you may [show different fields](../forms/conditional-fields.md) on each page.

By default, the Edit page offers **View** and **Delete** above the form. If the record's [tabs](record-pages.md) already lead to the View page, there is no **View** button. You may replace these actions using the `EditHeaderActions` method. For example, your team may cancel an order while it's still open:

```go title="admin/orders.go" preview="Order 10265 with a Cancel order button and a menu above the Number field."
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the customers' orders, whose edit page offers to cancel the
// order or delete it.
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
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		}).
		EditHeaderActions(action.NewRecordAction(CancelOrder{}), action.NewDeleteAction())
}

// CancelOrder cancels an order that hasn't shipped.
type CancelOrder struct{}

// Definition shows the action with a crossed circle, and asks the user to
// confirm.
func (CancelOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconCircleX).RequiresConfirmation()
}

// Authorize allows the action on an open order alone.
func (CancelOrder) Authorize(_ context.Context, _ *models.User, order *models.Order) error {
	if order.Status.IsOpen() {
		return nil
	}

	return auth.Deny("Only a pending or processing order is cancelled.")
}

// Handle cancels order.
func (CancelOrder) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"status": models.OrderStatusCancelled}); err != nil {
		return nil, err
	}

	return action.Success("Order #" + order.Number + " cancelled."), nil
}

```

Your list replaces the default one, so include **Delete** if you want to keep it. Here the policy checks the order's status before letting someone cancel it.

## Locking the form

Sometimes your team needs to open a record that nobody should change, such as a delivered order. The `FormLockedFunc` method returns the reason, which Halogen shows above a read-only form:

```go title="admin/orders.go" preview="Order 10042 with a warning that it was delivered above read-only Shipping country and Notes fields."

// LockedOrders is the customers' orders, whose edit page locks an order
// once it is delivered or cancelled.
func LockedOrders() *Resource[models.Order] {
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
				form.NewTextarea(&o.Notes).Rows(3),
			)
		}).
		FormLockedFunc(func(_ context.Context, order *models.Order) (string, error) {
			switch order.Status {
			case models.OrderStatusDelivered:
				return "This order was delivered, so it can't change.", nil
			case models.OrderStatusCancelled:
				return "This order was cancelled, so it can't change.", nil
			}
			return "", nil
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

```

Return `"", nil` to let the user edit the order.

What if the order is delivered while someone is typing? Halogen checks the lock again when they save, and refuses the save with a `409` response. The lock only covers the form. [Actions](../actions/index.md) still check their own permissions.

## Saving one section

If your team often changes one part of a long form, you may give that section its own Save button. Add `NewSaveSectionAction` to the section's `FooterActions`:

```go title="admin/products.go" preview="Pulse Sport Earbuds with a Save button beneath Price and Stock in the Pricing and inventory section."

// SectionedProducts is the catalog, whose pricing and stock save on their
// own from their section.
func SectionedProducts() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(Policy[models.Product]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewSection("Details").Schema(
					form.NewTextInput(&p.Name).Required().MaxLength(255),
					form.NewRichEditor(&p.Description),
				),
				form.NewSection("Pricing & inventory").
					Columns(2).
					FooterActions(action.NewSaveSectionAction()).
					Schema(
						form.NewTextInput(&p.Price).Prefix("$").Required().MinValue(0),
						form.NewTextInput(&p.Stock).MinValue(0).Suffix("units"),
					),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

```

The button only saves the fields in its section. Halogen validates them, runs the [save hooks](lifecycle-hooks.md) and checks for [conflicting edits](#stale-saves). The page stays open and keeps what the user typed in the other sections.

## Adding your own buttons

You may add a button that saves the form with some fields set, such as **Publish** beside **Save**. See [drafts and publishing](drafts-and-publishing.md).

## Adjusting the form width

By default, a form is up to [48 rem wide](../forms/layout.md#limiting-the-width-of-the-form). You may change this using the `MaxWidth` method:

```go title="admin/customers.go" preview="A form for Ethan Carter with Name, Email and Country in a limited width."

// NarrowForm keeps the customer's short form at a readable width.
func NarrowForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Name).Required().MaxLength(255),
		form.NewTextInput(&c.Email).Email().Required().Unique(),
		form.NewTextInput(&c.Country).Required().MaxLength(100),
	).MaxWidth(schema.Width4XL)
}

```

The form width and the [position of the buttons](creating-records.md#arranging-the-form) apply to both Create and Edit.

## Choosing where to go after saving

By default, the Edit page stays open. To open another page, such as the list, use the `EditPageRedirectFunc` method on the resource:

```go title="admin/customers.go"
EditPageRedirectFunc(func(*models.Customer) halogen.RedirectPage {
	return halogen.RedirectPageIndex
}).
```

You may set the default for every resource using the `ResourceEditPageRedirect` method on the panel. A resource's own choice wins over it:

```go title="admin/panel.go"
ResourceCreatePageRedirect(halogen.RedirectPageView).
ResourceEditPageRedirect(halogen.RedirectPageIndex)
```

If the user opened the record from a list, they may press `J` to [open the next record](viewing-records.md#move-through-the-list) instead.

## Changing the confirmation

After a save, Halogen shows a notification. You may write your own. For example, a team that edits both drafts and published products may want to know when customers can see a change:

```go title="admin/products.go" preview="A Product saved notification saying Pulse Sport Earbuds is live in the store."

// Saved tells the team when the product is visible in the store.
func Saved(name string, active bool) *halogen.Notification {
	body := name
	if active {
		body += " is live in the store."
	}
	return halogen.NewNotification("Product saved").Status(schema.StatusSuccess).Body(body)
}

```

Return it from the `SavedNotificationFunc` method, which receives the saved product. To show no notification at all, return `nil, nil`:

```go title="admin/products.go"
SavedNotificationFunc(func(_ context.Context, product *models.Product) (*halogen.Notification, error) {
	return Saved(product.Name, product.Status == models.ProductStatusActive), nil
}).
```

## Saving automatically

The `Autosave` method saves the form when the user stops typing. In this example, Halogen waits five seconds after the last change:

```go title="admin/products.go"
import (
	"time"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose edit page saves itself five seconds after
// the user stops typing.
func Products() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(Policy[models.Product]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Autosave(5 * time.Second).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewRichEditor(&p.Description),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

```

An [automatic save](../forms/drafts-and-autosave.md) runs the same checks as a manual one, but shows no success notification. It only works on Edit. On Create, the user still submits the form.

## Handling conflicting edits

Suppose Olivia and Sam both open the same order. Olivia adds a delivery note and saves first. Sam's form still shows the order as it was before.

When Sam saves, Halogen doesn't overwrite Olivia's note. If they changed different fields, the form combines their changes. If they both changed the note, Sam chooses **Keep mine** or **Use theirs**. An automatic save can ask the same question, and so can the window that [edits the option of a select](../forms/relationship-select.md#editing-the-chosen-record).

The **Delete** button of the page checks this too. If Olivia saved in the meantime, the order stays and Sam is asked to reload it.

### Counting saves

To notice another save, Halogen compares the record's `updated_at`. If the model has none, it compares a hash of the fields on the form. If the form edits related records, it compares their values too.

This is enough for most resources. But two quick saves can share the same `updated_at`, and a hash misses changes to values that aren't on the form.

If you need to notice every save, add a counter that starts at zero:

```go title="database/migrations/migrations.go"

func addLockVersionToOrdersTable(ctx context.Context) error {
	return schema.Alter(ctx, "orders", func(table *schema.Blueprint) {
		// Counts an order's saves, so that two of the team saving it within
		// the same second still conflict.
		table.BigInteger("lock_version").Default(0)
	})
}

```

Add `LockVersion int64` to the model and point `Version` at it:

```go title="admin/orders.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders versions each order by its save counter, so that a save from an
// order that another save changed since writes nothing.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Version(func(o *models.Order) *int64 { return &o.LockVersion }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Required().MaxLength(20),
				form.NewTextarea(&o.Notes).Rows(3),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

```

Halogen adds one to the counter on each save. If other code changes the same record, it must do this too. Leave the counter out of the form. To show it to your team, add it to the infolist or the table.

### Checking a version in an action

An action can also depend on what the user saw. For example, someone who issues a refund should look at the order again if its total has changed. The `RequiresVersion` method refuses the action if the record has changed since the page was loaded:

```go title="admin/refund_order.go"
import (
	"context"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// RefundOrder refuses an order that changed since the user reviewed it.
type RefundOrder struct{}

func (RefundOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Refund").
		Icon(schema.IconUndo2).
		Color(schema.ColorDanger).
		RequiresConfirmation().
		RequiresVersion()
}

```

### Saving from your own code

Halogen's forms and tables send the version for you. If a form of your own saves to the panel, send `record.$version` in the `If-Match` header, exactly as you received it:

```js
const form = useForm({ notes: record.notes });

form.patch(url, { headers: { 'If-Match': record.$version } });
```

A save without the header gets a `428` and writes nothing. To write over whatever is there, send `*`. [Routes](../shared/routes.md#versions) has the other requests that need a version, such as the run of an action.

### Allowing one save to overwrite another

:::warning
With `WithoutVersionCheck`, an older form may overwrite another person's changes. Only use this setting if the last save should win.
:::

If you added a counter, remove it from the resource before you turn off the check:

```go title="admin/customers.go"

func allowOverwrites(customers *Resource[models.Customer]) {
	customers.WithoutVersionCheck()
}

```

### Testing a conflict

To test a conflict, submit two edits with the same version. Sam should see Olivia's note, and the database should still hold it:

```go title="tests/conflicts_test.go"
import (
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/tests"
)

func TestASaveAnotherSaveOvertookWritesNothing(t *testing.T) {
	client := tests.New(t)
	olivia := client.Create(factories.User)
	sam := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)
	const list = "/admin/orders"
	edit := list + "/" + order.Number + "/edit"
	opened := client.ActingAs(&sam).Get(edit).AssertOK()
	orders := halogentest.ResourceAt(list).SubmittedFrom(t, opened).
		AtVersion(opened.Prop[schema.RecordVersion]("record.$version"))
	input := halogentest.ReadFormPage(t, opened).Submitted()

	input["notes"] = "Gift wrap"
	orders.Update(t, client.ActingAs(&olivia).Client.From(edit), order.Number, input).AssertRedirect(edit)

	input["notes"] = "Leave at the door"
	orders.Update(t, client.ActingAs(&sam).Client.From(edit), order.Number, input).
		AssertFlash("conflict.theirs.notes", "Gift wrap")
	client.AssertDatabaseHas("orders", db.Values{"id": order.ID, "notes": "Gift wrap"})
}

```

## Available methods

These methods control the Edit page and its saves.

| Option | Method | Does |
|---|---|---|
| Permission | `Update` | Decide who may edit the record. |
| Header | `EditHeaderActions` | Replace View and Delete. |
| Lock | `FormLockedFunc` | Explain why the form is read-only and refuse updates. |
| Section | `FooterActions`, `NewSaveSectionAction` | Save one section on Edit. |
| Own buttons | `SaveButtons` on a form | Save the record with some fields set. |
| Width | `MaxWidth` | Set the form's width. |
| Destination | `EditPageRedirectFunc`, `ResourceEditPageRedirect` | Choose a page for this resource or the panel. |
| Confirmation | `SavedNotificationFunc` | Change or omit the notification. |
| Automatic saves | `Autosave` | Save by itself, so many seconds after a change. |
| Conflicts | `Version`, `WithoutVersionCheck` | Use a counter or turn off version checks. |
| Action | `RequiresVersion` | Check the version the user saw. |
