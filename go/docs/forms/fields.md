# Fields

Label a field, help your team fill it in and decide when the form accepts its value.

## Introduction

A field lets your team edit one value. For example, the shop uses a [text input](text-input.md) for the code on a product's shelf label:

```go title="admin/products.go" preview="A required SKU input holding AUD-1001."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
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
				form.NewTextInput(&p.SKU).Label("SKU").Required(),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name),
			)
		})
}

```

This page covers the methods that fields share, such as labels, help and defaults. A field only has the methods that make sense for it.

## Changing the label

By default, Halogen makes the label from the column's name, so `shipping_country` becomes "Shipping country". You may choose another label using `Label`:

```go title="admin/orders.go" preview="An input labelled Order number holding 10263."

// OrderNumberForm labels the order's number for what it is.
func OrderNumberForm(o *models.Order) *form.Form {
	return form.New(form.NewTextInput(&o.Number).Label("Order number"))
}

```

If the heading of a section already names the field, you may hide the label using `HiddenLabel`. Screen readers still announce it, so keep a label that makes sense on its own:

```go title="admin/products.go" preview="A Product name section with Aria Wireless Headphones in the input and no repeated label."

// NameSectionForm names the product in a section headed Product name, whose
// heading labels the field for the eye.
func NameSectionForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSection("Product name").Schema(form.NewTextInput(&p.Name).HiddenLabel()),
	)
}

```

### Placing the label beside the input

By default, the label sits above the input. Use `InlineLabel` to put it beside the input. On a narrow form, the label moves back above:

```go title="admin/customers.go" preview="A Phone label beside an input holding +1 415 555 0142."

// InlinePhoneForm sets the phone's label beside its box.
func InlinePhoneForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Phone).Tel().InlineLabel())
}

```

## Helping your team fill in a field

You may show an example in an empty field using `Placeholder`:

```go title="admin/customers.go" preview="An empty Phone input suggesting +1 555 0100."

// PhonePlaceholderForm shows the shape of a phone number while the box is
// empty.
func PhonePlaceholderForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Phone).Tel().Placeholder("+1 555 0100"))
}

```

A placeholder disappears as soon as someone types. For instructions that should stay in view, use `HelperText`:

```go title="admin/products.go" preview="A Stock input showing 25 with Reordered below 10 units underneath."

// StockHelpForm says under the stock when the warehouse reorders.
func StockHelpForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Stock).HelperText("Reordered below 10 units."))
}

```

### Adding a hint

To show a short note at the other end of the label's row, use `Hint`:

```go title="admin/orders.go" preview="A Shipping country input with the hint Where the parcel goes."

// ShippingCountryHintForm says beside the label where the country is for.
func ShippingCountryHintForm(o *models.Order) *form.Form {
	return form.New(form.NewTextInput(&o.ShippingCountry).Hint("Where the parcel goes"))
}

```

You may add an icon to the hint using `HintIcon`:

```go title="admin/orders.go" preview="A lock beside the hint Set by the store above order number 10263."

// StoreNumberForm marks the order's number as the store's, with a lock.
func StoreNumberForm(o *models.Order) *form.Form {
	return form.New(form.NewTextInput(&o.Number).Hint("Set by the store").HintIcon(schema.IconLock))
}

```

To draw attention to the hint, give it a color using `HintColor`:

```go title="admin/products.go" preview="A Price input with the amber hint Includes tax."

// PriceHintForm warns, beside the price's label, that it includes tax.
func PriceHintForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Price).Hint("Includes tax").HintColor(schema.ColorWarning))
}

```

If the icon is enough, you may leave out the text and explain the icon in a tooltip using `HintIconTooltip`:

```go title="admin/orders.go" preview="A lock opposite the Number label. Hover over it to read how the store numbers orders."

// ExplainedNumberForm explains, on the lock's hover and focus, who numbers
// the orders.
func ExplainedNumberForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).
			HintIcon(schema.IconLock).
			HintIconTooltip("The store numbers orders as customers place them."),
	)
}

```

To put a button beside the hint, see [form actions](form-actions.md).

### Formatting help and hints

Help and hints may use Markdown. Pass `form.Markdown` to `HelperText` or `Hint` in place of plain text.

You may also put an icon right after the label. Pass `form.NewIconSlot` to the `AfterLabel` method:

