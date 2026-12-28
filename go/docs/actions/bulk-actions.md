# Bulk Actions

Run an action on every record your team selects, and report which ones stayed behind.

## Introduction

A bulk action runs on the records that your team selects in a list. They can ship twenty orders at once instead of opening each one.

Implement `action.Bulk` for the model. For each selected order, Halogen asks `Authorize`, then calls `Handle` if the user may ship it:

```go title="admin/mark_as_shipped.go"
import (
	"context"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// MarkSelectedAsShipped hands every selected order that is still open to the
// carrier, and skips the others.
type MarkSelectedAsShipped struct{}

// Definition labels the action as the row's, and clears the selection once
// it has run.
func (MarkSelectedAsShipped) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Mark as shipped").
		Icon(schema.IconTruck).
		DeselectRecordsAfterCompletion()
}

// Authorize lets the team ship an open order.
func (MarkSelectedAsShipped) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

// Handle ships order, one of the selected orders.
func (MarkSelectedAsShipped) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) error {
	return ship(ctx, order)
}

func ship(ctx context.Context, order *models.Order) error {
	return model.Update(ctx, order, db.Values{"status": models.OrderStatusShipped, "shipped_at": date.Now(ctx).UTC()})
}

```

Orders that the user may not ship are skipped, and the others go through. The `DeselectRecordsAfterCompletion` method clears the checkboxes at the end.

The button, the modal and the fields work as they do in [any other action](index.md).

## Adding the action to the list

Pass it to `ToolbarActions` with `action.NewBulkAction`. Your list replaces the default one, so add **Delete** again if you want to keep it:

```go title="admin/orders.go" preview="An orders list with one order selected, and a selection bar over the header offering Mark as shipped and Delete."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"

	"shop/models"
)

// Orders ships the selected orders from the selection bar, and deletes them
// from its menu.
func Orders() *halogen.Resource[models.Order, models.User] {
	return orders().ToolbarActions(
		action.NewBulkAction(MarkSelectedAsShipped{}),
		action.NewActionGroup(action.NewDeleteBulkAction()),
	)
}

```

When your team selects a record, a bar with the bulk actions covers the column names. Each action has a button of its own, even if you put it in a group. Red actions come last. If there isn't room for all of them, the rest go in a **More** menu. To clear the selection, the user presses the cross or Escape.

### Limiting the selection

