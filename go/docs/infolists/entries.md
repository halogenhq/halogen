# Entries

Label an entry, link it, decide who sees it and arrange it beside the others.

## Introduction

An entry shows one value of a record under a label. Here, two [text entries](text-entry.md) show a product's name and price:

```go title="admin/products.go" preview="The name Aria Wireless Headphones beside a price of $249.00."
import (
	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// ProductInfolist shows a product's name and price.
func ProductInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name),
		entries.NewTextEntry(&p.Price).Money("USD"),
	)
}

```

The methods on this page work on every kind of entry, such as an [icon](icon-entry.md), an [image](image-entry.md) or a [repeatable entry](repeatable-entry.md).

If no built-in entry fits your value, you may draw it with a [component of your own](../customization/custom-components.md).

## Changing the label

By default, Halogen makes the label from the column's name. For example, `created_at` becomes "Created at". You may write your own using `Label`:

```go title="admin/products.go" preview="An entry labelled SKU showing AUD-1001."
entries.NewTextEntry(&p.SKU).Label("SKU"),
```

You may also pass a key from your [language files](../panels/languages.md) to translate the label.

If the value speaks for itself, you may hide the label using `HiddenLabel`. A screen reader still announces it:

```go title="admin/products.go" preview="Aria Wireless Headphones with no label above it."
entries.NewTextEntry(&p.Name).HiddenLabel(),
```

### Placing the label beside the value

By default, the label sits above the value. You may put both on one line using `InlineLabel`:

```go title="admin/products.go" preview="Price and Stock side by side, with $249.00 and 25 on the same line as their labels."

// InlineLabelsInfolist puts the labels beside the price and the stock.
func InlineLabelsInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Price).Money("USD").InlineLabel(),
		entries.NewTextEntry(&p.Stock).Numeric(0).InlineLabel(),
	)
}

```

Inline labels all have the same width, so the values line up. On a narrow page, the label moves back above.

## Explaining a value

By default, an empty value shows a dash. If the gap means something, you may say so using `Placeholder`. Here, the order is still waiting to ship:

```go title="admin/orders.go" preview="Shipped at showing Not shipped yet in muted text."
import (
	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// ShipmentInfolist shows when an order shipped, or that it hasn't yet.
func ShipmentInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&o.ShippedAt).
			DateTime().
			Placeholder("Not shipped yet"),
	)
}

```

To add a line of help below the value, use `HelperText`:

```go title="admin/products.go" preview="A stock of 25 with Reordered below 10 units underneath."
entries.NewTextEntry(&p.Stock).
	Numeric(0).
	HelperText("Reordered below 10 units."),
```

If only some people need the explanation, use `Tooltip`. The text appears when someone hovers over the value or focuses it:

```go title="admin/products.go"
entries.NewTextEntry(&p.Stock).
	Numeric(0).
	Tooltip("Units on the warehouse's shelf"),
```

## Linking a value

You may turn a value into a link using `URLFunc`. Your function receives the record and returns the address:

```go title="admin/customers.go" preview="An email address, ethan.carter@example.com, shown as a link."
entries.NewTextEntry(&c.Email).
	URLFunc(func(_ context.Context, c *models.Customer) (string, error) { return "mailto:" + c.Email, nil }),
```

If a record has nowhere to link to, return an empty string.

The address may be a path in your application or start with `https`, `http`, `mailto` or `tel`. With any other scheme, the value appears without a link. A path inside the panel opens without reloading the page.

To open the link in another tab, add `OpenURLInNewTab`:

```go title="admin/products.go"
entries.NewTextEntry(&p.Slug).
	Label("Store page").
	URLFunc(func(_ context.Context, p *models.Product) (string, error) {
		return "https://shop.example.com/products/" + p.Slug, nil
	}).
	OpenURLInNewTab(),
```

## Adding a button beside a value

You may offer a [record action](../actions/index.md) next to the value it changes. Pass the action's type to `SuffixAction`. Here, your team can ship an order right beside its status:

```go title="admin/orders.go" preview="A View page for order 10316 with a truck button beside its amber Pending badge."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// StatusOrders offers Mark as shipped beside the order's status.
func StatusOrders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		RecordActions(action.NewRecordAction(MarkAsShipped{})).
		Infolist(StatusInfolist).
		Form(func(o *models.Order) *form.Form { return form.New(form.NewTextInput(&o.Number).Required()) }).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number))
		})
}

// StatusInfolist shows the status as a badge with the action beside it.
func StatusInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&o.Status).
			Badge().
			EnumLabels(models.OrderStatuses...).
			EnumColors(models.OrderStatuses...).
			SuffixAction[MarkAsShipped](),
	)
}

```