```go title="admin/products.go" preview="A store icon after SKU, a Warehouse hint and a reminder with shelf label in bold."
form.NewTextInput(&p.SKU).
	Label("SKU").
	AfterLabel(form.NewIconSlot(schema.IconStore)).
	Hint("Warehouse").
	HelperText(form.Markdown("Use the code on the **shelf label**.")),
```

For text in the same place, use `form.NewTextSlot`. You may put an icon before the text using `PrefixIcon`, and color both using `Color`:

```go title="admin/products.go" preview="A gray globe and Public after the Name label."

// PublicNameForm marks the product's name as what the store shows.
func PublicNameForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).AfterLabel(
			form.NewTextSlot("Public").
				PrefixIcon(schema.IconGlobe).
				Color(schema.ColorGray),
		),
	)
}

```

### Counting characters

You may count the characters as someone types. Pass `form.NewCharacterCountSlot` to the `BelowContent` method. If the field has a maximum length, the count shows it too:

```go title="admin/products.go" preview="A product code of AUD-1001 with 8 / 32 below it."

// SKUCountForm counts the SKU's characters against its limit.
func SKUCountForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).MaxLength(32).BelowContent(form.NewCharacterCountSlot()))
}

```

The `BelowContent` method takes text and icons as well. A character count can't go after the label.

## Requiring a value

The `Required` method adds an asterisk to the label, and the server refuses an empty value:

```go title="admin/customers.go" preview="An asterisk beside Name above Ethan Carter."

// NameForm requires the customer's name.
func NameForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Name).Required())
}

```

To require the value on one page only, use `RequiredOn`. Here your team enters the order number when creating an order, and `DisabledOn` keeps it from changing on the edit page:

```go title="admin/orders.go" preview="A disabled Number input holding 10263 without a required mark on the edit page."

// NumberOnCreateForm requires the number on the create page and keeps it
// as it is on the edit page.
func NumberOnCreateForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).
			RequiredOn(schema.OperationCreate).
			DisabledOn(schema.OperationEdit),
	)
}

```

To require a value without showing the asterisk, use `WithoutRequiredMark`:

```go title="admin/categories.go" preview="A required Name field holding Headphones with no asterisk."

// UnmarkedNameForm requires the category's name without marking its label.
func UnmarkedNameForm(c *models.Category) *form.Form {
	return form.New(form.NewTextInput(&c.Name).Required().WithoutRequiredMark())
}

```

If the column can't be null, its select, radio, toggle buttons, icon or date is required without calling the method. If you give the field a [default](#setting-a-default), the asterisk isn't shown, because the form starts with a value.

### Checking a field before submission

By default, the server validates a field when the form is submitted. You may also check it as soon as someone changes it and moves on, using `LiveValidation`. This check saves nothing.

For example, you may tell your team right away that an email address is taken:

```go title="admin/customers.go" preview="An error below Email says the address is taken, with Phone still empty."
form.NewTextInput(&c.Email).Email().Required().Unique().LiveValidation(),
form.NewTextInput(&c.Phone).Tel().WithoutLiveValidation(),
```

