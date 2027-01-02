# Conditional Fields

Show, require or change a field as your team fills in another one.

## Introduction

Some fields only matter once another one has a certain value. You may show a field depending on the rest of the form using `VisibleWhen`:

```go title="admin/orders.go" preview="A Shipped status above the Shipped at picker, which holds November 15, 2026."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders asks for tracking once the order has shipped.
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
			return form.New(
				form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
				form.NewDateTimePicker(&o.ShippedAt).
					VisibleWhen(form.Field(&o.Status).IsIn(models.OrderStatusShipped, models.OrderStatusDelivered)),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number),
			)
		})
}

```

The picker appears as soon as someone selects "Shipped" or "Delivered", without a request to the server. When the form is saved, the server checks the same condition again. A hidden field isn't saved, so an edit keeps the value the record already has.

There are three tools on this page:

- A [condition](#writing-a-condition) looks at the values already in the form.
- A [live field](#live-fields) asks your server for something the browser doesn't know.
- A [function on the value](#transforming-values) changes it before or after the form.

## Writing a condition

A condition starts with `form.Field` and a pointer to a field of the probe. You then call a method that tests its value.

### Matching a value

The `Eq` method matches one value. The `IsIn` method matches any value of a list, as in the first example.

If the field itself holds several values, such as a select with several choices, `IsIn` holds as soon as one of them is in your list. The `Eq` method compares the whole list, in the same order.

For a toggle or a checkbox, use `IsTrue`.

### Checking if a field is filled

You may check that a field has a value using `Filled`. For example, a sale only needs an end date once it has a price:

```go title="admin/products.go" preview="A Sale price of 199.00 above a Sale ends at picker holding December 1, 2026."

// SaleForm asks when the sale ends once it has a price.
func SaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SalePrice).Prefix("$"),
		form.NewDateTimePicker(&p.SaleEndsAt).VisibleWhen(form.Field(&p.SalePrice).Filled()),
	)
}

```

The `Blank` method checks the opposite. Spaces alone count as blank, and so does an empty list. A zero counts as filled, and so does a switch that is off.

### Comparing numbers and dates

You may compare a field with a value or with another field. The methods are `GT`, `GTE`, `LT` and `LTE` for a value, and `GTField`, `GTEField`, `LTField` and `LTEField` for another field. In this example, the form warns about a sale price that isn't lower than the price:

```go title="admin/products.go" preview="A Price of 249.00 and a Sale price of 259.00 above a warning that the sale price isn’t lower than the price."

// SalePriceForm warns about a sale price that isn't lower.
func SalePriceForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Price).Prefix("$"),
		form.NewTextInput(&p.SalePrice).Prefix("$"),
		form.NewCallout("The sale price isn't lower than the price").
			Status(schema.StatusWarning).
			VisibleWhen(form.Field(&p.SalePrice).GTEField(form.Field(&p.Price))),
	)
}

```

If either value is missing, the comparison doesn't hold. This is why an empty sale price shows no warning.

### Checking text

You may check how a text begins using `StartsWith`. Here only audio products, whose codes start with `AUD-`, have a manual:

```go title="admin/products.go"

// ManualForm takes the manual of an audio product.
func ManualForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SKU).Label("SKU"),
		form.NewFileUpload(&p.Manual).VisibleWhen(form.Field(&p.SKU).StartsWith("AUD-")),
	)
}

```

To find the text anywhere in the value, use `Contains`. Both methods tell capitals from small letters.

### Counting the items of a list

To check whether a list has more than one item, use `CountGt(1)`:

```go title="admin/customers.go" preview="New arrivals and Offers checked, above a note that this customer gets several emails a week."

// NewslettersForm tells when a customer gets several newsletters.
func NewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).EnumOptions(models.Newsletters...),
		form.NewCallout("This customer gets several emails a week").
			VisibleWhen(form.Field(&c.Newsletters).CountGt(1)),
	)
}

```

### Combining conditions

Use `And` when two conditions must both hold. In this example, the home page only features active products that are in stock:

```go title="admin/products.go" preview="An Active status and a Stock of 25 above the Featured switch, which is on."

// FeaturedForm offers the home page's spot to an active product in stock.
func FeaturedForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSelect(&p.Status).EnumOptions(models.ProductStatuses...),
		form.NewTextInput(&p.Stock).MinValue(0),
		form.NewToggle(&p.Featured).VisibleWhen(
			form.Field(&p.Status).Eq(models.ProductStatusActive).
				And(form.Field(&p.Stock).GT(0)),
		),
	)
}

```

Use `Or` when one of them is enough, and `Not` to turn a condition around. Here the form asks for notes on a parcel that leaves the country, and on every gift:

```go title="admin/orders.go"

// NotesForm asks for notes on a gift or a parcel that leaves the country.
func NotesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.ShippingCountry),
		form.NewToggle(&o.GiftWrap),
		form.NewTextarea(&o.Notes).VisibleWhen(
			form.Field(&o.ShippingCountry).Eq("United States").
				Not().
				Or(form.Field(&o.GiftWrap).IsTrue()),
		),
	)
}

```

### Reading the form around an item

In the items of a [repeater](repeater.md) or a [builder](builder.md), a condition reads the fields of the same item. To read a field of the form around the item, pass `form.Field` a pointer from the function of that form. In this example, a customer in the United States needs a postal code in each address:

```go title="admin/customers.go"

// PostalCodeForm asks a customer in the United States for the code of each address.
func PostalCodeForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Country).Options(
			form.Option("Canada", "Canada"),
			form.Option("United States", "United States"),
		),
		form.NewRepeater(&c.Addresses).Schema(func(a *models.Address) []form.Component {
			return []form.Component{
				form.NewTextInput(&a.Street),
				form.NewTextInput(&a.PostalCode).
					RequiredWhen(form.Field(&c.Country).Eq("United States")),
			}
		}),
	)
}

```

When someone changes the country, every address follows. A field of a [related record](sections.md#edit-one-related-record) may read the form around it in the same way.

If the item is inside another item, use the pointer of any form around it. Halogen finds the form that the pointer belongs to.

The form around must have the field, or the panel doesn't start. The same happens if the condition reads the list that holds the item.

## Showing or hiding a field

The `VisibleWhen` method shows a field while its condition holds. The `HiddenWhen` method hides it instead. In this example, the end of the sale is hidden until the sale has a price:

```go title="admin/products.go"

// PricedSaleForm hides the end of a sale without a price.
func PricedSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SalePrice).Prefix("$"),
		form.NewDateTimePicker(&p.SaleEndsAt).HiddenWhen(form.Field(&p.SalePrice).Blank()),
	)
}

```

If you call one of these methods twice on a field, the last call replaces the first. To check several things, [combine the conditions](#combining-conditions) in one call.

:::warning
A condition can't show, hide or disable the field it reads. Two fields can't depend on each other either. In both cases, the panel doesn't start.
:::

### Showing several fields together

You don't need to repeat a condition on each field. Put the fields in a [group](layout.md#grouping-fields) and give the group the condition. A [callout](layout.md#showing-a-callout) and the other layouts take conditions too:

```go title="admin/products.go" preview="An Active product with a Stock of 4 and Featured on, above a Running low warning."

// StockForm asks about an active product and warns when it runs low.
func StockForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSelect(&p.Status).EnumOptions(models.ProductStatuses...),
		form.NewGroup().
			VisibleWhen(form.Field(&p.Status).Eq(models.ProductStatusActive)).
			Schema(
				form.NewTextInput(&p.Stock).MinValue(0),
				form.NewToggle(&p.Featured),
			),
		form.NewCallout("Running low").
			Description("Reorder before the last units are sold.").
			Status(schema.StatusWarning).
			VisibleWhen(form.Field(&p.Stock).LT(10)),
	)
}

```

While the group is hidden, its fields are neither validated nor saved, except those that [keep their value](#keeping-the-value-of-a-hidden-field).

### Combining a page and a condition

You may limit a field to certain pages and give it a condition as well. The field then appears only if both allow it. In this example, the shipping date never appears on the create page:

```go title="admin/orders.go"

// PagesForm leaves the ship date out of the create page.
func PagesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewDateTimePicker(&o.ShippedAt).
			HiddenOn(schema.OperationCreate).
			VisibleWhen(form.Field(&o.Status).Eq(models.OrderStatusShipped)),
	)
}

```

For `HiddenOn` and `VisibleOn`, see the [fields page](fields.md#showing-a-field-on-particular-pages).

### Keeping the value of a hidden field

By default, a hidden field isn't saved, and other conditions read it as empty. The same is true of a disabled field. To validate and save a hidden field anyway, use `DehydratedWhenHidden`:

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

This only applies to a field that a condition hides. If the page or a policy hides the field, or if it's disabled, its value still isn't saved.

## Requiring or disabling a field

You may require a value while a condition holds using `RequiredWhen`. In this example, your team must say why an order was cancelled:

```go title="admin/orders.go" preview="A Cancelled status above a required Notes textarea saying the customer ordered it twice."

// CancelledNotesForm requires a note on a cancelled order.
func CancelledNotesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewTextarea(&o.Notes).
			Rows(3).
			RequiredWhen(form.Field(&o.Status).Eq(models.OrderStatusCancelled)).
			HelperText("Why the order was cancelled."),
	)
}

```

If the condition only compares one field with one value, `RequiredIf` is shorter. You may read about it and similar rules on the [validation](validation.md#validation-rules) page.

If you use both on one field, call `RequiredWhen` first. It replaces the conditions set before it, while the shorter methods add to them.

To keep a value as it is, use `DisabledWhen`. Here the shipping method can't change once the parcel has left:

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

The server ignores a value sent for a disabled field, so the record keeps its own. On the create page, the column uses its default. If the column needs a value and has no default, set it in a [hook](../resources/lifecycle-hooks.md).

A condition follows the values in the form, so someone who may change the status can open the field again. To keep a field from some users, [decide who may change it](fields.md#deciding-who-may-see-or-change-a-field) instead.

### Locking the whole form

You may also call `DisabledWhen` on the form. In this example, nobody can edit an order that was delivered or cancelled:

```go title="admin/orders.go"

// ClosedOrderForm locks the edit page of an order that was delivered or
// cancelled.
func ClosedOrderForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewTextInput(&o.Number).Required(),
	).DisabledWhen(form.Field(&o.Status).IsIn(models.OrderStatusDelivered, models.OrderStatusCancelled))
}

```

This condition reads the saved record, not what someone types, and only on the edit page. While it holds, the page has no Save button and the server refuses an update. To tell your team why, [lock the form from the resource](../resources/editing-records.md#locking-the-form) instead.

## Options that depend on another field

A select may load its options from the value of another field, using `OptionsFunc` as shown on the [select page](select.md#options-that-depend-on-another-field). If the options are records, your function may query them. This one returns the categories under another category:

```go title="admin/categories.go"
import (
	"context"
	"strconv"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// Subcategories returns the categories under the parent, by name.
func Subcategories(ctx context.Context, parents []string) ([]schema.SelectOption, error) {
	categories, err := model.Query[models.Category]().
		WhereEq("parent_id", parents[0]).
		OrderBy("name").
		Get(ctx)
	if err != nil {
		return nil, err
	}
	options := make([]schema.SelectOption, len(categories))
	for i, category := range categories {
		options[i] = schema.SelectOption{Value: strconv.FormatInt(category.ID, 10), Label: category.Name}
	}

	return options, nil
}

```

When the other field changes, Halogen loads the options again and clears a choice that isn't among them. While the other field is empty, your function isn't called and there are no options. When the form is saved, the server checks the choice again.

In an item of a repeater, the options may depend on a field of the [form around it](select.md#depending-on-the-form-around-an-item).

You may depend on several fields. Pass them after the function, which receives their values as strings in the same order.

## Asking the server for a value

A condition can't look something up in your database. For that, pass a function to `AfterStateUpdated`. It runs on the server each time someone changes the field. In this example, choosing a customer fills in the country they live in:

```go title="admin/orders.go" preview="Ethan Carter chosen as the Customer, with United States filled in below as the Shipping country."
import (
	"context"
	"errors"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders fills an order's shipping country from its customer.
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
			return form.New(
				form.NewTextInput(&o.Number).Prefix("#").Required().MaxLength(20),
				form.NewSelect(&o.CustomerID).
					Relationship(&o.Customer, &o.Customer.Name).
					Label("Customer").
					Searchable().
					Required().
					AfterStateUpdated(func(ctx context.Context, state *form.State) error {
						return fillShippingCountry(ctx, state, o)
					}),
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

// fillShippingCountry ships an order to where its customer lives, which the
// team can change for a gift.
func fillShippingCountry(ctx context.Context, state *form.State, o *models.Order) error {
	id, ok := state.Get(&o.CustomerID)
	if !ok {
		return nil
	}
	customer, err := model.Find[models.Customer](ctx, id)
	if _, missing := errors.AsType[*db.NotFoundError](err); missing {
		return nil
	}
	if err != nil {
		return err
	}
	state.Set(&o.ShippingCountry, customer.Country)

	return nil
}

```

Your function receives the form as it is on the screen. Read a field with `Get` and change one with `Set`. Nothing is saved until someone submits the form, and they may still change what you filled in.

A function only runs when someone changes its own field. If your code sets a field that has a function too, that function doesn't run.

Your function can only read the fields that the user may see, and only change those they may edit. It may also fill in a `ReadOnly` field, which shows the value and isn't saved. If someone changes the field again before the answer arrives, Halogen ignores the first answer.

### Choosing when the request is sent

By default, the form sends a request at each change. For a text input, this means one for every character. You may wait until someone stops typing using `LiveDebounced`:

```go title="admin/order_number.go"
import (
	"context"
	"strings"
	"time"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// NumberForm trims the order's number once the user stops typing for half a
// second.
func NumberForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).
			LiveDebounced(500 * time.Millisecond).
			AfterStateUpdated(func(_ context.Context, state *form.State) error {
				if number, ok := state.Get(&o.Number); ok {
					state.Set(&o.Number, strings.TrimSpace(number))
				}

				return nil
			}),
	)
}

```

To send the request when they leave the field, use `LiveOnBlur`, as in the next example.

### Changing how a field appears

Your function may also change other fields on the page. In this example, a parcel that leaves the country has fewer options:

```go title="admin/shipping.go"
import (
	"context"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// ShippingForm offers less for a parcel that leaves the country.
func ShippingForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.ShippingCountry).
			LiveOnBlur().
			AfterStateUpdated(func(_ context.Context, state *form.State) error {
				country, ok := state.Get(&o.ShippingCountry)
				abroad := ok && country != "" && country != "United States"
				methods := []schema.SelectOption{{Value: "standard", Label: "Standard"}}
				if !abroad {
					methods = append(methods,
						schema.SelectOption{Value: "express", Label: "Express"},
						schema.SelectOption{Value: "pickup", Label: "Pickup"},
					)
				}
				state.SetOptions(&o.ShippingMethod, methods...)
				state.SetHidden(&o.DeliverAfter, abroad)
				state.SetDisabled(&o.GiftWrap, abroad)
				state.SetRequired(&o.Notes, abroad)

				return nil
			}),
		form.NewSelect(&o.ShippingMethod).Options(
			form.Option("standard", "Standard"),
			form.Option("express", "Express"),
			form.Option("pickup", "Pickup"),
		),
		form.NewTimePicker(&o.DeliverAfter),
		form.NewToggle(&o.GiftWrap),
		form.NewTextarea(&o.Notes),
	)
}

```

There are four methods for this:

- `SetOptions` replaces the options that a select shows. Pass each one as a `schema.SelectOption`.
- `SetHidden` hides a field.
- `SetDisabled` disables a field.
- `SetRequired` adds the asterisk.

Pass `false` to the last three to undo an earlier call. A field's own conditions still apply, so you can't show a field that `VisibleWhen` hides.

If the create and edit pages should behave differently, call `Operation` to find out which one is open.

:::warning
These four methods only change the page. When the form is saved, Halogen checks the field's own options, rules and conditions. To refuse a value, also give the field a condition or a [rule](validation.md).
:::

### Filling a field in a repeater

Inside a [repeater](repeater.md), your function receives the item that changed. Here each line of an order starts at the price of its product:

```go title="admin/order_items.go"
import (
	"context"
	"errors"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ItemsForm lists an order's lines, each of which starts at its product's
// price.
func ItemsForm(o *models.Order) *form.Form {
	return form.New(
		form.NewHasManyRepeater(&o.Items).Schema(func(i *models.OrderItem) []form.Component {
			return []form.Component{
				form.NewSelect(&i.ProductID).
					Relationship(&i.Product, &i.Product.Name).
					Required().
					AfterStateUpdated(func(ctx context.Context, state *form.State) error {
						return fillUnitPrice(ctx, state, i)
					}),
				form.NewTextInput(&i.Quantity).Required().MinValue(1),
				form.NewTextInput(&i.UnitPrice).Prefix("$").Required(),
			}
		}),
	)
}

// fillUnitPrice starts a line at its product's price, which the team can
// lower for a discount.
func fillUnitPrice(ctx context.Context, state *form.State, i *models.OrderItem) error {
	id, ok := state.Get(&i.ProductID)
	if !ok {
		return nil
	}
	product, err := model.Find[models.Product](ctx, id)
	if _, missing := errors.AsType[*db.NotFoundError](err); missing {
		return nil
	}
	if err != nil {
		return err
	}
	state.Set(&i.UnitPrice, product.Price)

	return nil
}

```

### Adding up a repeater

You may give the repeater itself a function too. It runs when someone changes, adds or removes an item. Read the items with `Items`, and set a field of the form:

```go title="admin/order_total.go" preview="Two items, headphones for 249.00 and earbuds for 129.00, above a read-only Total of 378.00."
import (
	"context"
	"time"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// TotalForm adds up an order's lines while someone fills them in.
func TotalForm(o *models.Order) *form.Form {
	return form.New(
		form.NewHasManyRepeater(&o.Items).
			Schema(func(i *models.OrderItem) []form.Component {
				return []form.Component{
					form.NewSelect(&i.ProductID).
						Relationship(&i.Product, &i.Product.Name).
						Label("Product").
						Required(),
					form.NewTextInput(&i.Quantity).Required().MinValue(1),
					form.NewTextInput(&i.UnitPrice).Prefix("$").Required(),
				}
			}).
			Table(
				form.NewTableColumn("Product"),
				form.NewTableColumn("Quantity"),
				form.NewTableColumn("Unit price"),
			).
			LiveDebounced(500*time.Millisecond).
			AfterStateUpdated(func(_ context.Context, state *form.State) error {
				total := numeric.FromInt(0)
				for _, item := range state.Items(&o.Items) {
					quantity := numeric.FromInt(int64(item.Quantity))
					total = total.Add(item.UnitPrice.Mul(quantity))
				}
				state.Set(&o.Total, total)

				return nil
			}),
		form.NewTextInput(&o.Total).
			Prefix("$").
			Default(numeric.FromInt(0)).
			ReadOnly(),
	)
}

```

You receive a pointer to a `models.OrderItem` for each item. A field that is still empty holds its zero value.

If a field of the item has a function of its own, that one runs first. The total then counts the price that it filled in.

The total isn't saved with the form, since the field is read-only. Add up the stored items in the `AfterCreate` and `AfterSave` [hooks](../resources/lifecycle-hooks.md) and save it there. If the column can't be empty, set it to zero in `MutateBeforeCreate`.

The `Items` method takes the relationship of the repeater. If the items are [saved as JSON](repeater.md), pass the list inside the column, as in `&c.Addresses.V`.

### Filling the items of a repeater

A function may also change the items, using the same `Items` method. It works in a function of the repeater and in one of any other field of the form. In this example, the country of a customer fills the addresses that don't have one yet:

```go title="admin/addresses.go"
import (
	"context"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// AddressesForm gives the customer's country to the addresses without one.
func AddressesForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Country).
			Required().
			LiveOnBlur().
			AfterStateUpdated(func(_ context.Context, state *form.State) error {
				country, _ := state.Get(&c.Country)
				for _, address := range state.Items(&c.Addresses.V) {
					if address.Country == "" {
						state.Set(&address.Country, country)
					}
				}

				return nil
			}),
		form.NewRepeater(&c.Addresses).Schema(func(a *models.Address) []form.Component {
			return []form.Component{
				form.NewTextInput(&a.Label).Required(),
				form.NewTextInput(&a.Street).Required(),
				form.NewTextInput(&a.City).Required(),
				form.NewTextInput(&a.Country).Required(),
			}
		}),
	)
}

```

Pass a pointer into the item to any method of the state, such as `Set` or `SetDisabled`. A plain `address.Country = country` changes nothing on the page.

Only the fields that you set change. Everything else that your team typed stays as it is, even in the same item. If the user can't see or change a field of the items, setting it has no effect.

Setting a field of an item runs neither the function of that field nor the one of the repeater. To replace the whole list of a JSON column, use `Set` with the column.

### Adding and removing the items of a repeater

Sometimes a choice decides which items belong in the list. In this example, choosing a customer starts the order at the products of their last one. The blank lines go first, and an order that has a product already stays as it is:

```go title="admin/last_order.go"
import (
	"context"
	"errors"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// LastOrderForm starts an order at the lines of the customer's last one.
func LastOrderForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).
			Relationship(&o.Customer, &o.Customer.Name).
			Required().
			AfterStateUpdated(func(ctx context.Context, state *form.State) error {
				return repeatLastOrder(ctx, state, o)
			}),
		form.NewHasManyRepeater(&o.Items).Schema(func(i *models.OrderItem) []form.Component {
			return []form.Component{
				form.NewSelect(&i.ProductID).Relationship(&i.Product, &i.Product.Name).Required(),
				form.NewTextInput(&i.Quantity).Required().Default(1),
				form.NewTextInput(&i.UnitPrice).Prefix("$").Required(),
			}
		}),
	)
}

func repeatLastOrder(ctx context.Context, state *form.State, o *models.Order) error {
	customer, _ := state.Get(&o.CustomerID)
	last, err := model.Query[models.Order]().
		With("items").
		WhereEq("customer_id", customer).
		OrderByDesc("placed_at").
		First(ctx)
	if _, missing := errors.AsType[*db.NotFoundError](err); missing {
		return nil
	}
	if err != nil {
		return err
	}

	for _, line := range state.Items(&o.Items) {
		if line.ProductID == 0 {
			state.RemoveItem(line)
		}
	}
	if len(state.Items(&o.Items)) > 0 {
		return nil
	}
	for _, item := range last.Items {
		if line, ok := state.AddItem(&o.Items); ok {
			state.Set(&line.ProductID, item.ProductID)
			state.Set(&line.UnitPrice, item.UnitPrice)
		}
	}

	return nil
}

```

The `AddItem` method puts an item at the end of the list and returns a pointer to it. Its second result is `false` if the list already has its `MaxItems`. To remove an item, pass its pointer to `RemoveItem`.

An item that you add starts at the defaults of its fields, like one that the user adds. That is why each line here has a quantity of 1. The items that stay keep what your team typed in them and any file that is still uploading. The cursor stays where it was, and a screen reader says how many items came and went.

If someone edits the list before the answer arrives, Halogen leaves their list as it is. Nothing is saved until they submit the form. The save then checks the `MinItems` of the repeater and whether the user may create and delete the related records.

You can add and remove items even if the repeater uses `WithoutAdding` or `WithoutDeleting`, which only remove the buttons. A repeater that the user can't change keeps its items.

### Filling a field in an action

Live fields also work in the form of an [action](../actions/modals.md). In this example, choosing UPS starts the tracking number with `1Z`:

```go title="admin/ship_with_carrier.go"
import (
	"context"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// ShipInput is the carrier that takes an order and its tracking number.
type ShipInput struct {
	Carrier        string `json:"carrier"`
	TrackingNumber string `json:"tracking_number"`
}

// ShipWithCarrier hands an open order to a carrier.
type ShipWithCarrier struct{}

// Definition asks for the carrier and the tracking number.
func (ShipWithCarrier) Definition(d *action.Definition[models.Order, ShipInput]) *action.Definition[models.Order, ShipInput] {
	return d.Icon(schema.IconTruck).
		Schema(func(in *ShipInput) []form.Component {
			return []form.Component{
				form.NewSelect(&in.Carrier).
					Options(form.Option("ups", "UPS"), form.Option("fedex", "FedEx"), form.Option("dhl", "DHL")).
					Required().
					AfterStateUpdated(func(_ context.Context, state *form.State) error {
						// UPS numbers start with 1Z, which the team completes from the label.
						if carrier, ok := state.Get(&in.Carrier); ok && carrier == "ups" {
							state.Set(&in.TrackingNumber, "1Z")
						}

						return nil
					}),
				form.NewTextInput(&in.TrackingNumber).Required().MaxLength(40),
			}
		})
}

// Authorize lets the team ship an open order.
func (ShipWithCarrier) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

// Handle marks the order shipped.
func (ShipWithCarrier) Handle(ctx context.Context, order *models.Order, _ *models.User, _ ShipInput) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"status": models.OrderStatusShipped, "shipped_at": date.Now(ctx).UTC()}); err != nil {
		return nil, err
	}

	return action.Success("Order #" + order.Number + " shipped."), nil
}

```

### Testing a live field

You may test the function without a browser. Set a value and check what the form fills in:

```go title="tests/orders_test.go"

// withLiveCustomer serves the page's orders, whose customer fills the
// shipping country, in place of the shop's own. A test of the app's own panel
// leaves it out of tests.New.
func withLiveCustomer(_ testing.TB, options *laravel.Options) {
	panel := halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		DatabaseNotifications(shop.Notifications).
		Resources(admin.Orders(), shop.Customers())
	options.Packages[len(options.Packages)-1] = panel
}

func TestTheCustomerFillsTheCountry(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withLiveCustomer))
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)

	halogentest.ResourceAt("/admin/orders").
		FormState(map[string]any{"number": "10264"}).
		Set("customer_id", customer.ID).
		Send(t, client.ActingAs(&staff).Client).
		AssertSet("shipping_country", customer.Country)
}

```

## Changing a value before or after the form

Sometimes the column should hold something else than what someone typed. For example, you may save an email address in lowercase or a weight in grams.

A few common changes have a method of their own. Halogen [trims text](text-input.md#cleaning-text-before-validation) by default, and a text input may also remove characters or [follow another field](text-input.md#filling-one-field-from-another). For anything else, use one of these methods.

### Before validation

Use `DehydrateStateFunc` when the rules should check the changed value. This example puts the email address in lowercase before it checks whether another customer uses it:

```go title="admin/customers.go"

// EmailForm lowercases an address before the unique rule checks it.
func EmailForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Email).
			Email().
			Required().
			Unique().
			DehydrateStateFunc(func(email any) any {
				if text, ok := email.(string); ok {
					return strings.ToLower(text)
				}

				return email
			}),
	)
}

```

The value isn't validated yet when your function receives it as `any`, so return anything you don't recognize as it is. This method isn't available on a field that holds a list or a relationship.

### After validation

Use `MutateDehydratedStateFunc` to change a valid value just before it's saved. Your function receives the type of the column. Here a name keeps one space between its words:

```go title="admin/customers.go"

// NameForm writes a name with single spaces between its words.
func NameForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Name).
			Required().
			MaxLength(255).
			MutateDehydratedStateFunc(func(name string) string {
				return strings.Join(strings.Fields(name), " ")
			}),
	)
}

```

### When the form opens

Use `AfterStateHydrated` to change the saved value before the page shows it. Your function also receives the type of the column. It runs on the default of a create form too:

```go title="admin/products.go" preview="A SKU input displaying AUD-1001 in capitals."
form.NewTextInput(&p.SKU).Label("SKU").AfterStateHydrated(strings.ToUpper),
```

This function and the one of `MutateDehydratedStateFunc` must take and return the type of the column, or the panel doesn't start.

### Showing another unit

If the form shows a value in another unit, convert it both ways. The `FormatStateFunc` method converts the saved value for the page, and `DehydrateStateFunc` converts it back. This form shows kilograms and saves grams:

```go title="admin/parcel.go"
import "halogenhq.dev/halogen/form"

// ParcelInput is a parcel that an action's modal weighs, in grams.
type ParcelInput struct {
	Weight float64 `json:"weight"`
}

// ParcelWeight shows the parcel's weight in kilograms and turns what the
// user types back into grams before its rules check it.
func ParcelWeight(in *ParcelInput) *form.TextInput {
	return form.NewTextInput(&in.Weight).
		Suffix("kg").
		FormatStateFunc(func(grams any) any {
			if grams, ok := grams.(float64); ok {
				return grams / 1000
			}
			return grams
		}).
		DehydrateStateFunc(func(kg any) any {
			if kg, ok := kg.(float64); ok {
				return kg * 1000
			}
			return kg
		})
}

```

If a field also uses `AfterStateHydrated`, that function runs first. You may call each of these methods more than once, and the functions run in order.

## Available methods

These methods build a condition:

| Option | Method | Does |
|---|---|---|
| Field | `form.Field` | Start a condition with a field. |
| Form around an item | `form.Field` | Start a condition in an item with a field of the form around it. |
| Value | `Eq`, `IsIn`, `IsTrue` | Match a value, one of a list or a switch that is on. |
| Presence | `Filled`, `Blank` | Check that there is a value, or none. |
| Comparison | `GT`, `GTE`, `LT`, `LTE` | Compare with a value. |
| Two fields | `GTField`, `GTEField`, `LTField`, `LTEField` | Compare with another field. |
| Text | `StartsWith`, `Contains` | Find a text at the start or anywhere. |
| List | `CountGt` | Check that a list has more items than a number. |
| Logic | `And`, `Or`, `Not` | Combine conditions or turn one around. |

These methods use a condition or change a value:

| Option | Method | Does |
|---|---|---|
| Visibility | `VisibleWhen`, `HiddenWhen` | Show or hide a field or a layout. |
| Hidden value | `DehydratedWhenHidden` | Save a field that a condition hides. |
| Required | `RequiredWhen` | Require a value. |
| Disabled | `DisabledWhen` | Disable a field or the whole form. |
| Before validation | `DehydrateStateFunc` | Change what the rules check. |
| After validation | `MutateDehydratedStateFunc` | Change what is saved. |
| On opening | `AfterStateHydrated` | Change the saved value first. |
| Display | `FormatStateFunc` | Convert the saved value for the page. |

These methods belong to a live field and the form its function receives:

| Option | Method | Does |
|---|---|---|
| Function | `AfterStateUpdated` | Run on the server when the field changes. |
| Timing | `Live`, `LiveOnBlur`, `LiveDebounced` | Send at each change, on leaving or after a pause. |
| Values | `Get`, `Set` | Read or change a field. |
| Items | `Items` | Read or change the items of a repeater. |
| Number of items | `AddItem`, `RemoveItem` | Add or remove items. |
| Appearance | `SetOptions`, `SetHidden`, `SetDisabled`, `SetRequired` | Change a field on the page. |
| Page | `Operation` | Tell the create page from the edit page. |