An action with an icon appears as an icon button, and one without appears as a link. It follows the same rules as an action at the top of the page. For example, if the action hides itself on this record, the button disappears.

:::warning
Add the action to the resource's `RecordActions` or `ViewHeaderActions` as well. If you leave it out, the panel fails to start and names the action.
:::

If the button should open a page, create it with `action.NewURLAction` and pass it to `SuffixURLAction`:

```go title="admin/products.go" preview="A View page with a button that opens another page beside the name Aria Wireless Headphones."
entries.NewTextEntry(&p.Name).
	SuffixURLAction(action.NewURLAction[models.Product]("Preview").
		Icon(schema.IconExternalLink).
		URLFunc(func(_ context.Context, p *models.Product) (string, error) {
			return "https://shop.example.com/products/" + p.Slug + "?preview=1", nil
		}).
		OpenURLInNewTab()),
```

### Adding a button to a section

If an action concerns several entries, you may put it beside the heading of their [section](../forms/sections.md) using `HeaderActions`:

```go title="admin/orders.go" preview="A Shipping section with a Mark as shipped button beside its heading, above Not shipped yet beside Ships to France."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// ShippingOrders offers Mark as shipped in the order's Shipping section.
func ShippingOrders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		RecordActions(action.NewRecordAction(MarkAsShipped{})).
		Infolist(func(o *models.Order) *entries.Infolist {
			return entries.New(
				form.NewSection("Shipping").
					HeaderActions(entries.HeaderAction[MarkAsShipped]()).
					Schema(
						entries.NewTextEntry(&o.ShippedAt).
							DateTime().
							Placeholder("Not shipped yet"),
						entries.NewTextEntry(&o.ShippingCountry).Label("Ships to"),
					),
			)
		}).
		Form(func(o *models.Order) *form.Form { return form.New(form.NewTextInput(&o.Number).Required()) }).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number))
		})
}

```

`entries.HeaderAction` takes one of the resource's record actions. To open a page from the heading, use `entries.HeaderURLAction`:

```go title="admin/orders.go" preview="A Customer section with an Open customer button beside its heading, above Ships to France."
form.NewSection("Customer").
	HeaderActions(entries.HeaderURLAction(
		action.NewURLAction[models.Order]("Open customer").
			URLFunc(func(_ context.Context, o *models.Order) (string, error) {
				return fmt.Sprintf("/admin/customers/%d/edit", o.CustomerID), nil
			}),
	)).
	Schema(entries.NewTextEntry(&o.ShippingCountry).Label("Ships to")),
```

## Arranging entries in columns

By default, an infolist has up to four columns, as many as keep `14rem` each: one on a phone, two from `28rem`, three from `42rem` and four from `56rem`. A short value, such as a text, an icon, an image or a progress bar, takes one column.

These take the full row, because they may be long:

- [rich text, a list or clamped text](text-entry.md)
- [code and key-value pairs](code-and-key-value-entries.md)
- [repeated records](repeatable-entry.md)
- a [section](../forms/sections.md)

You may set the number of columns using `Columns`. Here, three short values share a row:

```go title="admin/products.go" preview="Name, SKU and Stock side by side in three columns."

// ThreeColumnsInfolist fits the name, the stock code and the stock in three
// columns where the page is wide enough.
func ThreeColumnsInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name),
		entries.NewTextEntry(&p.SKU).Label("SKU"),
		entries.NewTextEntry(&p.Stock).Numeric(0),
	).Columns(3)
}

```

To let an entry take several columns, use `ColumnSpan`. In this example, the name takes two and leaves one for the price:

```go title="admin/products.go" preview="Aria Wireless Headphones across two columns with its price in the third."

// NameBesidePriceInfolist gives the name two of three columns and the price
// the third.
func NameBesidePriceInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name).ColumnSpan(2),
		entries.NewTextEntry(&p.Price).Money("USD").ColumnSpan(1),
	).Columns(3)
}

```

Inside a [grid, a group or a fieldset](../forms/layout.md), every entry takes one column by default. You may give it the whole row using `ColumnSpanFull`:

