# Modals

Ask your team to confirm an action, fill in a few fields or enter a password before it runs.

## Introduction

By default, an action runs as soon as someone presses it. You may open a modal first, to ask a question or to collect some values.

For example, your warehouse team receives products all day. This action asks how many arrived and adds them to the stock:

```go title="admin/restock.go" preview="A Restock modal over the page of Pulse Sport Earbuds, with a Units received field measured in units and Add to stock and Cancel buttons."
import (
	"context"
	"fmt"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// RestockInput is how many units arrived from the supplier.
type RestockInput struct {
	Quantity int `json:"quantity"`
}

// Restock adds the units that arrived to a product's stock.
type Restock struct{}

// Definition asks for the units received.
func (Restock) Definition(d *action.Definition[models.Product, RestockInput]) *action.Definition[models.Product, RestockInput] {
	return d.Icon(schema.IconPackagePlus).
		Schema(func(in *RestockInput) []form.Component {
			return []form.Component{
				form.NewTextInput(&in.Quantity).
					Label("Units received").
					Required().
					MinValue(1).
					MaxValue(10_000).
					Suffix("units"),
			}
		}).
		ModalDescription("The units go on sale as soon as you add them.").
		ModalSubmitActionLabel("Add to stock").
		ModalWidth(schema.WidthMD)
}

// Authorize lets the team members who change the catalog restock it.
func (Restock) Authorize(ctx context.Context, user *models.User, p *models.Product) error {
	return policies.UpdateProduct(p)(ctx, user)
}

// Handle adds the units to the stock.
func (Restock) Handle(ctx context.Context, p *models.Product, _ *models.User, input RestockInput) (*action.Result, error) {
	stock := p.Stock + input.Quantity
	if err := model.Update(ctx, p, db.Values{"stock": stock}); err != nil {
		return nil, err
	}

	return action.Success(fmt.Sprintf("%s now has %d units.", p.Name, stock)), nil
}

```

The modal opens because the action has a `Schema`. If someone enters `0`, it stays open and shows the mistake beside the field.

## Asking for confirmation

To ask before an action runs, use `RequiresConfirmation`. The modal shows the action's name and the record's title. Say what the action does using `ModalDescription`, and name the button using `ModalSubmitActionLabel`:

```go title="admin/cancel_order.go" preview="A Cancel order confirmation for order 10265 with a line on what cancelling does and a red Cancel the order button beside Cancel."
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// CancelOrder cancels an open order before dispatch.
type CancelOrder struct{}

// Definition describes the effect of cancelling.
func (CancelOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconCircleX).Color(schema.ColorDanger).
		RequiresConfirmation().
		ModalDescription("The customer gets no parcel, and the order leaves the open tabs.").
		ModalSubmitActionLabel("Cancel the order").
		VisibleFunc(func(order *models.Order) bool { return order.Status.IsOpen() })
}

// Authorize checks whether the team member can change this order.
func (CancelOrder) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.UpdateOrder(order)(ctx, user)
}

// Handle closes the order.
func (CancelOrder) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"status": models.OrderStatusCancelled}); err != nil {
		return nil, err
	}
	return action.Success("Order #" + order.Number + " cancelled."), nil
}

```

If the action has fields, you don't need this method, because your team already has to submit them.

The [built-in actions](built-in-actions.md) that delete records for good ask on their own. If someone selects every record that a list matches, they also have to type how many there are.

### Changing the heading

By default, the heading is the action's label and the record's title. You may write your own using `ModalHeading`:

```go title="admin/details.go" preview="A Cancel this order confirmation with a cancellation description and a red Cancel the order button."

// ConfirmCancellation names the decision in the heading.
type ConfirmCancellation struct{ CancelOrder }

// Definition asks a fixed question on every open order.
func (ConfirmCancellation) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Name("cancel-order").Icon(schema.IconCircleX).Color(schema.ColorDanger).
		VisibleFunc(func(o *models.Order) bool { return o.Status.IsOpen() }).
		ModalHeading("Cancel this order?").RequiresConfirmation().
		ModalDescription("The customer gets no parcel; the order leaves the open tabs.").
		ModalSubmitActionLabel("Cancel the order")
}

```