A list shows checkboxes when it has a bulk action. If a [row action reads the selection](#reading-the-selection-from-a-row), you may show them without one using `Selectable` on the table.

By default, your team may select up to 1,000 records. You may change this using `MaxSelectableRecords`. A page can't hold more records than the limit. If yours is below 100, choose smaller pages too:

```go title="admin/orders.go"
return table.New(table.NewTextColumn(&o.Number)).
	Selectable().
	Paginated(10, 25, 50).
	MaxSelectableRecords(50)
```

### Selecting every match

When someone selects a whole page, the bar offers to select every record that matches the search and filters. They may still leave some out. The action then runs on the records that match at that moment, not on those that matched when the page loaded.

If you change the list's filters in your code while someone has the page open, their filter may be gone. The action would then run on more records than they saw, so Halogen runs it on none and asks them to check the filters. The same happens with a filter that the user isn't allowed to see. A [script](../ai-and-api/http-api.md) that sends such a filter gets a `422` that names it.

You may remove the offer using `SelectCurrentPageOnly` on the table. Your team may still select rows on several pages. See [Limiting bulk selection](../tables/sorting-and-pagination.md#limiting-bulk-selection) for an example.

## Checking each record

Halogen takes the records one by one, in the order they were selected. If every match is selected, it goes by their keys. It only runs the action on a record that the user can still see, and for which the action is visible, enabled and allowed.

If you turn on `DatabaseTransactions`, each record gets a transaction of its own, and access is checked again inside it.

If you use `RequiresVersion`, a record that [changed since the user selected it](results-and-undo.md#requiring-the-version-the-user-saw) is skipped. This doesn't work when every match is selected.

:::warning
After 20 seconds, Halogen doesn't start on another record. It finishes the current one and leaves the rest as they were. If a run may take longer, [put it on the queue](queued-actions.md).

This limit doesn't apply when you [change all records or none](#changing-all-records-or-none) or [handle the selection in one call](#handling-the-selection-in-one-call).
:::

### Skipping a record

Your handler may find that a record needs nothing, or can't be changed. Return `action.Skip` to leave it out, or `action.Fail` to report a problem. Both take the reason:

```go title="admin/refund_selected.go"

// Handle skips an unpaid order and fails one that cost nothing.
func (RefundSelected) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) error {
	if order.Status == models.OrderStatusPending {
		return action.Skip("waiting for payment")
	}
	if order.Total.IsZero() {
		return action.Fail("nothing to refund")
	}

	return model.Update(ctx, order, db.Values{"status": models.OrderStatusCancelled})
}

```

The toast groups the records by reason. It shows up to three reasons, with up to three records for each, and counts the others.

Any other error also counts as a failure. If it has a status such as `409`, its message is the reason.

### Understanding the result

Each selected record ends in one of four outcomes. You'll see these names in [events](../reference/events.md) and [tests](../testing/actions-and-accounts.md):

| Outcome | What happened |
|---|---|
| `schema.OutcomeSucceeded` | Your handler finished. |
| `schema.OutcomeRejected` | A check refused the record, or your handler skipped it. |
| `schema.OutcomeFailed` | Your handler returned an error. |
| `schema.OutcomeNotAttempted` | The run stopped before this record, or its work was rolled back. |

### Changing the message

By default, the toast counts the records. You may set its title using `SuccessNotificationTitle` for a run where every record went through, and `FailureNotificationTitle` for one where some didn't:

```go title="admin/mark_as_shipped.go"

// Definition heads the toast with the shop's own words.
func (MarkSelectedAsShipped) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconTruck).
		SuccessNotificationTitle("The carrier has every order").
		FailureNotificationTitle("Some orders stayed behind")
}

```

The reasons still appear below the title. To change the default titles in the whole panel, [translate](../panels/languages.md) `bulk_actions.ran` and `bulk_actions.ran_and_skipped`.

## Changing all records or none

Sometimes a change should reach every record or none of them. For example, a sale should start for all its products at once. You may run the whole selection in one transaction using `Atomic`:

```go title="admin/put_on_sale.go" preview="A Put on sale modal for one selected product with a required Discount field in percent."
import (
	"context"
	"fmt"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// PutOnSale applies one discount to the whole selection.
type PutOnSale struct{}

// Discount is the percentage off the regular price.
type Discount struct {
	Percent int64 `json:"percent"`
}

// Definition collects the discount before starting the transaction.
func (PutOnSale) Definition(d *action.Definition[models.Product, Discount]) *action.Definition[models.Product, Discount] {
	return d.Icon(schema.IconPercent).
		Schema(func(in *Discount) []form.Component {
			return []form.Component{
				form.NewTextInput(&in.Percent).Label("Discount").Required().MinValue(5).MaxValue(70).Suffix("%"),
			}
		}).
		Atomic().
		FailureNotificationTitle("The sale didn't start")
}

// Authorize checks the catalog policy for each product.
func (PutOnSale) Authorize(ctx context.Context, user *models.User, p *models.Product) error {
	return policies.UpdateProduct(p)(ctx, user)
}

// Handle stops the sale if a selected product is off the shelf.
func (PutOnSale) Handle(ctx context.Context, p *models.Product, _ *models.User, in Discount) error {
	if p.Status != models.ProductStatusActive {
		return action.Fail(fmt.Sprintf("%s isn't in the store", p.Name))
	}
	price := p.Price.Mul(numeric.New(100-in.Percent, 2)).Round(2)
	return model.Update(ctx, p, db.Values{"sale_price": price})
}

```

If one product fails, Halogen takes back the discounts it already saved. A product that is only skipped or refused doesn't stop the others.

This only covers your database. It can't take back an email or a payment.

## Handling the selection in one call

If you need all the records together, for example to send one email to many customers, Implement `action.BulkCollection` and add it with `action.NewBulkCollectionAction`. The handler receives a list and returns one [result](results-and-undo.md):

```go title="admin/email_customers.go"
import (
	"context"
	"fmt"

	"go.laravel.com/mail"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// EmailCustomers queues one message to the selected customers.
type EmailCustomers struct{}

// Message holds the subject and text of a store notice.
type Message struct {
	Subject string `json:"subject"`
	Text    string `json:"text"`
}

// Definition collects the message once for the selection.
func (EmailCustomers) Definition(d *action.Definition[models.Customer, Message]) *action.Definition[models.Customer, Message] {
	return d.Label("Email").Icon(schema.IconMail).Schema(func(in *Message) []form.Component {
		return []form.Component{
			form.NewTextInput(&in.Subject).Required().MaxLength(150),
			form.NewTextarea(&in.Text).Required(),
		}
	})
}

// Authorize checks each customer before adding their address.
func (EmailCustomers) Authorize(ctx context.Context, user *models.User, c *models.Customer) error {
	return policies.UpdateCustomer(c)(ctx, user)
}

// Handle keeps the customers' addresses private with blind copies.
func (EmailCustomers) Handle(ctx context.Context, customers []*models.Customer, user *models.User, in Message) (*action.Result, error) {
	recipients := make([]mail.Recipient, len(customers))
	for i, c := range customers {
		recipients[i] = mail.Addr(c.Email)
	}
	if err := mail.To(user).BCC(recipients...).Queue(ctx, mail.Message{Subject: in.Subject, Text: in.Text}); err != nil {
		return nil, err
	}
	return action.Success(fmt.Sprintf("Customers queued for delivery: %d.", len(customers))), nil
}

```

The list only holds the customers that this user may write to. All of them are in memory at once, so limit the selection if the records are large.

Your message is the whole toast, and it doesn't say how many records were left out. Without a message, the toast counts them as usual.

## Reading the selection from a row

An action on one record may also use the selection. For example, one product has the right category and your team wants to copy it to others. They select the others, then run the action on the product's own row.

You may put the selection in the action's input using `AccessSelectedRecords`:

```go title="admin/copy_category.go"
import (
	"context"
	"fmt"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// CopyCategoryToSelected files the selected products alongside one product.
type CopyCategoryToSelected struct{}

// Selection holds the slugs of the selected products.
type Selection struct {
	Products []string `json:"products"`
}

// Definition receives route keys from the products table.
func (CopyCategoryToSelected) Definition(d *action.Definition[models.Product, Selection]) *action.Definition[models.Product, Selection] {
	return d.Label("Copy category to selected").Icon(schema.IconFolderInput).RequiresConfirmation().
		AccessSelectedRecords(func(in *Selection) *[]string { return &in.Products })
}

// Authorize checks access to the source product.
func (CopyCategoryToSelected) Authorize(ctx context.Context, user *models.User, p *models.Product) error {
	return policies.UpdateProduct(p)(ctx, user)
}

// Handle checks each destination before copying the category.
func (CopyCategoryToSelected) Handle(ctx context.Context, p *models.Product, user *models.User, in Selection) (*action.Result, error) {
	products, err := model.Query[models.Product]().WhereIn("slug", in.Products).Get(ctx)
	if err != nil {
		return nil, err
	}
	copied := 0
	for i := range products {
		other := &products[i]
		if other.ID == p.ID || policies.UpdateProduct(other)(ctx, user) != nil {
			continue
		}
		if err := model.Update(ctx, other, db.Values{"category_id": p.CategoryID}); err != nil {
			return nil, err
		}
		copied++
	}
	return action.Success(fmt.Sprintf("Products recategorized: %d.", copied)), nil
}

```

:::warning
Halogen only checks access to the row's own product. Check each of the others yourself, as the example does.
:::

The input receives the keys used in the records' addresses, which are slugs here. In a page's header there's no list, so the selection is empty.

## Available methods

An action on a selection also has the [methods every action shares](index.md#available-methods) and the [methods for its modal](modals.md#available-methods).

| Option | Method | Does |
|---|---|---|
| Checkboxes | `Selectable` | Show them on a table without a bulk action. |
| Limit | `MaxSelectableRecords` | Change the limit of 1,000 records. |
| Current page | `SelectCurrentPageOnly` | Remove the offer to select every matching record. |
| After the run | `DeselectRecordsAfterCompletion` | Clear the selection. |
| One transaction | `Atomic` | Change every record or none. |
| Version check | `RequiresVersion` | Leave behind records that changed since they were selected. |
| Titles | `SuccessNotificationTitle`, `FailureNotificationTitle` | Change the toast's title. |
| Leaving out a record | `action.Skip`, `action.Fail` | Skip a record or report a problem, with a reason. |
| Selection in a row | `AccessSelectedRecords` | Give a record action the selected keys. |
| Adding | `NewBulkAction`, `NewBulkCollectionAction`, `NewActionGroup` | List bulk actions in the toolbar. |
