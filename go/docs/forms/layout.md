# Layout

Arrange fields in columns, put a sidebar beside them and add notes between them.

## Introduction

By default, each field of a form takes a full row. To put fields side by side, place them in a `Grid`:

```go title="admin/customers.go" preview="Name across the full row, with Email and Phone side by side below it."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers puts a customer's fields on a grid.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required(),
				form.NewGrid().Schema(
					form.NewTextInput(&c.Email).Email().Required(),
					form.NewTextInput(&c.Phone).Tel(),
				),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name),
			)
		})
}

```

A grid is a layout. It changes where fields appear, and never what is saved. You add its fields with `Schema`, and you may place one layout inside another.

This page covers grids, rows and the notes you may add between fields. For fields under a heading, in tabs or in steps, see [sections, tabs and wizards](sections.md). An [infolist](../infolists/entries.md) uses the same layouts.

## Choosing the number of columns

By default, a grid has two columns. You may choose another number using `Columns`. The form has this method too, but its fields still take the full row until you give them a [column span](fields.md#arranging-fields-in-columns):

```go title="admin/orders.go" preview="Number and Total side by side, Shipping country below them, and a Notes textarea across the full row."

// ThreeColumns builds the order form.
func ThreeColumns(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).Prefix("#").Required().ColumnSpan(1),
		form.NewTextInput(&o.Total).Prefix("$").Required().ColumnSpan(1),
		form.NewTextInput(&o.ShippingCountry).Required().ColumnSpan(1),
		form.NewTextarea(&o.Notes).Rows(3).ColumnSpanFull(),
	).Columns(3)
}

```

The number is a maximum. If the form is too narrow for three columns, it shows two, and one on a phone.

### Adapting to the available width

You may choose the number of columns for each width yourself. Start with the narrowest form, then add a `schema.ContainerSize` from which the number changes. Pass the result to `ResponsiveColumns`:

```go title="admin/customers.go" preview="Name, Email, Phone and Country side by side in one row of four columns."

// ResponsiveContact builds the customer form.
func ResponsiveContact(c *models.Customer) *form.Form {
	return form.New(
		form.NewGrid().ResponsiveColumns(schema.NewResponsive(1).
			From(schema.ContainerSizeSM, 2).From(schema.ContainerSizeXL, 4)).
			Schema(
				form.NewTextInput(&c.Name).Required(),
				form.NewTextInput(&c.Email).Email().Required(),
				form.NewTextInput(&c.Phone).Tel(),
				form.NewTextInput(&c.Country).Required(),
			),
	)
}

```

This form has one column at first, two from 24rem and four from 36rem. The width is that of the space around the grid, not of the window, so a form in a narrow modal has fewer columns than on a full page.

These are the sizes:

| Size | Width | Size | Width |
|---|---|---|---|
| `xs` | 20rem | `3xl` | 48rem |
| `sm` | 24rem | `4xl` | 56rem |
| `md` | 28rem | `5xl` | 64rem |
| `lg` | 32rem | `6xl` | 72rem |
| `xl` | 36rem | `7xl` | 80rem |
| `2xl` | 42rem | | |

In code, they are constants such as `schema.ContainerSizeSM` and `schema.ContainerSize3XL`.

### Placing a layout in a grid

A layout may take several columns of the grid around it, as a field does. The `ColumnSpan`, `ColumnSpanFull`, `ColumnStart` and `ColumnOrder` methods work as they do [on a field](fields.md#arranging-fields-in-columns). For a span that changes with the width, use `ResponsiveColumnSpan`.

## Putting a sidebar beside the form

A `Flex` puts its children in one row. In this example, a small section with the status sits beside the details:

```go title="admin/products.go" preview="A Details section with the name and price beside a Status section with Featured on."

// SidebarForm keeps the status beside the details.
func SidebarForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFlex().From(schema.ContainerSizeMD).Schema(
			form.NewSection("Details").Schema(
				form.NewTextInput(&p.Name).Required(),
				form.NewTextInput(&p.Price).Prefix("$").Required(),
			),
			form.NewSection("Status").WithoutGrow().Schema(form.NewToggle(&p.Featured)),
		),
	)
}

```

The `From` method sets the width from which the children share a row. Below it, they are stacked. If you leave it out, they stay side by side on every screen.

By default, the children share the row equally. The `WithoutGrow` method keeps a section or a group at 20rem, and the others take the rest. On a full page, `3xl` is a good width for a form with a sidebar.

## Grouping fields

A `Group` keeps fields together without drawing anything around them. You may use it to stack several sections on one side of a `Flex`, or to give several fields [one condition](conditional-fields.md#showing-several-fields-together).

A group has one column, and you may give it more using `Columns`. Its fields may also belong to a [related record](sections.md#edit-one-related-record), such as the customer of an order.

## Joining inputs under one label

Some values read as one, such as a region and its country. A `FusedGroup` joins their inputs into one box with a single label:

```go title="admin/customers.go" preview="California and United States joined in one box under the label Region and country."

// LocationForm writes the region and the country in one control.
func LocationForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewFusedGroup("Region and country").Columns(3).Schema(
			form.NewTextInput(&c.Region),
			form.NewTextInput(&c.Country).Required().ColumnSpan(2),
		),
	)
}

```

Each input takes an equal part of the box. To make one wider, set the number of parts using `Columns`, then give the input a `ColumnSpan`.

Each field keeps its own rules, and any errors appear together below the box. Screen readers still read each field's own label. If the box is too narrow, the inputs are stacked.

## Placing labels beside the inputs

By default, a label sits above its input. The `InlineLabel` method moves every label of a layout beside its input:

```go title="admin/customers.go" preview="A Contact section with the Email and Phone labels to the left of their inputs."

// Contact builds the customer form.
func Contact(c *models.Customer) *form.Form {
	return form.New(
		form.NewSection("Contact").InlineLabel().Schema(
			form.NewTextInput(&c.Email).Email().Required(),
			form.NewTextInput(&c.Phone).Tel(),
		),
	)
}

```

You may call it on a grid, a group, a section, a fieldset or tabs. On a narrow screen, the labels move back above. To move one label only, call it [on the field](fields.md#placing-the-label-beside-the-input).

## Choosing the width of the form

By default, a form is up to 48rem wide. It takes the whole page in two cases: when its sections sit side by side, and when a section has its heading beside its fields. A section that holds only repeaters, builders or editors takes the whole page too.

If your form only has a few short fields, you may make it narrower using `MaxWidth`:

```go title="admin/customers.go"

// NarrowForm builds the customer form.
func NarrowForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Name).Required(),
		form.NewTextInput(&c.Email).Email().Required(),
	).MaxWidth(schema.Width4XL)
}

```

To always fill the page, pass `schema.WidthFull`.

## Listing the sections of a long form

If a form has many [sections](sections.md), you may show links to them above the form using `TableOfContents`:

```go title="admin/products.go" preview="Links to Details and Inventory above the two sections of a product form."

// Contents builds the product form.
func Contents(p *models.Product) *form.Form {
	return form.New(
		form.NewSection("Details").Schema(form.NewTextInput(&p.Name).Required()),
		form.NewSection("Inventory").Schema(form.NewTextInput(&p.SKU).Label("SKU").Required()),
	).TableOfContents()
}

```

The links stay at the top as someone scrolls, and the current section is highlighted. If the sections sit side by side in a `Flex`, the links are hidden.

## Showing or hiding a layout

You may hide a layout on a page using `HiddenOn`, and show it only to some users using `VisibleFor`. In this example, the cost and the sale price aren't on the create page. On the edit page, only users who may see the cost see them:

```go title="admin/products.go"

// CostForm shows the prices to those who may see them, after creating.
func CostForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		form.NewGroup().
			HiddenOn(schema.OperationCreate).
			VisibleFor(policies.ViewProductCost).
			Schema(
				form.NewTextInput(&p.Cost).Prefix("$"),
				form.NewTextInput(&p.SalePrice).Prefix("$"),
			),
	)
}

```

Hidden fields are neither validated nor saved, even if a request sends a value for them. If a column needs a value, keep its field on the create page.

To show a layout depending on the values in the form, give it a [condition](conditional-fields.md#showing-several-fields-together) using `VisibleWhen` or `HiddenWhen`.

An [infolist](../infolists/entries.md) takes the same conditions, and there they read the record. You may also decide in your own code, using `VisibleFunc`. A form can't use this method. If it does, the panel doesn't start.

## Showing a callout

You may need to tell your team something before they save. A callout shows a note between the fields, and its `Status` sets the color and the icon:

```go title="admin/orders.go" preview="An amber callout headed Check the shipping address, with a line about confirming the ZIP code."

// AddressWarningForm warns about the address before a label is bought.
func AddressWarningForm(o *models.Order) *form.Form {
	return form.New(
		form.NewCallout("Check the shipping address").
			Description("Confirm the ZIP code before buying a label.").
			Status(schema.StatusWarning),
	)
}

```

The `Description` is optional. Without a status, a callout is gray and has no icon. Screen readers announce the status too.

To show a callout only when it matters, give it a [condition](conditional-fields.md#comparing-numbers-and-dates).

You may also place a callout, or any other content on this page, between the entries of an infolist, but without form actions.

### Changing the icon and color

If no status fits, you may choose an icon and a color of your own using `Icon` and `Color`:

```go title="admin/orders.go" preview="A green Gift order callout with a gift icon."

// GiftForm draws the notice green, with a gift.
func GiftForm(o *models.Order) *form.Form {
	return form.New(
		form.NewCallout("Gift order").Icon(schema.IconGift).Color(schema.ColorSuccess),
	)
}

```

If you also set a status, your icon and color replace the ones it gives.

### Adding an action to a callout

A callout may hold the [form actions](form-actions.md) that help with its message. Place them below the text using `FooterActions`. This one copies the number from the field below:

```go title="admin/orders.go" preview="A Gift order callout with a Copy number button below its heading, above the Number input."

// CopyBelowForm puts a button that copies the order's number below the
// notice.
func CopyBelowForm(o *models.Order) *form.Form {
	return form.New(
		form.NewCallout("Gift order").FooterActions(action.NewCopyClientAction("Copy number", &o.Number)),
		form.NewTextInput(&o.Number).Required(),
	)
}

```

To place them at the end of the heading's row instead, use `ControlActions`:

```go title="admin/orders.go" preview="A Gift order callout with a Copy number button at the end of its heading row, above the Number input."

// CopyBesideForm puts the same button at the end of the heading's row.
func CopyBesideForm(o *models.Order) *form.Form {
	return form.New(
		form.NewCallout("Gift order").ControlActions(action.NewCopyClientAction("Copy number", &o.Number)),
		form.NewTextInput(&o.Number).Required(),
	)
}

```

## Explaining an empty list

If a list starts empty, you may say what belongs in it using an `EmptyState`. In this example, a condition hides it once the customer has an address:

```go title="admin/customers.go" preview="An empty Addresses repeater above a No address yet panel with a map pin."
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// AddressesForm lists the addresses a customer ships to, and explains what
// to add while the list is empty.
func AddressesForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).Schema(func(a *models.Address) []form.Component {
			return []form.Component{
				form.NewTextInput(&a.Label).Required(),
				form.NewTextInput(&a.Street).Required(),
				form.NewTextInput(&a.City).Required(),
				form.NewTextInput(&a.Country).Required(),
			}
		}),
		form.NewEmptyState("No address yet").
			Description("Add the address the customer ships to.").
			Icon(schema.IconMapPin).
			VisibleWhen(form.Field(&c.Addresses).Blank()),
	)
}

```

The `Description` and `Icon` are optional.

## Adding text

For a short note between two fields, use `form.NewText`. It's muted unless you set a `Color`:

```go title="admin/orders.go" preview="A line of blue text saying where refunds go."

// RefundPolicyForm points out where a refund goes.
func RefundPolicyForm(o *models.Order) *form.Form {
	return form.New(
		form.NewText("Refunds go back to the card the customer paid with.").Color(schema.ColorInfo),
	)
}

```

For several points, use `form.NewUnorderedList`:

```go title="admin/orders.go" preview="A bulleted list of two packing steps."
form.NewUnorderedList(
	"Check every item against the packing slip.",
	"Seal the parcel and print the label.",
),
```

If the note is about one field, prefer its [helper text](fields.md#helping-your-team-fill-in-a-field).

## Adding an icon or an image

You may place an icon using `form.NewIcon`. If it means something, say what with a `Label`. The label appears when someone points at the icon, and screen readers read it:

```go title="admin/orders.go" preview="An amber lock icon."

// DeletionForm marks who deletes an order.
func DeletionForm(o *models.Order) *form.Form {
	return form.New(
		form.NewIcon(schema.IconLock).Label("Only an admin deletes an order").Color(schema.ColorWarning),
	)
}

```

Without a label, screen readers skip the icon.

For an image, pass its URL and a text that describes it to `form.NewImage`. If the image only decorates the page, use `form.NewDecorativeImage` instead:

```go title="admin/products.go"

// SizeChartForm shows the sizes beside a product.
func SizeChartForm(p *models.Product) *form.Form {
	return form.New(
		form.NewImage("/images/size-chart.png", "The sizes in centimeters").Width(480),
		form.NewDecorativeImage("/images/divider.svg").Width(480).Height(24),
	)
}

```

By default, an image fills its column. The `Width` and `Height` methods set its size in pixels. If you only set the width, the height follows. If you only set the height, the image still fills its column and may look stretched, so set both.

## Available methods

These methods arrange fields. The form, a grid, a group and a fused group have most of them:

| Option | Method | Does |
|---|---|---|
| Fields | `form.New`, `Schema` | Add fields to the form or to a layout. |
| Grid | `NewGrid` | Place fields in columns. |
| Row | `NewFlex`, `From` | Place children side by side, from a width. |
| Group | `NewGroup` | Keep fields together without a border. |
| Joined inputs | `NewFusedGroup` | Join inputs under one label. |
| Columns | `Columns`, `ResponsiveColumns` | Set the number of columns, or one for each width. |
| Fixed width | `WithoutGrow` | Keep a section or group narrow in a row. |
| Labels | `InlineLabel` | Place labels beside the inputs. |
| Form width | `MaxWidth` | Set the width of the form. |
| Links | `TableOfContents` | List the sections above the form. |
| Position | `ColumnSpan`, `ResponsiveColumnSpan`, `ColumnSpanFull`, `ColumnStart`, `ColumnOrder` | Place a layout in the grid around it. |
| Pages | `HiddenOn` | Hide a layout on a page. |
| Condition | `VisibleWhen`, `HiddenWhen` | Show or hide a layout from the form's values, or an infolist's record. |
| Access | `VisibleFor` | Show a layout to those with an ability. |
| Record | `VisibleFunc` | Decide from the record, in an infolist. |

These add something to read between the fields:

| Option | Method | Does |
|---|---|---|
| Callout | `NewCallout`, `Description` | Show a note. |
| Callout's look | `Status`, `Icon`, `Color` | Set its color and icon. |
| Callout's actions | `FooterActions`, `ControlActions` | Add actions below or beside the heading. |
| Empty list | `NewEmptyState`, `Description`, `Icon` | Explain what is missing. |
| Text | `NewText`, `Color` | Show a line of text. |
| List | `NewUnorderedList` | Show several points. |
| Icon | `NewIcon`, `Label`, `Color` | Show an icon and what it means. |
| Image | `NewImage`, `NewDecorativeImage` | Show an image. |
| Image size | `Width`, `Height` | Set its size in pixels. |
