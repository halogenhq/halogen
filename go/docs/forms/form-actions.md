# Form Actions

Put a button beside a field or between fields to copy a value, fill an input or look up a record.

## Introduction

A form action is a button that works with the values in a form before anyone saves it. For example, you may put a button at the end of a product code that copies it to the clipboard.

Use `action.NewCopyClientAction` to choose the value to copy, and `SuffixAction` to place the button:

```go title="admin/products.go" preview="A copy button at the end of the input holding AUD-1001."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products asks for a product's SKU.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.SKU).SuffixAction(action.NewCopyClientAction("Copy SKU", &p.SKU).Icon(schema.IconCopy)),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name),
			)
		})
}

```

This action runs in the browser, without a request. If you need to look something up, [run the action on the server](#running-an-action-on-the-server).

## Filling a field from another field

Suppose your team should be able to fill in a product's slug from its name with one click. Pass the label, the field to fill, the field to read and the change to make to `action.NewSetClientAction`.

The `Link` method shows the action as a text link, and `HintAction` places it at the other end of the label's row:

```go title="admin/products.go" preview="A Generate from name link beside the Slug label above aria-headphones, with Aria Wireless Headphones in the Name input."

// SlugForm fills the slug from the product's name, in the browser.
func SlugForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		form.NewTextInput(&p.Slug).Required().HintAction(
			action.NewSetClientAction("Generate from name", &p.Slug, &p.Name, schema.DeriveTransformSlug).Link(),
		),
	)
}

```

Your team may still edit the slug afterwards. Halogen checks it when the form is saved. To fill in the slug as someone types the name, use a [derived value](text-input.md#filling-one-field-from-another) instead.

### Placing an action inside the input

To show the same action at the end of the input, give it an icon using `Icon` and pass it to `SuffixAction`:

```go title="admin/products.go" preview="A Name input holding Aria Wireless Headphones and a wand button at the end of the Slug input."
import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// GeneratedSlugForm places a button in the slug's box that fills it from
// the name again, in the browser.
func GeneratedSlugForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		form.NewTextInput(&p.Slug).Required().SuffixAction(
			action.NewSetClientAction("Generate from name", &p.Slug, &p.Name, schema.DeriveTransformSlug).
				Icon(schema.IconWandSparkles),
		),
	)
}

```

To put an action before the value, use `PrefixAction`:

```go title="admin/products.go" preview="A Copy SKU button before the product code AUD-1001."

func CopyCode(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).PrefixAction(action.NewCopyClientAction("Copy SKU", &p.SKU)))
}

```

## Running an action on the server

Suppose your team chooses a customer while taking an order. You may give them a button that looks up the customer and fills in the shipping country.

Implement `action.Form` for the model that the form edits. The action has three parts:

- `Definition` describes the button. Set its name using `Label` and its icon using `Icon`. The `IconButton` method shows the icon alone.
- `Authorize` decides who may run the action. It receives the record on the edit page and `nil` on the create page.
- `Handle` does the work. Read a field using `Get` and change one using `Set`.

The last type of an action that asks for nothing is `struct{}`.

```go title="admin/use_customer_country.go"
import (
	"context"
	"net/http"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// UseCustomerCountry fills an order's shipping country from its customer's,
// where their orders ship unless they ask for another. The form shows the
// country at once, and the save writes it.
type UseCustomerCountry struct{}

// Definition shows the action as an icon beside the field.
func (UseCustomerCountry) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Use the customer's country").
		Icon(schema.IconMapPin).
		IconButton()
}

// Authorize lets those who may change the order, or take one on the create
// page, run it.
func (UseCustomerCountry) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	if order == nil {
		return policies.CreateOrder()(ctx, user)
	}

	return policies.UpdateOrder(order)(ctx, user)
}

// Handle sets the shipping country to the chosen customer's.
func (UseCustomerCountry) Handle(ctx context.Context, state *form.State, o *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	noCustomer := web.Errorf(http.StatusUnprocessableEntity, "Choose the customer first.")
	id, chosen := state.Get(&o.CustomerID)
	if !chosen {
		return nil, noCustomer
	}
	customer, err := model.Find[models.Customer](ctx, id)
	if db.IsNotFound(err) {
		return nil, noCustomer
	}
	if err != nil {
		return nil, err
	}
	state.Set(&o.ShippingCountry, customer.Country)

	return action.None(), nil
}

```

If nobody chose a customer yet, the action asks your team to do so first. Otherwise the country appears in the form straight away. The order itself only changes when someone saves the form.

You may run server actions on the create and edit pages of a resource, and on a [page of your own](../panels/custom-pages.md) that submits a form.

### Adding the action to a field

Wrap the action in `action.NewFormAction` and pass it to `SuffixAction` to put its button at the end of an input:

```go title="admin/orders.go" preview="Ethan Carter in the Customer select and a map pin button at the end of an empty Shipping country input."
form.NewTextInput(&o.ShippingCountry).
	Required().
	MaxLength(100).
	SuffixAction(action.NewFormAction(UseCustomerCountry{})),
```

To put the button in the label's row instead, use `HintAction`:

```go title="admin/orders.go" preview="Ethan Carter in the Customer select and a map pin button beside the Shipping country label."

// CustomerCountryForm fills the shipping country from the chosen customer.
func CustomerCountryForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).
			Relationship(&o.Customer, &o.Customer.Name).
			Label("Customer").
			Required(),
		form.NewTextInput(&o.ShippingCountry).HintAction(action.NewFormAction(shop.UseCustomerCountry{})),
	)
}

```

Place each action once in a form. Halogen finds an action by its name, so the panel doesn't start if two of them have the same one.

## Asking for input

Some actions need an answer first. For example, your team may write a product code as a department and a number, which the shop puts together. Give the action fields using `Schema`, as you would for a [record action](../actions/modals.md#collecting-input). A click opens them in a modal:

```go title="admin/compose_sku.go" preview="A Compose the SKU dialog over the form, with a Department and a Number input and a Fill in the SKU button."
import (
	"context"
	"fmt"
	"strings"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"

	"shop/models"
	"shop/policies"
)

type ComposeSKUInput struct {
	Department string `json:"department"`
	Number     int32  `json:"number"`
}

// ComposeSKU builds a product code from its department and its number.
type ComposeSKU struct{}

func (ComposeSKU) Definition(d *action.Definition[models.Product, ComposeSKUInput]) *action.Definition[models.Product, ComposeSKUInput] {
	return d.Label("Compose").Button().
		ModalHeading("Compose the SKU").
		ModalSubmitActionLabel("Fill in the SKU").
		Schema(func(in *ComposeSKUInput) []form.Component {
			return []form.Component{
				form.NewTextInput(&in.Department).Required().MaxLength(3).Placeholder("AUD"),
				form.NewTextInput(&in.Number).Required().MinValue(1).MaxValue(9999),
			}
		})
}

func (ComposeSKU) Authorize(ctx context.Context, user *models.User, _ *models.Product) error {
	return policies.CreateProduct()(ctx, user)
}

func (ComposeSKU) Handle(_ context.Context, state *form.State, p *models.Product, _ *models.User, input ComposeSKUInput) (*action.Result, error) {
	state.Set(&p.SKU, fmt.Sprintf("%s-%04d", strings.ToUpper(input.Department), input.Number))

	return action.None(), nil
}

```

The struct is the action's last type, and `Handle` receives it as the last argument. The server checks the values against the rules of the fields first. If one is wrong, its message shows in the modal. To refuse a value from `Handle`, return a `web.InputError` with a message for its field. Once the action has run, the modal closes and the form shows what changed.

The fields work in the browser alone. You may use layouts, [conditions](conditional-fields.md) and [validation rules](validation.md), and a select with options that you list. The panel doesn't start if a field needs more:

- A select that finds its options in the database or in another field, and an icon picker.
- A file upload, a rich editor, and a Markdown editor whose toolbar attaches files.
- A field with `AfterStateUpdated`, or a wizard step with `AfterValidation`.
- A field or a layout that a policy shows, using `VisibleFor` or `EditableFor`.

## Asking for confirmation

You may ask your team to confirm an action using `RequiresConfirmation`. To explain what will happen, use `ModalHeading` and `ModalDescription`.

In this example, the shop asks before it puts a product code in capitals. The `Button` method shows the action as a button, `Tooltip` explains it, and `PrefixAction` places it before the code:

```go title="admin/normalize_sku.go" preview="A confirmation asking Capitalize the SKU? above the product code aud-1001."
import (
	"context"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/rate"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// NormalizeSKU writes the SKU in capitals, in the form, before the save.
type NormalizeSKU struct{}

func (NormalizeSKU) Definition(d *action.Definition[models.Product, struct{}]) *action.Definition[models.Product, struct{}] {
	return d.Label("Capitalize").Button().Tooltip("Convert the SKU to uppercase").
		RequiresConfirmation().ModalHeading("Capitalize the SKU?").
		ModalDescription("This replaces the letters in the SKU with capitals.").
		AuthorizationTooltip().RateLimit(rate.PerHour(30))
}

func (NormalizeSKU) Authorize(_ context.Context, user *models.User, _ *models.Product) error {
	if user.Role == models.RoleAdmin {
		return nil
	}

	return auth.Deny("Only an admin changes the catalog.")
}

func (NormalizeSKU) Handle(_ context.Context, state *form.State, p *models.Product, _ *models.User, _ struct{}) (*action.Result, error) {
	if sku, ok := state.Get(&p.SKU); ok {
		state.Set(&p.SKU, strings.ToUpper(sku))
	}

	return action.None(), nil
}

// NormalizedSKUForm places the action at the start of the SKU's box.
func NormalizedSKUForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).PrefixAction(action.NewFormAction(NormalizeSKU{})))
}

```

The `RateLimit` method limits how often a user may run the action. Here they may run it 30 times an hour.

To make sure of who is at the keyboard, use `RequiresPasswordConfirmation`. If the user hasn't [confirmed their password](../users/profile.md#password-confirmation) recently, a dialog over the form asks for it first:

```go title="admin/normalize_sku.go"

func definition(d *action.Definition[models.Product, struct{}]) *action.Definition[models.Product, struct{}] {
	return d.Label("Capitalize").RequiresPasswordConfirmation()
}

```

A form action can't open in a slide-over, have a second action in its modal's footer or a keyboard shortcut, run on a queue, change a table row early or ask for a record's version. For any of these, use a [record action](../actions/modals.md).

## Explaining why an action is unavailable

By default, Halogen hides an action that the user may not run. You may keep the button in view and say why it's refused:

- `AuthorizationTooltip` shows the reason in a tooltip, as in the example that asks for confirmation.
- `AuthorizationNotification` shows it when someone clicks the button.

```go title="admin/normalize_sku.go"

func availability(d *action.Definition[models.Product, struct{}]) *action.Definition[models.Product, struct{}] {
	return d.AuthorizationNotification().
		AuthorizationMessage("Only an admin changes the catalog.")
}

```

The reason is the message of your policy's denial. If the policy only answers no, set a message using `AuthorizationMessage`. Without either, the button stays hidden.

Check the record in `Authorize`. A form action can't use `VisibleFunc`, `DisabledFunc`, `ModalHeadingFunc` or `ModalDescriptionFunc`, and the panel doesn't start if it does.

## Placing actions in a row

If an action belongs to several fields, you may give it a row of its own. Pass both kinds of action to `form.NewActions`, in the order they should appear:

```go title="admin/orders.go" preview="Number, Customer and Shipping country above a row with the map pin button and a Copy order number button."

// OrderActionsForm shows a row of actions among the order's fields: one
// that the server runs, and one that the browser runs alone.
func OrderActionsForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).Required(),
		form.NewSelect(&o.CustomerID).
			Relationship(&o.Customer, &o.Customer.Name).
			Label("Customer").
			Required(),
		form.NewTextInput(&o.ShippingCountry).Required(),
		form.NewActions(
			action.NewFormAction(UseCustomerCountry{}),
			action.NewCopyClientAction("Copy order number", &o.Number),
		),
	)
}

```

By default, the row spans every column of the form. You may change its place using `ColumnSpan`, `ResponsiveColumnSpan`, `ColumnStart` and `ColumnOrder`, as you would [on a field](fields.md#arranging-fields-in-columns). Here a copy button sits in the second column, beside the order number:

```go title="admin/orders.go" preview="The Number input holding 10263 with Copy order number in the second column."
return form.New(
	form.NewTextInput(&o.Number).ColumnSpan(1),
	form.NewActions(action.NewCopyClientAction("Copy order number", &o.Number)).
		ColumnSpan(1).
		ColumnStart(schema.NewResponsive(2)).
		ColumnOrder(schema.NewResponsive(1)),
).Columns(2)
```

### Showing the row when it's useful

The country button can't do anything until your team chooses a customer. Give the row a [condition](conditional-fields.md) using `VisibleWhen` to show it only then:

```go title="admin/orders.go"
form.NewActions(action.NewFormAction(UseCustomerCountry{})).
	VisibleWhen(form.Field(&o.CustomerID).Filled()),
```

To hide the row while a condition holds, use `HiddenWhen`. To leave it out of a page, use `HiddenOn`.

## Available methods

For the other methods of a button, see [actions](../actions/index.md).

| Option | Method | Does |
|---|---|---|
| Server action | `NewFormAction` | Run an action on the current form values. |
| Definition | `Definition`, `Authorize`, `Handle` | Describe the action, check access and run it. |
| Values | `Get`, `Set` | Read and update the form. |
| Browser action | `NewCopyClientAction`, `NewSetClientAction` | Copy a value or fill a field without a request. |
| Label row | `HintAction` | Place an action beside the hint. |
| Start of input | `PrefixAction` | Place an action before the value. |
| End of input | `SuffixAction` | Place an action after the value. |
| Trigger | `Label`, `Icon`, `Button`, `Link`, `IconButton`, `Tooltip` | Choose how the action appears. |

| Denial | `AuthorizationTooltip`, `AuthorizationNotification` | Explain a denial in a tooltip or notification. |
| Denial message | `AuthorizationMessage` | Explain a denial that has no message. |
| Input | `Schema` | Ask for values in a modal. |
| Confirmation | `RequiresConfirmation`, `ModalHeading`, `ModalDescription` | Ask before making a change. |
| Identity | `RequiresPasswordConfirmation` | Ask who is running the action. |
| Frequency | `RateLimit` | Limit repeated runs. |
| Row | `NewActions` | Group actions between fields. |
| Row visibility | `HiddenOn`, `VisibleWhen`, `HiddenWhen` | Hide the row on a page or under a condition. |
| Grid | `ColumnSpan`, `ResponsiveColumnSpan`, `ColumnSpanFull`, `ColumnStart`, `ColumnOrder` | Place the row in a grid. |