### Showing the record

If your team should check the record before they decide, you may show it in the modal using `Content`. It takes the same [entries](../infolists/entries.md) as a View page:

```go title="admin/details.go"

// ReviewOrder shows the order before cancellation.
type ReviewOrder struct{ CancelOrder }

// Definition shows the total, destination and delivery notes.
func (ReviewOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Name("cancel-order").Icon(schema.IconCircleX).Color(schema.ColorDanger).
		VisibleFunc(func(o *models.Order) bool { return o.Status.IsOpen() }).
		ModalHeading("Cancel this order?").
		Content(func(o *models.Order) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&o.Total).Money("USD"),
				entries.NewTextEntry(&o.ShippingCountry),
				entries.NewTextEntry(&o.Notes),
			)
		}).ModalSubmitActionLabel("Cancel the order")
}

```

The entries may only read the record's own columns. Relationships, counts and sums of related records and sections that load later don't work here. The action must run on one record.

### Marking an action as destructive

An AI assistant may run your actions through the [MCP server](../ai-and-api/mcp-server.md). You may tell it that an action is hard to take back using `Destructive`:

```go title="admin/cancel_order.go"

// Definition makes other clients ask before they cancel.
func (CancelOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Color(schema.ColorDanger).
		RequiresConfirmation().
		Destructive()
}

```

This changes nothing in the panel.

## Collecting input

An action's fields are the ones you know from [forms](../forms/index.md). Write a struct for the values, give each field a JSON name, and bind the fields to it in `Schema`. Your handler receives the values once they're valid.