If the [whole panel](#setting-panel-defaults) checks fields early, you may make one field wait for the submission using `WithoutLiveValidation`. For the rules you may add and the wording of errors, see [validation](validation.md).

## Setting a default

You may start the create page with a value using `Default`. In this example, each product starts as a draft:

```go title="admin/products.go" preview="An open Status select with Draft chosen and Active and Archived available."

// DraftStatusForm starts a new product as a draft.
func DraftStatusForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSelect(&p.Status).
			EnumOptions(models.ProductStatuses...).
			Default(models.ProductStatusDraft),
	)
}

```

If the value depends on the moment or on the user, pass a function to `DefaultFunc`. Here an order starts with the current date and time:

```go title="admin/orders.go"

// PlacedNowForm starts a new order as placed at the moment the page opens.
func PlacedNowForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.PlacedAt).DefaultFunc(func(ctx context.Context) (time.Time, error) {
			return date.Now(ctx), nil
		}),
	)
}

```

The function runs on the server, so it may also ask the database. Here a new category goes after the others:

```go title="admin/categories.go"

// LastPositionForm puts a new category after the others.
func LastPositionForm(c *models.Category) *form.Form {
	return form.New(
		form.NewTextInput(&c.Position).DefaultFunc(func(ctx context.Context) (int32, error) {
			listed, err := model.Query[models.Category]().Count(ctx)
			return int32(listed) + 1, err
		}),
	)
}

```

The function runs each time a page loads the form, so keep its query fast. If it returns an error, the page shows that error.

The default also applies when a request creates a record without sending the field. It never changes a record that already exists.

## Showing a field on particular pages

You may hide a field on some pages using `HiddenOn`. In this example, the create page doesn't ask when the order shipped:

```go title="admin/orders.go"

// ShippedAtForm leaves the ship date off the create page, since an order
// hasn't shipped.
func ShippedAtForm(o *models.Order) *form.Form {
	return form.New(form.NewDateTimePicker(&o.ShippedAt).HiddenOn(schema.OperationCreate))
}

```

If it's shorter to list the pages that have the field, use `VisibleOn`. Pass all the pages in one call. Here the order number appears when creating or viewing an order:

```go title="admin/orders.go"

// NumberOnCreateAndViewForm shows the number on the create and View pages
// alone.
func NumberOnCreateAndViewForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).Required().VisibleOn(schema.OperationCreate, schema.OperationView),
	)
}

```

A field that is hidden on a page is neither validated nor saved there. To send a value without showing an input, use a [hidden field](hidden.md).

### Depending on another field

You may hide a field while a [condition](conditional-fields.md) holds using `HiddenWhen`, and require it using `RequiredWhen`. Here the gift message appears, and is required, once someone chooses gift wrapping:

```go title="admin/orders.go" preview="Gift wrap is on and the required Gift message reads Happy birthday, Maya!"
form.NewToggle(&o.GiftWrap),
form.NewTextarea(&o.Notes).
	Label("Gift message").
	HiddenWhen(form.Field(&o.GiftWrap).Eq(false)).
	RequiredWhen(form.Field(&o.GiftWrap).IsTrue()),
```

The `VisibleWhen` method shows a field only while its condition holds. By default, a field that a condition hides isn't saved. If you want to save it anyway, use `DehydratedWhenHidden`:

```go title="admin/products.go"

// KeptFeaturedForm keeps the featured flag while the status hides it.
func KeptFeaturedForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSelect(&p.Status).EnumOptions(models.ProductStatuses...),
		form.NewToggle(&p.Featured).
			VisibleWhen(form.Field(&p.Status).Eq(models.ProductStatusActive)).
			DehydratedWhenHidden(),
	)
}

```

Here a change to Featured is saved even if someone then turns the product back into a draft. The method doesn't save a field that is hidden on the page, disabled or read-only.

## Preventing changes

If your team should see a value without changing it, use `Disabled`:

```go title="admin/products.go" preview="A disabled product code holding AUD-1001."

// DisabledSKUForm shows the SKU without letting anyone change it.
func DisabledSKUForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).Disabled())
}

```

To disable it on one page only, use `DisabledOn`. Here your team chooses the customer when taking the order, and can't change it later:

```go title="admin/orders.go" preview="A disabled Customer select showing Ethan Carter."

// CustomerOnCreateForm chooses the order's customer on the create page and
// keeps them on the edit page.
func CustomerOnCreateForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).
			Relationship(&o.Customer, &o.Customer.Name).
			Label("Customer").
			Required().
			DisabledOn(schema.OperationEdit),
	)
}

```

To disable it depending on the rest of the form, pass a [condition](conditional-fields.md) to `DisabledWhen`. Here the shipping method can't change once the order has shipped:

```go title="admin/orders.go" preview="A Shipped status above a disabled Shipping method holding Express."

// LockedMethodForm keeps the shipping method of an order on its way.
func LockedMethodForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewSelect(&o.ShippingMethod).
			EnumOptions(models.ShippingMethodStandard, models.ShippingMethodExpress, models.ShippingMethodPickup).
			DisabledWhen(form.Field(&o.Status).IsIn(models.OrderStatusShipped, models.OrderStatusDelivered)),
	)
}

```

For a value that your application calculates, such as a total, use `ReadOnly`:

```go title="admin/orders.go" preview="A read-only Total input with a dollar sign before 378.00."

// PaidTotalForm shows what the customer paid, which the form never changes.
func PaidTotalForm(o *models.Order) *form.Form {
	return form.New(form.NewTextInput(&o.Total).Prefix("$").ReadOnly())
}

```

The server ignores a value sent for any of these fields, so an edit keeps what the record holds.

A new record still needs a value for each column that can't be empty. Set it in the `MutateBeforeCreate` [hook](../resources/lifecycle-hooks.md). Give the field a [default](#setting-a-default) too, or the panel doesn't start.

### Deciding who may see or change a field

You may show a field only to some users by passing an ability to `VisibleFor`. If the others may read the value but not change it, use `EditableFor`:

```go title="admin/products.go"
import (
	"context"

	"go.laravel.com/auth"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

func managePrices() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

func Prices(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Cost).VisibleFor(managePrices),
		form.NewTextInput(&p.Price).EditableFor(managePrices),
	)
}

```

Here only admins see the cost. Staff see the price but can't change it. To define an ability, see [authorization](../users/authorization.md).

## Focusing a field

You may place the cursor in a field when the page opens using `Autofocus`. If several fields ask for it, the first one gets it:

```go title="admin/products.go" preview="An empty required Name input ready for typing."

// FocusedNameForm puts the cursor in the product's name as the page opens.
func FocusedNameForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Name).Required().Autofocus())
}

```

## Arranging fields in columns

By default, a field takes a full row of the form, or one column inside a [grid](layout.md). You may choose how many columns it takes using `ColumnSpan`:

```go title="admin/orders.go" preview="Number and Total share a row above Notes spanning two columns."

// SpannedForm puts the number and the total side by side above notes that
// span both columns.
func SpannedForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).ColumnSpan(1),
		form.NewTextInput(&o.Total).Prefix("$").ColumnSpan(1),
		form.NewTextarea(&o.Notes).Rows(3).ColumnSpan(2),
	).Columns(2)
}

```

To fill the row whatever the number of columns, use `ColumnSpanFull`:

```go title="admin/orders.go" preview="Number and Shipping country share a row above a full-width Notes textarea."

// FullRowNotesForm puts the notes on a row of their own below the number
// and the shipping country.
func FullRowNotesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).ColumnSpan(1),
		form.NewTextInput(&o.ShippingCountry).ColumnSpan(1),
		form.NewTextarea(&o.Notes).Rows(3).ColumnSpanFull(),
	).Columns(2)
}

```

You may also change the span with the width of the form. Pass a responsive value to `ResponsiveColumnSpan`:

```go title="admin/products.go" preview="A three-column grid holding the Name input, Aria Wireless Headphones, and the SKU input, AUD-1001."

// NameAndSKUForm gives the name two of the grid's three columns once the
// container is wide enough, and the SKU the third.
func NameAndSKUForm(p *models.Product) *form.Form {
	return form.New(
		form.NewGrid().Columns(3).Schema(
			form.NewTextInput(&p.Name).ResponsiveColumnSpan(
				schema.NewResponsive(schema.NewColumnSpan(1)).From(schema.ContainerSize2XL, schema.NewColumnSpan(2)),
			),
			form.NewTextInput(&p.SKU),
		),
	)
}

```

### Choosing a starting column and order

The `ColumnStart` method places a field in a certain column, counting from one. Here the total starts in the second column, and the first one stays empty:

```go title="admin/orders.go" preview="Number across a full row above Total in the second column, with the first column empty."

// TotalOnTheRightForm starts the total in the second column, leaving the
// first one empty.
func TotalOnTheRightForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number),
		form.NewTextInput(&o.Total).
			Prefix("$").
			ColumnSpan(1).
			ColumnStart(schema.NewResponsive(2)),
	).Columns(2)
}

```

You may change the order on the screen using `ColumnOrder`. A field with a negative number comes before the others, and one with a positive number comes after them:

```go title="admin/orders.go" preview="Total appears before Number, followed by Shipping country on the next row."

// TotalFirstForm draws the total before the number, which the keyboard
// still reaches first.
func TotalFirstForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).ColumnSpan(1),
		form.NewTextInput(&o.Total).
			Prefix("$").
			ColumnSpan(1).
			ColumnOrder(schema.NewResponsive(-1)),
		form.NewTextInput(&o.ShippingCountry).ColumnSpan(1),
	).Columns(2)
}

```

See [layouts](layout.md) for grids, groups and container sizes.

## Setting panel defaults

You may set some defaults for every form of the panel. Pass `halogen.NewFormDefaults` to the panel's `FormDefaults` method:

```go title="admin/panel.go"
FormDefaults(halogen.NewFormDefaults().WithoutTrim().WithoutSeconds().LiveValidation())
```

- By default, Halogen trims the spaces around text, except in a password. The `WithoutTrim` method keeps them.
- By default, time pickers show seconds. The `WithoutSeconds` method hides them.
- By default, the server validates a form when it's submitted. The `LiveValidation` method also checks each field as your team leaves it.

A field's own setting wins over the panel's.

## Collecting a value without saving it

Suppose you want to ask whether to email the customer an order confirmation. Your application needs the answer once, after it creates the order, so it doesn't need a column.

Use `FormWithExtra`, whose callback receives the extra input beside the probe of the model. In `AfterCreate`, read the answer with `form.Extra[OrderInput](ctx)`:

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

If a request leaves out the toggle, Halogen uses its default, so this example sends the email. To send it only when someone asks, start the toggle off.

To fill in an extra field on the edit page, set its value in `MutateBeforeFill`. If the answer decides something before the record is written, read it in the `BeforeCreate` or `BeforeSave` [hook](../resources/lifecycle-hooks.md).

An extra input also helps when someone must type an email address twice. The `Confirmed` rule compares a field with the one that has the same name and `_confirmation` after it. Only the first is saved on the record:

```go title="admin/customers.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// CustomerInput is the address typed again, which nothing stores.
type CustomerInput struct {
	EmailConfirmation string `json:"email_confirmation"`
}

// Customers is the shop's customers, whose form asks for the email address
// twice.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		FormWithExtra(func(c *models.Customer, in *CustomerInput) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique().Confirmed(),
				form.NewTextInput(&in.EmailConfirmation).Label("Confirm email").Email().Required(),
				form.NewTextInput(&c.Country).Required().MaxLength(100),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		})
}

```

## Available methods

For what the endings of the names mean, such as `When` and `Func`, see [method names](../reference/method-names.md).

| Option | Method | Does |
|---|---|---|
| Label | `Label`, `HiddenLabel`, `InlineLabel` | Change, hide or move the label. |
| Guidance | `Placeholder`, `HelperText` | Show an example or lasting instructions. |
| Hint | `Hint`, `HintIcon`, `HintColor`, `HintIconTooltip` | Add a note or icon beside the label. |
| Formatting | `Markdown` | Use plain text or Markdown. |
| Placement | `AfterLabel`, `BelowContent` | Add content after the label or below the input. |
| Content | `NewTextSlot`, `NewIconSlot`, `NewCharacterCountSlot` | Show text, an icon or a count. |
| Decoration | `PrefixIcon`, `Color` | Add an icon or color to the text. |
| Required | `Required`, `RequiredOn`, `RequiredWhen` | Require a value always, on a page or under a condition. |

| Asterisk | `WithoutRequiredMark` | Hide the mark and keep the rule. |
| Timing | `LiveValidation`, `WithoutLiveValidation` | Check a changed field on blur or wait for submission. |
| Initial value | `Default`, `DefaultFunc` | Set the value on the create page. |
| Pages | `HiddenOn`, `VisibleOn` | Exclude or include particular pages. |
| Conditions | `HiddenWhen`, `VisibleWhen`, `DehydratedWhenHidden` | Control visibility and submission. |
| Disabled | `Disabled`, `DisabledOn`, `DisabledWhen` | Disable a field always, on a page or under a condition. |
| Read only | `ReadOnly` | Display a value without accepting changes. |
| Access | `VisibleFor`, `EditableFor` | Check an ability to see or edit the value. |
| Focus | `Autofocus` | Focus the field when the page opens. |
| Width | `ColumnSpan`, `ResponsiveColumnSpan`, `ColumnSpanFull` | Take several columns or the full row. |
| Position | `ColumnStart`, `ColumnOrder` | Set a starting column or visual order. |
| Panel defaults | `FormDefaults`, `NewFormDefaults` | Set defaults for all forms. |
| Panel options | `WithoutTrim`, `WithoutSeconds`, `LiveValidation` | Keep spaces, omit seconds or check fields early. |
| Extra input | `FormWithExtra`, `form.Extra` | Collect a value apart from the record. |
| Confirmation | `Confirmed` | Check a second copy of a value. |