```go title="admin/orders.go" preview="Number and Total side by side above Notes across the full width."

// FullWidthNotesInfolist gives the notes a row below the number and the total.
func FullWidthNotesInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		form.NewGrid().Schema(
			entries.NewTextEntry(&o.Number),
			entries.NewTextEntry(&o.Total).Money("USD"),
			entries.NewTextEntry(&o.Notes).ColumnSpanFull(),
		),
	)
}

```

### Changing the layout with the width

You may choose different numbers for narrow and wide containers. Use `ResponsiveColumns` and `ResponsiveColumnSpan`. Here, the entries stack until the container is 32rem wide:

```go title="admin/products.go" preview="The name across two columns beside the price, and one above the other in a narrow container."

// ResponsiveInfolist puts the name beside the price once the container is 32rem wide.
func ResponsiveInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name).ResponsiveColumnSpan(
			schema.NewResponsive(schema.NewColumnSpan(1)).From(schema.ContainerSizeLG, schema.NewColumnSpan(2)),
		),
		entries.NewTextEntry(&p.Price).Money("USD").ColumnSpan(1),
	).ResponsiveColumns(schema.NewResponsive(1).From(schema.ContainerSizeLG, 3))
}

```

### Choosing a starting column and order

You may leave a gap before an entry using `ColumnStart`, which counts the columns from one. This example leaves the first column empty:

```go title="admin/products.go" preview="Name in the second column and SKU in the third, with a gap before them."

// NameInSecondColumnInfolist leaves the first of three columns free, and
// starts the name in the second.
func NameInSecondColumnInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name).ColumnSpan(1).ColumnStart(schema.NewResponsive(2)),
		entries.NewTextEntry(&p.SKU).Label("SKU").ColumnSpan(1),
	).Columns(3)
}

```

To move an entry on screen without moving its code, use `ColumnOrder`. Negative numbers come before the entries without an order, and positive numbers come after them:

```go title="admin/products.go" preview="Name appears before SKU, which the code lists first."

// NameFirstInfolist shows the name before the stock code, which it declares
// first.
func NameFirstInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.SKU).Label("SKU").ColumnSpan(1),
		entries.NewTextEntry(&p.Name).
			ColumnSpan(1).
			ColumnOrder(schema.NewResponsive(-1)),
	)
}

```

Both methods take a responsive value too.

### Aligning a value

By default, a value starts at the same edge as its label. You may move it to the center or the end of its column using `Alignment`:

```go title="admin/orders.go" preview="A total of $378.00 at the right edge below its label at the left."
entries.NewTextEntry(&o.Total).Money("USD").Alignment(schema.AlignmentEnd),
```

## Deciding who sees a value

Some values are only for part of your team. For example, only admins may know what the shop pays its supplier. You may write that rule as an [ability](../users/authorization.md) on the product's policy:

```go title="policies/policies.go"

// ViewProductCost lets an admin see what the shop pays for its products.
func ViewProductCost() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

```

Then pass the ability to `VisibleFor`. It must be an ability that takes only the user, without a record:

```go title="admin/products.go"
entries.NewTextEntry(&p.Cost).
	Money("USD").
	VisibleFor(policies.ViewProductCost),
```

The server checks the ability before it sends the page. A user without it receives neither the entry nor its value.

### Checking the record

If the answer depends on the record, use `VisibleFunc`. Here, the entry only appears once the order has shipped:

```go title="admin/orders.go"
entries.NewTextEntry(&o.ShippedAt).
	DateTime().
	VisibleFunc(func(o *models.Order) bool { return o.ShippedAt != nil }),
```

The function runs on the server, so a hidden value never reaches the browser. The [HTTP API](../ai-and-api/http-api.md) leaves the value out of the record too.

:::warning
Tables and exports don't run this function. To keep a value from a user there as well, use `VisibleFor`.
:::

If the user may not list a related resource, Halogen doesn't load its records. Expect a nil or empty relationship in your function.

### Hiding a whole section

You may use both methods on a section or another layout. If either check fails, the server leaves out everything inside. Here, the margin gives away the cost, so one section protects them both:

