# Editable Columns

Let your team change a value in the list with a toggle, checkbox, select or text input.

## Introduction

Your team counts the stock and wants to type the numbers straight into the list. An editable column puts a control in each row, so nobody has to open the edit page:

```go title="admin/products.go" preview="Products with a stock input, a status select and a Featured toggle in each row."
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// ProductForm sets the rules for catalog edits.
func ProductForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		form.NewTextInput(&p.Stock).MinValue(0).Suffix("units"),
		form.NewSelect(&p.Status).EnumOptions(models.ProductStatuses...).Required(),
		form.NewToggle(&p.Featured),
	)
}

// ProductsTable lets admins update stock and decide what appears in the store.
func ProductsTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name).Searchable(),
		table.NewTextInputColumn(&p.Stock).Suffix("units").Width("8rem"),
		table.NewSelectColumn(&p.Status).EnumOptions(models.ProductStatuses...),
		table.NewToggleColumn(&p.Featured).OnIcon(schema.IconStar).OnColor(schema.ColorWarning),
	)
}

```

There are four editable columns: a [toggle](#toggle-column), a [checkbox](#checkbox-column), a [select](#select-column) and a [text input](#text-input-column). The options on the [columns](columns.md) page work for them too.

## Saving a change

A change in a cell is saved like a change on the edit page. This means that:

- the form must save the same value when it edits a record, or the panel doesn't start
- the field's rules check the value
- the user needs the `Update` ability for the record
- the callbacks that run around a save also run here

If someone else changed the record after the list loaded, Halogen keeps their change. The user sees a message, and the list shows the current value. You may [turn this check off](../resources/editing-records.md#allowing-one-save-to-overwrite-another) for the resource.

### Waiting for the server

By default, a cell shows the change at once. If the value breaks a rule, the old value returns with the error below it. To show the change only after it's saved, use `WithoutOptimistic`:

```go title="admin/products.go"

// SavedStatus waits for the server before displaying a change.
func SavedStatus(p *models.Product) *table.SelectColumn {
	return table.NewSelectColumn(&p.Status).EnumOptions(models.ProductStatuses...).WithoutOptimistic()
}

```

### Disabling a cell

You may turn off the control for some of the records using `DisabledFunc`. Here, the status of an order can't change once the order has shipped:

```go title="admin/orders.go" preview="A shipped order with its status as plain text, above two orders with status selects."

// OrderStatus locks the status once the parcel leaves.
func OrderStatus(o *models.Order) *table.SelectColumn {
	return table.NewSelectColumn(&o.Status).EnumOptions(models.OrderStatuses...).
		DisabledFunc(func(order *models.Order) bool { return order.ShippedAt != nil })
}

```

A select then shows its value as plain text. The other controls stay in place, but the user can't change them. The server checks your function again and answers a refused change with a `403`. It answers the same if the form hides or disables the field for that record.

The same happens if a user may not update a record. In a [read-only table](layout.md#making-a-table-read-only), nobody can change a cell.

### Testing a cell

You may write to a cell from a test. This one checks that staff can't feature a product:

```go title="tests/products_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestStaffCannotFeatureAProduct(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	product := client.Create(factories.Product, func(p *models.Product) { p.Name = "Linen armchair" })
	browser := client.ActingAs(&staff).Client
	page := browser.Get("/admin/products?search=Linen").AssertOK()
	halogentest.ReadList(t, page).AssertCanSeeTableRecords(product.Slug)
	halogentest.UpdateColumn(browser, "/admin/products/"+product.Slug, "featured", true, nil).AssertForbidden()
	stored := client.Find[models.Product](product.ID)
	if stored.Featured {
		t.Fatal("staff changed the home page")
	}
}

```

## Toggles

A toggle column turns a yes or no value on and off. This one decides which products appear on the store's home page:

```go title="admin/products.go" preview="Products with an On the home page column of toggles, the first one switched on."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products lets admins feature a product on the home page.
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
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewToggle(&p.Featured).HelperText("Shown on the store's home page."),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Searchable(),
				table.NewToggleColumn(&p.Featured).Label("On the home page"),
			)
		})
}

```

You may place an icon inside the switch for each state using `OnIcon` and `OffIcon`:

```go title="admin/products.go" preview="A switch that is on with a star, above a switch that is off with a crossed-out eye."

// Featured marks products on the home page with a star.
func Featured(p *models.Product) *table.ToggleColumn {
	return table.NewToggleColumn(&p.Featured).
		OnIcon(schema.IconStar).
		OffIcon(schema.IconEyeOff)
}

```

By default, the switch has your panel's primary color when it's on and is gray when it's off. You may choose other colors using `OnColor` and `OffColor`:

```go title="admin/products.go" preview="A green switch that is on, above a red switch that is off."

// FeaturedColors shows products off the home page in red.
func FeaturedColors(p *models.Product) *table.ToggleColumn {
	return table.NewToggleColumn(&p.Featured).
		OnColor(schema.ColorSuccess).
		OffColor(schema.ColorDanger)
}

```

## Checkboxes

A checkbox column does the same job as a toggle. It has no icons or colors of its own:

```go title="admin/products.go" preview="Products with a Featured column of checkboxes, the first one checked."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products puts a checkbox beside each product for its place on the home page.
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
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewCheckbox(&p.Featured),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Searchable(),
				table.NewCheckboxColumn(&p.Featured).Label("Featured"),
			)
		})
}

```

## Selects

A select column changes a value to one of a few choices. If the choices are an enum, pass them using `EnumOptions`:

```go title="admin/orders.go" preview="Orders with a status select in each row, set to Shipped, Processing and Pending."
import (
	"context"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrderForm offers each order status as a button.
func OrderForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).Required().MaxLength(20),
		form.NewToggleButtons(&o.Status).EnumOptions(models.OrderStatuses...),
	)
}

// OrdersTable offers the same choices in the list.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Searchable(),
		table.NewSelectColumn(&o.Status).EnumOptions(models.OrderStatuses...).Width("10rem"),
	)
}

```

If you want your own words, list the choices with the `Options` method:

```go title="admin/orders.go" preview="Three status selects with the words On its way, Packing and Waiting for payment."

// ShippingStages names the stages the warehouse uses.
func ShippingStages(o *models.Order) *table.SelectColumn {
	return table.NewSelectColumn(&o.Status).Options(
		form.Option("pending", "Waiting for payment"),
		form.Option("processing", "Packing"),
		form.Option("shipped", "On its way"),
	)
}

```

List each value once, or the panel doesn't start.

### Showing a color beside the value

You may show a small square of color before the value of each row. Return the color from `ColorFunc`:

```go title="admin/orders.go" preview="Orders with a status select in each row, with a dark square before Shipped, a blue one before Processing and an amber one before Pending."

// ColoredStatus shows each status beside its color.
func ColoredStatus(o *models.Order) *table.SelectColumn {
	return table.NewSelectColumn(&o.Status).EnumOptions(models.OrderStatuses...).
		ColorFunc(func(o *models.Order) schema.Color { return o.Status.Color() })
}

```

Your function receives the record. If it returns `""`, the row has no square. On a card, the square takes the place of the column's label.

If the color comes from a related record, such as the category of a product, load that record in the resource's `Scope`.

### Disabling a choice

An order may have to ship through an action that also records the date. To show a choice that nobody can pick, use `DisabledOptionsFunc`:

```go title="admin/orders.go" preview="An open status select with Shipped grayed out."

// BeforeDispatch reserves shipping for the action that records the dispatch time.
func BeforeDispatch(o *models.Order) *table.SelectColumn {
	return table.NewSelectColumn(&o.Status).EnumOptions(models.OrderStatuses...).
		DisabledOptionsFunc(func(_ context.Context, value string) bool { return value == "shipped" })
}

```

The server refuses the choice too.

Your function runs for each request. You may read the user from its context, so you may disable a choice for some people only.

### Searching the choices

If the list is long, you may add a search box to it using `SearchableOptions`:

```go title="admin/customers.go" preview="An open region select with a search box above a dash, California, New York and Texas."

// StateSearch finds a state by its name.
func StateSearch(c *models.Customer) *table.SelectColumn {
	return table.NewSelectColumn(&c.Region).Options(
		form.Option("California", "California"),
		form.Option("New York", "New York"),
		form.Option("Texas", "Texas"),
	).SearchableOptions()
}

```

### Leaving a value empty

If the value may be empty in your model, the first choice is a dash that clears it. You may replace the dash with a `Placeholder`:

```go title="admin/customers.go" preview="Two region selects, one with California and one with No state."

// State names the empty choice.
func State(c *models.Customer) *table.SelectColumn {
	return table.NewSelectColumn(&c.Region).Options(
		form.Option("California", "California"),
		form.Option("New York", "New York"),
		form.Option("Texas", "Texas"),
	).Placeholder("No state")
}

```

To stop your team from clearing a value once it's set, use `WithoutSelectablePlaceholder`:

```go title="admin/customers.go" preview="An open region select with only California, New York and Texas."

// KnownState keeps the state once the customer has one.
func KnownState(c *models.Customer) *table.SelectColumn {
	return table.NewSelectColumn(&c.Region).Options(
		form.Option("California", "California"),
		form.Option("New York", "New York"),
		form.Option("Texas", "Texas"),
	).WithoutSelectablePlaceholder()
}

```

### Choosing a related record

You may let your team move a product to another category from the list. Start from the product's foreign key. Then pass the relationship to `Relationship`, followed by a pointer to the field that names a category:

```go title="admin/products.go" preview="Two category selects, set to Headphones and Speakers."

// Category offers the store's categories by name.
func Category(p *models.Product) *table.SelectColumn {
	return table.NewSelectColumn(&p.CategoryID).Relationship(&p.Category, &p.Category.Name).
		Label("Category").SearchableOptions()
}

```

The select offers the records that the category resource lists. They load when the select opens, and a search asks the server. For this to work:

- the related resource must be in the same panel
- the user needs its `ViewAny` ability
- the form needs a [relationship select](../forms/relationship-select.md) for the same value

You can't add choices of your own to this select or disable some of them. If only some categories fit, limit them on the form's select with `Scope`. The column still lists the others, but the server refuses them.

## Text inputs

A text input column changes text or a number. It saves when the user presses `Enter` or leaves the input. `Enter` also goes to the same column of the next row, and `Shift+Enter` to the one above. `Escape` brings back the old value:

```go title="admin/products.go" preview="Products with a stock input in each row, followed by the word units."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products counts each product's stock in its row.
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
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Stock).MinValue(0).Suffix("units"),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Searchable(),
				table.NewTextInputColumn(&p.Stock).Suffix("units").Width("8rem"),
			)
		})
}

```

### Choosing the kind of input

For email addresses, use the `Email` method. Phones then show a keyboard with an @ sign:

```go title="admin/customers.go"

// Email edits a customer's address.
func Email(c *models.Customer) *table.TextInputColumn {
	return table.NewTextInputColumn(&c.Email).Email()
}

```

The column doesn't check the address. Add the `Email` rule to the [form's text input](../forms/text-input.md) as well.

You may ask for another keyboard using `InputMode`. The `Placeholder` method shows a hint while the input is empty:

```go title="admin/customers.go" preview="A phone input with +1 415 555 0142, above an empty one that reads No phone."

// Phone edits a customer's number, which not every customer leaves.
func Phone(c *models.Customer) *table.TextInputColumn {
	return table.NewTextInputColumn(&c.Phone).
		InputMode(schema.InputModeTel).
		Placeholder("No phone")
}

```

If your products come in boxes of ten, you may let the arrows of a number input count in tens. Pass the size to `Step`:

```go title="admin/products.go" preview="Two number inputs with 25 and 64."

// StockByTen steps the stock by a box of ten.
func StockByTen(p *models.Product) *table.TextInputColumn {
	return table.NewTextInputColumn(&p.Stock).Step(10)
}

```

### Adding text and icons

You may show a currency or a unit inside the input using `Prefix` and `Suffix`. Halogen doesn't save this text:

```go title="admin/products.go" preview="Two price inputs with 249.00 and 129.00 after a dollar sign."

// Price edits a product's price in dollars.
func Price(p *models.Product) *table.TextInputColumn {
	return table.NewTextInputColumn(&p.Price).
		Prefix("$").
		Width("9rem")
}

```

For an icon at the start, use `PrefixIcon`. You may color it using `PrefixIconColor`:

```go title="admin/customers.go" preview="Two phone inputs that start with a phone icon."

// PhoneWithIcon starts each number with a phone in the primary color.
func PhoneWithIcon(c *models.Customer) *table.TextInputColumn {
	return table.NewTextInputColumn(&c.Phone).
		PrefixIcon(schema.IconPhone).
		PrefixIconColor(schema.ColorPrimary)
}

```

For an icon at the end, use `SuffixIcon` and `SuffixIconColor`:

```go title="admin/customers.go" preview="Two email inputs that end with a gray mail icon."

// EmailWithIcon ends each address in a gray envelope.
func EmailWithIcon(c *models.Customer) *table.TextInputColumn {
	return table.NewTextInputColumn(&c.Email).
		Email().
		SuffixIcon(schema.IconMail).
		SuffixIconColor(schema.ColorGray)
}

```

## Available methods

| Option | Method | Does |
|---|---|---|
| Column | `NewToggleColumn`, `NewCheckboxColumn`, `NewSelectColumn`, `NewTextInputColumn` | Choose the control. |
| Save first | `WithoutOptimistic` | Show a change after it's saved. |
| Disabled | `DisabledFunc` | Turn off the control for some records. |

These methods work on a toggle:

| Option | Method | Does |
|---|---|---|
| Icons | `OnIcon`, `OffIcon` | Show an icon for each state. |
| Colors | `OnColor`, `OffColor` | Set the color of each state. |

These methods work on a select:

| Option | Method | Does |
|---|---|---|
| Choices | `EnumOptions`, `Options` | Set the choices. |
| Color | `ColorFunc` | Show a color before the value. |
| Disabled choices | `DisabledOptionsFunc` | Show choices that nobody can pick. |
| Search | `SearchableOptions` | Add a search box. |
| Empty choice | `Placeholder` | Set the text for no value. |

| Required | `WithoutSelectablePlaceholder` | Remove the empty choice. |
| Related record | `Relationship` | Choose a related record. |

These methods work on a text input:

| Option | Method | Does |
|---|---|---|
| Email | `Email` | Ask for an email address. |
| Keyboard | `InputMode` | Choose the keyboard on phones. |

| Hint | `Placeholder` | Show text while the input is empty. |
| Step | `Step` | Set how far the arrows move a number. |
| Text | `Prefix`, `Suffix` | Show text inside the input. |
| Icons | `PrefixIcon`, `SuffixIcon` | Show an icon inside the input. |
| Icon colors | `PrefixIconColor`, `SuffixIconColor` | Color the icons. |