You may use layouts, [conditions](../forms/conditional-fields.md) and [validation rules](../forms/validation.md) as in any form. A select may find its options [as someone searches](../forms/select.md#search-on-the-server) or [from another field](../forms/select.md#options-that-depend-on-another-field). The server checks every value again when the action runs, including whether the select really offered it.

A few things need a resource's own form:

- An input has no table, so `Unique` can't know where to look. Name the column with `UniqueIn` instead.
- [Form actions](../forms/form-actions.md) don't work in a modal.
- A select can't choose from a table there, so leave out `TableSelect`. It may [create and edit its options](../forms/relationship-select.md#where-a-select-may-open-a-form) in the actions of a resource and of a relation manager.

### Filling in the current values

Suppose an order went to the wrong customer. The modal should start with the customer it has. You may fill the fields from the record using `FillFunc`. Your function receives the context and the record and returns the whole input:

```go title="admin/change_customer.go"
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// ChangeCustomerInput is the customer that an order moves to.
type ChangeCustomerInput struct {
	CustomerID int64            `json:"customer_id"`
	Customer   *models.Customer `json:"customer,omitzero" model:"belongs_to"`
}

// ChangeCustomer moves an order to another customer, chosen among those that
// the order form's customer select offers.
type ChangeCustomer struct{}

// Definition opens on the order's current customer.
func (ChangeCustomer) Definition(d *action.Definition[models.Order, ChangeCustomerInput]) *action.Definition[models.Order, ChangeCustomerInput] {
	return d.Icon(schema.IconUserPen).
		Schema(func(in *ChangeCustomerInput) []form.Component {
			return []form.Component{
				form.NewSelect(&in.CustomerID).
					Relationship(&in.Customer, &in.Customer.Name).
					Label("Customer").
					Searchable().
					Required(),
			}
		}).
		FillFunc(func(_ context.Context, order *models.Order) (ChangeCustomerInput, error) {
			return ChangeCustomerInput{CustomerID: order.CustomerID}, nil
		}).
		ModalHeadingFunc(func(_ context.Context, order *models.Order) string {
			return "Move order #" + order.Number
		}).
		ModalDescriptionFunc(func(_ context.Context, order *models.Order) string {
			return "Its total of $" + order.Total.String() + " moves with it."
		}).
		ModalWidth(schema.WidthMD)
}

// Authorize checks whether the team member can change this order.
func (ChangeCustomer) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.UpdateOrder(order)(ctx, user)
}

// Handle moves the order to the chosen customer.
func (ChangeCustomer) Handle(ctx context.Context, order *models.Order, _ *models.User, input ChangeCustomerInput) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"customer_id": input.CustomerID}); err != nil {
		return nil, err
	}

	return action.Success("Customer changed."), nil
}

```

The heading and the description read the order too, using `ModalHeadingFunc` and `ModalDescriptionFunc`. All three methods need an action that runs on one record.

### Choosing a related record

The previous example uses a [relationship select](../forms/relationship-select.md). It offers the customers that this user can see in the customers resource, so you need a resource for that model. You may narrow the list using `Scope`. The settings of the select on your order form don't apply here.

If there are only a few choices, you may list them yourself:

```go title="admin/change_customer.go" preview="A Move order modal with an empty required Customer select and Change customer and Cancel buttons."
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// ChangeCustomerInput is the customer that an order moves to.
type ChangeCustomerInput struct {
	CustomerID int64 `json:"customer_id"`
}

// ChangeCustomer moves an order to one of three customers.
type ChangeCustomer struct{}

// Definition lists the customers that an order may move to.
func (ChangeCustomer) Definition(d *action.Definition[models.Order, ChangeCustomerInput]) *action.Definition[models.Order, ChangeCustomerInput] {
	return d.Icon(schema.IconUserPen).
		Schema(func(in *ChangeCustomerInput) []form.Component {
			return []form.Component{
				form.NewSelect(&in.CustomerID).
					Label("Customer").
					Options(
						form.Option("2", "Ethan Carter"),
						form.Option("3", "Poppy Turner"),
						form.Option("9", "Hugo Fontaine"),
					).
					Required(),
			}
		}).
		ModalHeading("Move order").
		ModalDescription("The order, its items and its total go to this customer.").
		ModalWidth(schema.WidthMD)
}

// Authorize checks whether the team member can change this order.
func (ChangeCustomer) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.UpdateOrder(order)(ctx, user)
}

// Handle moves the order to the chosen customer.
func (ChangeCustomer) Handle(ctx context.Context, order *models.Order, _ *models.User, input ChangeCustomerInput) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"customer_id": input.CustomerID}); err != nil {
		return nil, err
	}

	return action.Success("Customer changed."), nil
}

```

Halogen accepts any choice you list, so leave out those that the user shouldn't pick.

### Uploading files

You may use a [file upload](../forms/file-upload.md) in a modal. This action adds up to eight photos to a product at a time:

```go title="admin/add_photos.go" preview="An Add photos modal for Pulse Sport Earbuds with a drop zone that takes up to 8 files, and Add photos and Cancel buttons."
import (
	"context"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// AddPhotosInput is the paths of the photos that AddPhotos stores.
type AddPhotosInput struct {
	Photos []string `json:"photos"`
}

// AddPhotos adds up to eight photos to a product's gallery.
type AddPhotos struct{}

// Definition stores the photos under products on the public disk.
func (AddPhotos) Definition(d *action.Definition[models.Product, AddPhotosInput]) *action.Definition[models.Product, AddPhotosInput] {
	return d.Icon(schema.IconImagePlus).
		Schema(func(in *AddPhotosInput) []form.Component {
			return []form.Component{
				form.NewFileUpload(&in.Photos).
					Image().
					Disk("public").
					Directory("products").
					Required().
					MaxFiles(8),
			}
		})
}

// Authorize lets the team members who change the catalog add photos.
func (AddPhotos) Authorize(ctx context.Context, user *models.User, p *models.Product) error {
	return policies.UpdateProduct(p)(ctx, user)
}

// Handle appends the photos to the product's.
func (AddPhotos) Handle(ctx context.Context, p *models.Product, _ *models.User, input AddPhotosInput) (*action.Result, error) {
	var images []string
	if p.Images != nil {
		images = p.Images.V
	}
	images = slices.Concat(images, input.Photos)
	if err := model.Update(ctx, p, db.Values{"images": db.NewJSON(images)}); err != nil {
		return nil, err
	}

	return action.Success("Photos added."), nil
}

```

The limit applies to one submission. If the product has a limit of its own, check it in your handler.

Your own component may take files in a modal too. See [Uploading files in an action](../customization/custom-components.md#uploading-files-in-an-action).

Uploads don't work in bulk actions, queued actions, the user menu or the actions of a relation manager.

### Splitting the fields into steps

If there are many fields, you may ask for them a few at a time. Return a `form.NewWizard` from `Schema`:

```go title="admin/take_phone_order.go" preview="The first of two steps of a Take phone order modal for Poppy Turner, with Number and Total fields and Cancel and Next buttons."
import (
	"context"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// PhoneOrderInput is an order that a customer places by phone.
type PhoneOrderInput struct {
	Number          string          `json:"number"`
	Total           numeric.Decimal `json:"total"`
	ShippingCountry string          `json:"shipping_country"`
	PlacedAt        time.Time       `json:"placed_at"`
}

// TakePhoneOrder places an order for a customer who calls the store, over
// two steps, and opens the order's edit page. Orders is the panel's orders
// resource.
type TakePhoneOrder struct {
	Orders *halogen.Resource[models.Order, models.User]
}

// Definition asks for the order, then for its shipping.
func (TakePhoneOrder) Definition(d *action.Definition[models.Customer, PhoneOrderInput]) *action.Definition[models.Customer, PhoneOrderInput] {
	return d.Icon(schema.IconPhone).
		Schema(func(in *PhoneOrderInput) []form.Component {
			return []form.Component{
				form.NewWizard().
					Step(form.NewStep("Order").Schema(
						form.NewTextInput(&in.Number).Prefix("#").Required().MaxLength(20),
						form.NewTextInput(&in.Total).Prefix("$").Required().MinValue(0),
					)).
					Step(form.NewStep("Shipping").Schema(
						form.NewTextInput(&in.ShippingCountry).Required().MaxLength(100),
						form.NewDateTimePicker(&in.PlacedAt).Required(),
					)),
			}
		}).
		ModalSubmitActionLabel("Place order")
}

// Authorize lets everyone in the panel take an order.
func (TakePhoneOrder) Authorize(context.Context, *models.User, *models.Customer) error {
	return nil
}

// Handle places the order and opens it.
func (t TakePhoneOrder) Handle(ctx context.Context, customer *models.Customer, _ *models.User, input PhoneOrderInput) (*action.Result, error) {
	order := models.Order{
		CustomerID:      customer.ID,
		Number:          input.Number,
		Total:           input.Total,
		ShippingCountry: input.ShippingCountry,
		PlacedAt:        input.PlacedAt,
	}
	if err := model.Create(ctx, &order); err != nil {
		return nil, err
	}
	edit, err := t.Orders.EditURL(ctx, &order)
	if err != nil {
		return nil, err
	}

	return action.Success("Order placed.").Redirect(edit), nil
}

```

**Next** checks the step before it opens the following one, and **Back** returns to the one before. After the last step, the server checks every step again and the handler runs once.

:::warning
This example lets everyone place an order. In your own action, ask your policy whether the user may create one.
:::

## Customizing the modal

A modal has no icon until you choose one using `ModalIcon`. The icon has the action's color, unless you set another using `ModalIconColor`. You may also change the width using `ModalWidth`. This confirmation is small and centered, with a green parcel:

```go title="admin/mark_as_shipped.go" preview="A small Is the parcel packed? confirmation with a green parcel icon."

// Definition asks in a small centered modal with a green parcel.
func (MarkAsShipped) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconTruck).
		RequiresConfirmation().
		ModalHeading("Is the parcel packed?").
		ModalDescription("The carrier collects it this afternoon.").
		ModalIcon(schema.IconPackageCheck).
		ModalIconColor(schema.ColorSuccess).
		ModalWidth(schema.WidthSM)
}

```

By default, the width depends on what the modal holds:

- A confirmation is `md`.
- A modal with fields, content or a [second button](#adding-another-button-to-the-modal) is wider, at `2xl`.
- A [side sheet](#sliding-in-from-the-side) is `md`, even with fields.

A `WidthSM` modal is centered.

If the fields, the heading or the description come from the record, the modal shows gray placeholders until they arrive.

### Sliding in from the side

A side sheet leaves part of the page in view. You may open the modal as one using `SlideOver`:

```go title="admin/products.go" preview="A Restock sheet along the right side of the page with a Units received field, and Cancel and Add to stock buttons at its foot."
return action.NewRecordAction(Restock{}).
	SlideOver()
```

### Keeping a long form usable

When a form is taller than the modal, its fields scroll between the heading and the buttons.

By default, a click outside closes the modal. You may prevent that using `WithoutClosingByClickingAway`:

```go title="admin/customers.go"
return customers.RecordActions(
	action.NewRecordAction(TakePhoneOrder{Orders: orders}).
		WithoutClosingByClickingAway(),
)
```

**Cancel**, the close button and `Escape` still close it. If the user has changed a field, Halogen asks before it closes the modal. See [Drafts & Autosave](../forms/drafts-and-autosave.md#warning-before-leaving-a-form) to turn the question off.

## Adding another button to the modal

Sometimes a form can end in two ways. Here your team may add the stock, or add it and put the product on sale. You may show a second action beside the first using `ExtraFooterAction`:

```go title="admin/restock.go" preview="A Restock modal for Pulse Sport Earbuds with a required Units received field and Add to stock, Restock and activate and Cancel buttons."
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// RestockInput is how many units arrived.
type RestockInput struct {
	Quantity int `json:"quantity"`
}

// Restock adds the units that arrived to a product's stock.
type Restock struct{}

// Definition asks for the units received.
func (Restock) Definition(d *action.Definition[models.Product, RestockInput]) *action.Definition[models.Product, RestockInput] {
	return d.Icon(schema.IconPackagePlus).
		Schema(func(in *RestockInput) []form.Component {
			return []form.Component{
				form.NewTextInput(&in.Quantity).
					Label("Units received").
					Required().
					MinValue(1).
					MaxValue(10_000).
					Suffix("units"),
			}
		}).
		ModalSubmitActionLabel("Add to stock")
}

// Authorize lets the team members who change the catalog restock it.
func (Restock) Authorize(ctx context.Context, user *models.User, p *models.Product) error {
	return policies.UpdateProduct(p)(ctx, user)
}

// Handle adds the units to the stock.
func (Restock) Handle(ctx context.Context, p *models.Product, _ *models.User, input RestockInput) (*action.Result, error) {
	if err := model.Update(ctx, p, db.Values{"stock": p.Stock + input.Quantity}); err != nil {
		return nil, err
	}

	return action.Success("Stock added."), nil
}

// RestockAndActivateInput is the units that RestockAndActivate adds.
type RestockAndActivateInput struct {
	Quantity int `json:"quantity"`
}

// RestockAndActivate adds the units and puts the product on sale.
type RestockAndActivate struct{}

// Definition asks for the units again, filled from Restock's modal.
func (RestockAndActivate) Definition(d *action.Definition[models.Product, RestockAndActivateInput]) *action.Definition[models.Product, RestockAndActivateInput] {
	return d.Icon(schema.IconCircleCheck).
		Schema(func(in *RestockAndActivateInput) []form.Component {
			return []form.Component{form.NewTextInput(&in.Quantity).Required().MinValue(1)}
		}).
		ModalDescription("The product goes on sale with these units.")
}

// Authorize lets the team members who change the catalog activate it.
func (RestockAndActivate) Authorize(ctx context.Context, user *models.User, p *models.Product) error {
	return policies.UpdateProduct(p)(ctx, user)
}

// Handle adds the units and activates the product in one write.
func (RestockAndActivate) Handle(ctx context.Context, p *models.Product, _ *models.User, input RestockAndActivateInput) (*action.Result, error) {
	if err := model.Update(ctx, p, db.Values{
		"stock":  p.Stock + input.Quantity,
		"status": models.ProductStatusActive,
	}); err != nil {
		return nil, err
	}

	return action.Success(p.Name + " is on sale."), nil
}

// Fill starts from the units in Restock's modal.
func (RestockAndActivate) Fill(_ *models.Product, _ *models.User, restock RestockInput) RestockAndActivateInput {
	return RestockAndActivateInput(restock)
}

// RestockOrActivate is Restock, with Restock and activate beside its submit
// button.
func RestockOrActivate() *action.RecordAction[models.Product, models.User, RestockInput] {
	return action.NewRecordAction(Restock{}).ExtraFooterAction(RestockAndActivate{})
}

```

When someone presses the second button, Halogen checks the first form and passes its values to `Fill`. The second action opens with those values and has its own fields, policy and handler. Both modals close once it has run. It may have a footer action of its own.

The second action doesn't need a place in the row. It runs at the address of the first one, as `restock.restock-and-activate`.

## Asking for a password

Before a refund, you may want to be sure who is at the keyboard. You may make users confirm their identity using `RequiresPasswordConfirmation`. They enter their [password](../users/profile.md#password-confirmation), or use their second factor if they have one:

```go title="admin/refund_order.go" preview="A Refund confirmation for order 10265 with the line The customer gets back what they paid, and a red Refund button."
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// RefundOrder records a refund issued by the store.
type RefundOrder struct{}

// Definition requires a recent identity check to close the order.
func (RefundOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Refund").Icon(schema.IconUndo2).Color(schema.ColorDanger).
		RequiresConfirmation().ModalDescription("The customer gets back what they paid.").
		RequiresPasswordConfirmation().
		VisibleFunc(func(o *models.Order) bool { return o.Status != models.OrderStatusCancelled })
}

// Authorize reserves refunds for admins.
func (RefundOrder) Authorize(_ context.Context, user *models.User, _ *models.Order) error {
	if user.Role != models.RoleAdmin {
		return auth.Deny("Only an admin refunds an order.")
	}
	return nil
}

// Handle records how much the customer received.
func (RefundOrder) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{
		"status": models.OrderStatusCancelled,
		"notes":  "Refunded $" + order.Total.String() + ".",
	}); err != nil {
		return nil, err
	}
	return action.Success("Order #" + order.Number + " refunded."), nil
}

```

This example doesn't contact a payment provider. It cancels the order and replaces the order's notes with the refunded amount.

When the user presses **Refund**, a dialog opens over the modal and asks who they are. A right answer runs the refund, with everything they typed in the modal. If they close the dialog, nothing runs and the modal stays as it was.

Halogen doesn't ask again for the next three hours. You may change that time using `PasswordConfirmation` on the panel.

A JSON request from someone who hasn't confirmed gets the answer `423`. An MCP client gets `password_confirmation_required`.

## Available methods

An action also has the [methods for its button](index.md#available-methods).

| Option | Method | Does |
|---|---|---|
| Confirmation | `RequiresConfirmation` | Ask before the action runs. |
| Password | `RequiresPasswordConfirmation` | Ask users to confirm their identity. |
| Heading | `ModalHeading`, `ModalHeadingFunc` | Set the heading, or build it from the record. |
| Description | `ModalDescription`, `ModalDescriptionFunc` | Set the text, or build it from the record. |
| Submit button | `ModalSubmitActionLabel` | Name the button that runs the action. |
| Fields | `Schema` | Add fields to the modal. |
| Steps | `form.NewWizard` | Split the fields into steps. |
| Starting values | `FillFunc` | Fill the fields from the record. |
| Record details | `Content` | Show entries of the record. |
| Icon | `ModalIcon`, `ModalIconColor` | Choose the icon and its color. |
| Width | `ModalWidth` | Choose the width. |
| Side sheet | `SlideOver` | Open the modal from the side. |
| Clicks outside | `WithoutClosingByClickingAway` | Keep the modal open. |
| Second button | `ExtraFooterAction` | Offer another action in the footer. |
| MCP warning | `Destructive` | Tell an MCP client that the action is hard to take back. |