```go title="admin/products.go" preview="A Purchasing section with a cost of $118.50 and a margin of $130.50."
import (
	"context"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"

	"shop/models"
	"shop/policies"
)

// PurchasingInfolist shows the cost and the margin of a product that has a
// cost, to the admins alone.
func PurchasingInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		form.NewSection("Purchasing").
			VisibleFor(policies.ViewProductCost).
			VisibleFunc(func(p *models.Product) bool { return p.Cost != nil }).
			Schema(
				entries.NewTextEntry(&p.Cost).Money("USD"),
				entries.NewComputedTextEntry("margin", func(_ context.Context, p *models.Product) *numeric.Decimal {
					if p.Cost == nil {
						return nil
					}
					return new(p.Price.Sub(*p.Cost))
				}).Money("USD"),
			),
	)
}

```

## Loading a section later

A long page may hold values that few people read. You may load them only when someone scrolls to their section, using `Lazy`:

```go title="admin/products.go" preview="The name Aria Wireless Headphones above a Search engines section with gray bars in place of its entries."
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// SearchEnginesInfolist sends the product's name with the page, and what
// search engines read of it once its section shows.
func SearchEnginesInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name).ColumnSpanFull(),
		form.NewSection("Search engines").Lazy().Collapsible().Schema(
			entries.NewTextEntry(&p.Keywords).Separator(",").Badge(),
			entries.NewCodeEntry(&p.StructuredData).Language(schema.LanguageJSON),
		),
	)
}

```

While the entries load, the section shows gray bars in their place. If a lazy section holds another one, each loads by itself.

## Using an entry in a form

You may put an entry between the fields of a [form](../forms/index.md). The form shows it, but doesn't validate or save it. Here, your team sees when the order was placed while they edit its number:

```go title="admin/orders.go" preview="An edit page with an order number of 10263 above Placed, Nov 14, 2026, 9:30 AM."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// PlacedOrders shows when an order was placed beside its number, once the
// order exists.
func PlacedOrders() *halogen.Resource[models.Order, models.User] {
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
				form.NewTextInput(&o.Number).Prefix("#").Required(),
				entries.NewTextEntry(&o.PlacedAt).
					Label("Placed").
					DateTime().
					HiddenOn(schema.OperationCreate),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number))
		})
}

```

The create page has no record to read, so an entry shows its placeholder there. That's why the example leaves the entry out of that page using `HiddenOn`.

If it's shorter to say where the entry belongs, use `VisibleOn`:

```go title="admin/orders.go"
entries.NewTextEntry(&o.ShippedAt).
	DateTime().
	Placeholder("Not shipped yet").
	VisibleOn(schema.OperationEdit),
```

You may pass several pages to either method.

If you calculate the value, give the entry a name that no field of the form uses.

A form only takes an entry that shows the record's own value:

- a [text entry](text-entry.md) with a stored or calculated value, or with the value of a [plugin](text-entry.md#loading-a-value-from-another-service)
- an [icon entry](icon-entry.md), a [color or progress entry](color-and-progress-entries.md) or a [code or key-value entry](code-and-key-value-entries.md) with a stored value

Images, files, sparklines, repeatable entries, related records and loaded values need an infolist. So does an entry with a suffix action, `VisibleFor` or `VisibleFunc`. If a form holds one of these, the panel fails to start.

To hide an entry of a form from some users, call `VisibleFor` on the section around it.

## Available methods

| Option | Method | Does |
|---|---|---|
| Label | `Label`, `HiddenLabel`, `InlineLabel` | Change, hide or move the label. |
| Empty value | `Placeholder` | Say what a missing value means. |
| Help | `HelperText`, `Tooltip` | Explain the value below it or on hover and focus. |
| Alignment | `Alignment` | Place the value at the start, center or end. |
| Link | `URLFunc`, `OpenURLInNewTab` | Link the value and open another tab. |
| Button | `SuffixAction`, `SuffixURLAction` | Offer an action or a page after the value. |
| Section buttons | `HeaderActions`, `HeaderAction`, `HeaderURLAction` | Put buttons beside a section's heading. |
| Columns | `Columns`, `ResponsiveColumns` | Set the number of columns. |
| Width | `ColumnSpan`, `ResponsiveColumnSpan`, `ColumnSpanFull` | Take several columns or the full row. |
| Position | `ColumnStart`, `ColumnOrder` | Set a starting column or the order on screen. |
| Access | `VisibleFor` | Require an ability to receive the value. |
| Record | `VisibleFunc` | Check the record before sending the value. |
| Pages | `HiddenOn`, `VisibleOn` | Leave the entry out of a form's page or keep it to one. |
| Loading | `Lazy` on a section | Load the values when the section comes into view. |
