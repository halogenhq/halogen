# Layout

Style a table's rows, choose what a click does, show records as cards and word an empty list.

## Introduction

A table shows a row for each record and a column for each value. If your team needs to know what a list is for, you may give the table a `Heading` and a `Description`:

```go title="admin/products.go" preview="A Stock count heading over a line of text and two products with their stock."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products puts a heading above the table.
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
				form.NewTextInput(&p.Name).Required(),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name),
				table.NewTextColumn(&p.Stock),
			).
				Heading("Stock count").
				Description("Compare each shelf with these numbers.")
		})
}

```

To size, align or hide a single column, use the methods that [every column](columns.md) has.

## Styling the rows

To help the eye follow a wide row, you may shade every other record using `Striped`:

```go title="admin/products.go" preview="Three products with a shaded row in the middle."

// StripedTable shades every other product.
func StripedTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock),
	).
		Striped()
}

```

You may also draw a line between the columns using `ColumnBorders`:

```go title="admin/products.go" preview="A line between the Name and Stock columns."

// BorderedTable parts the columns with lines.
func BorderedTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock),
	).
		ColumnBorders()
}

```

By default, rows are compact. For taller rows, pass `schema.TableDensityComfortable` to `Density`:

```go title="admin/products.go" preview="Two products in taller rows."

// ComfortableTable gives each product a taller row.
func ComfortableTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock),
	).
		Density(schema.TableDensityComfortable)
}

```

Your team may change the density for themselves under **Display**.

### Coloring a row

You may tint a row by the state of its record using `RecordColorFunc`. This list marks the products that run low:

```go title="admin/products.go" preview="A red tint behind the product with 25 units left."

// StockTable tints the products that run low.
func StockTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock),
	).
		RecordColorFunc(func(product *models.Product) schema.Color {
			if product.Stock < 30 {
				return schema.ColorDanger
			}
			return ""
		})
}

```

The function runs on the server for each row. To leave a row as it is, return an empty string. On a phone and on a [board](board.md), the record's card takes the tint.

Not everyone can tell two colors apart, so show a column that says the same, as the stock does here.

### Placing the row's actions

By default, a row's actions come after its last column. To put them between the checkbox and the first column, pass `schema.RecordActionsPositionBeforeColumns` to `RecordActionsPosition`:

```go title="admin/products.go" preview="An actions button before each product’s name."

// ActionsFirstTable puts each row's actions before its columns.
func ActionsFirstTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock),
	).
		RecordActionsPosition(schema.RecordActionsPositionBeforeColumns)
}

```

To put them before the checkbox as well, use `schema.RecordActionsPositionBeforeCells`. In each position, the actions stay in view while a wide table scrolls sideways.

## Grouping columns under a heading

You may put one heading over several columns using `ColumnGroup`. The table shows the group after its other columns:

```go title="admin/orders.go" preview="A Fulfilment heading over two columns, Ships to with each order’s country and Shipped at with 10263’s date and Not yet for the others."

// FulfilmentTable heads where each order ships to and when it shipped
// together.
func FulfilmentTable(o *models.Order) *table.Table {
	return table.New().ColumnGroup(table.NewColumnGroup(
		"Fulfilment",
		table.NewTextColumn(&o.ShippingCountry).Label("Ships to"),
		table.NewTextColumn(&o.ShippedAt).DateTime().Placeholder("Not yet"),
	))
}

```

By default, the heading sits in the center on one line. You may move it with `Alignment`. If the heading is longer than its columns, `WrapHeader` lets it take several lines:

```go title="admin/orders.go" preview="A Fulfilment and delivery heading at the start of the Ships to and Shipped at columns."

// DeliveryTable starts a long heading at its columns' start, over as many
// lines as it needs.
func DeliveryTable(o *models.Order) *table.Table {
	return table.New().ColumnGroup(table.NewColumnGroup(
		"Fulfilment and delivery",
		table.NewTextColumn(&o.ShippingCountry).Label("Ships to"),
		table.NewTextColumn(&o.ShippedAt).Date().Placeholder("Not yet"),
	).
		Alignment(schema.AlignmentStart).
		WrapHeader())
}

```

## Letting users arrange the columns

Your team can show, hide, reorder, pin and resize a table's columns under **Display**, once at least one column is [toggleable](columns.md#letting-users-choose-their-columns):

```go title="admin/orders.go" preview="A list of orders with a Display button, whose panel lists Number, Status and Total with a checkbox and a pin each."

// ArrangedTable lets the user show, hide, order and size the status and
// total columns.
func ArrangedTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Status).Toggleable(),
		table.NewTextColumn(&o.Total).Money("USD").Toggleable(),
	)
}

```

The browser remembers each user's choices, and **Reset layout** brings yours back. If the table has ten columns or more, the panel also has a search box.

## Choosing what a click does

By default, clicking a row opens the record's edit page. If the user may only view the record, it opens the view page instead.

You may send the user to another address using `RecordURLFunc`. Here, a click opens the product's page in the store:

```go title="admin/products.go"

// StoreTable opens each product that the store sells on its page there.
func StoreTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
	).
		RecordURLFunc(func(_ context.Context, product *models.Product) (string, error) {
			if product.Status != models.ProductStatusActive {
				return "", nil
			}
			return "/products/" + product.Slug, nil
		})
}

```

Return an empty string for a record that shouldn't link anywhere. The address may be relative, or start with `http`, `https`, `mailto` or `tel`. A row with any other address isn't a link.

To leave every row without a link, use `WithoutRecordURL`. The row's actions still open the record:

```go title="admin/products.go"

// UnlinkedTable leaves the rows without a link.
func UnlinkedTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
	).
		WithoutRecordURL()
}

```

### Previewing a record

If your team reads many orders in a row, you may keep them on the list. Pass `schema.RecordClickPreview` to `RecordClick` to open the view page in a modal, under the [title of the record](../resources/labels-and-urls.md#name-individual-records):

```go title="admin/orders.go"

// PreviewedTable opens each order's View page over the list.
func PreviewedTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).
		RecordClick(schema.RecordClickPreview)
}

```

### Selecting a record

If your team mostly picks rows for a [bulk action](../actions/bulk-actions.md), a click anywhere on a row may select it. Pass `schema.RecordClickSelect`:

```go title="admin/orders.go" preview="Two orders, the first one selected, with a Delete button in the header."

// PickedTable selects each order that the user clicks.
func PickedTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).
		RecordClick(schema.RecordClickSelect)
}

```

The table needs a bulk action for this. Without one, you may make the table `Selectable` and [read the selection from a row's action](../actions/bulk-actions.md#reading-the-selection-from-a-row).

### Expanding a row

Some details are only useful for one record at a time. You may put them under the row using `Expand`, which takes an [infolist](../infolists/index.md):

```go title="admin/orders.go" preview="A button before each order’s number that shows its delivery note."

// NotedTable expands one order at a time to its delivery note.
func NotedTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).
		Expand(entries.New(entries.NewTextEntry(&o.Notes).Label("Delivery note"))).
		ExpandSingle().
		RecordClick(schema.RecordClickExpand)
}

```

A button at the start of each row opens the details, and Halogen only loads them then. In this example, a click on the row opens them too.

To close one row when the user opens another, use `ExpandSingle`.

### In widgets and relation managers

A [table widget](../widgets/dashboards.md#table-widgets) uses the address that you set here. Without one, its rows open the record's own page, even if a click previews or selects a record on the list.

A [relation manager](../resources/managing-relationships.md) has a table of its own, so set the address on that table. Without one, clicking a row opens the form of its **Edit** button, or else of its **View** button. If the user has neither, a click does nothing.

## Showing records as cards

On a phone, each record becomes a card with its values one above the other. You may [choose which values appear](columns.md#cards) on that card.

If your team needs to compare values across records, you may keep the rows on a phone using `WithoutStackedOnMobile`. The table then scrolls sideways:

```go title="admin/products.go"

// ScrolledTable keeps its rows on a phone, which scrolls them sideways.
func ScrolledTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Price).Money("USD"),
		table.NewTextColumn(&p.Stock),
	).
		WithoutStackedOnMobile()
}

```

### Laying out a card

To show cards on every screen, pass your columns to `ColumnsLayout`. A split puts its parts side by side:

```go title="admin/products.go" preview="Two product cards, each with the name at the start and the price at the end."

// PricedCards puts each product's price beside its name.
func PricedCards(p *models.Product) *table.Table {
	return table.New().ColumnsLayout(
		table.NewSplit(
			table.NewTextColumn(&p.Name).Weight(schema.FontWeightSemibold).Grow(),
			table.NewTextColumn(&p.Price).Money("USD"),
		).From(schema.ContainerSizeXS),
	)
}

```

The `From` method sets how wide a card must be for this. Below that width, the price moves under the name. The name fills the space that the price leaves because its column uses [`Grow`](columns.md#fitting-the-available-space).

To put parts one above the other, use a stack. You may align its parts using `Alignment`:

```go title="admin/products.go" preview="Product cards with the SKU under the name and the stock under the price."

// StackedCards puts the SKU under the name and the stock under the price.
func StackedCards(p *models.Product) *table.Table {
	return table.New().ColumnsLayout(
		table.NewSplit(
			table.NewStack(
				table.NewTextColumn(&p.Name).Weight(schema.FontWeightSemibold),
				table.NewTextColumn(&p.SKU).Label("SKU"),
			),
			table.NewStack(
				table.NewTextColumn(&p.Price).Money("USD"),
				table.NewTextColumn(&p.Stock).Suffix(" units"),
			).Alignment(schema.AlignmentEnd),
		),
	)
}

```

A table of cards has no headings to click. If a column is sortable, the user chooses the order under **Display**.

### Hiding details in a panel

For details that few people need, you may add a panel at the foot of the card. To keep it closed until the user presses **Show details**, use `Collapsed`:

```go title="admin/products.go" preview="A product card with its panel open on the SKU and the stock, over a card with a Show details button."

// DetailCards keeps the SKU and the stock in a collapsed panel.
func DetailCards(p *models.Product) *table.Table {
	return table.New().ColumnsLayout(
		table.NewTextColumn(&p.Name).Weight(schema.FontWeightSemibold),
		table.NewPanel(
			table.NewTextColumn(&p.SKU).Label("SKU"),
			table.NewTextColumn(&p.Stock).Suffix(" units"),
		).Collapsed(),
	)
}

```

To start with the panel open, use `Collapsible` instead. Without either method, the panel is always open and has no button.

### Placing cards side by side

By default, each card takes a whole line. You may fit more on a line using `ContentGrid`:

```go title="admin/products.go" preview="Two product cards beside each other."

// CatalogGrid sets two products beside each other.
func CatalogGrid(p *models.Product) *table.Table {
	return table.New().
		ColumnsLayout(
			table.NewTextColumn(&p.Name).Weight(schema.FontWeightSemibold),
			table.NewTextColumn(&p.Price).Money("USD"),
		).
		ContentGrid(2)
}

```

Halogen shows up to this many cards on a line, as long as each has at least `14rem`. To choose the count for each width yourself, pass a responsive value to `ResponsiveContentGrid`:

```go title="admin/products.go" preview="Three product cards beside each other."

// ResponsiveCatalog sets up to three products beside each other.
func ResponsiveCatalog(p *models.Product) *table.Table {
	return table.New().
		ColumnsLayout(
			table.NewTextColumn(&p.Name).Weight(schema.FontWeightSemibold),
			table.NewTextColumn(&p.Price).Money("USD"),
		).
		ResponsiveContentGrid(
			schema.NewResponsive(1).
				From(schema.ContainerSizeMD, 2).
				From(schema.ContainerSizeXL, 3),
		)
}

```

The widths are those of the list, not the window. The list shows one card on a line until it reaches the first width.

## Making a table read-only

You may let some users read a table without changing it. Pass a policy ability to `ReadOnlyFor`. In this example, only admins may change the catalog:

```go title="admin/products.go"
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// ReadsCatalogOnly holds for the staff, who read the catalog that only the
// admins change.
func ReadsCatalogOnly() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role != models.RoleAdmin)
	}
}

// Products is the catalog, which the staff read only.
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
			return form.New(form.NewTextInput(&p.Name).Required())
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable()).
				ReadOnlyFor(ReadsCatalogOnly)
		})
}

```

For these users, the table has no actions, no checkboxes and no [reordering](reordering.md). [Editable columns](editable-columns.md) still show their values, but nobody can change them. Halogen checks the ability on every request and answers a refused change with a `403`.

:::warning
The ability covers the table, not the record's own pages. If the edit page offers an action, the user may still run it there. Halogen asks only your ability here, not the function that [answers before the policies](../users/authorization.md#answering-before-the-policies).
:::

## Wording an empty table

Before the first product, the resource's list reads "No products yet". Users who may add one see a **New product** button there. In any other table, such as one on a record's page, the words are "No products".

A table without records shows no search, filters or **Display**. They come with the first record. If the list has [tabs](tabs-and-saved-views.md), saved views or a filter for deleted records, those stay, so users can look there.

You may explain what belongs in the list using `EmptyStateHeading`, `EmptyStateDescription` and `EmptyStateIcon`:

```go title="admin/products.go" preview="An empty product list with a package icon, No products in the catalog and Products show here once an admin adds them."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products says what an empty catalog waits for.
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
			return form.New(form.NewTextInput(&p.Name).Required())
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name)).
				EmptyStateHeading("No products in the catalog").
				EmptyStateDescription("Products show here once an admin adds them.").
				EmptyStateIcon(schema.IconPackageOpen)
		})
}

```

When a search or a filter finds nothing, Halogen keeps the tools, and shows a different message and a button to clear them. A list that opens with [default filters](filters.md#setting-default-values) keeps its tools too, and reads "No products" until someone searches or changes a filter.

### Offering an action

You may offer an action that fills the list using `EmptyStateAction`. The action must be one of the list page's header actions:

```go title="admin/products.go" preview="An empty product list with a Sync supplier catalog button at the top of the page and another under No products yet."
import (
	"context"
	"fmt"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products offers to pull the supplier's catalog into an empty list.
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
			return form.New(form.NewTextInput(&p.Name).Required())
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name)).
				EmptyStateAction[SyncSupplierCatalog]()
		}).
		IndexHeaderActions(
			action.NewResourceAction(SyncSupplierCatalog{}).Label("Sync supplier catalog").Icon(schema.IconRefreshCw),
		)
}

// SyncSupplierCatalog pulls the supplier's catalog into the shop's
// products, as drafts.
type SyncSupplierCatalog struct{}

func (SyncSupplierCatalog) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d
}

func (SyncSupplierCatalog) Authorize(ctx context.Context, user *models.User) error {
	return policies.CreateProduct()(ctx, user)
}

func (SyncSupplierCatalog) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	synced, err := syncCatalog(ctx)
	if err != nil {
		return nil, err
	}

	return action.Success(fmt.Sprintf("%d products synced as drafts.", synced)), nil
}

```

To offer more than one, call the method again for each action.

### Using your own component

You may also draw the empty state with a [component of your own](../customization/custom-components.md).

First, describe the values that the component receives:

```go title="admin/catalog_empty.go"

// CatalogEmptyProps is what the CatalogEmpty component receives as props.
type CatalogEmptyProps struct {
	// GuideURL is where the guide to setting up the catalog lives.
	GuideURL string `json:"guideUrl"`
}

```

Then pass its name and the values to `EmptyState`:

```go title="admin/products.go"
return t.EmptyState("CatalogEmpty", CatalogEmptyProps{
	GuideURL: "https://help.example.com/catalog",
})
```

Register the component in your [asset module](../customization/custom-components.md) under the name `CatalogEmpty`.

## Available methods

You may use these methods on a table. The last rows list the parts of a card.

| Option | Method | Does |
|---|---|---|
| Table text | `Heading`, `Description` | Add a heading and a line of text above the table. |
| Row style | `Striped`, `ColumnBorders` | Shade every other row or draw lines between columns. |
| Row height | `Density` | Start with compact or comfortable rows. |
| Row color | `RecordColorFunc` | Tint a row by its record. |
| Actions | `RecordActionsPosition` | Put the row's actions before or after the columns. |
| Shared heading | `ColumnGroup`, `NewColumnGroup` | Put a heading over several columns. |
| Heading style | `Alignment`, `WrapHeader` | Align a group's heading or let it wrap. |
| Row link | `RecordURLFunc`, `WithoutRecordURL` | Choose where a row leads. |
| Row click | `RecordClick` | Open, preview, select or expand the record. |
| Selection | `Selectable` | Show checkboxes for row actions that read the selection. |
| Expansion | `Expand`, `ExpandSingle` | Show details under a row. |
| Phones | `WithoutStackedOnMobile` | Keep rows on a phone. |
| Cards | `ColumnsLayout`, `ContentGrid`, `ResponsiveContentGrid` | Show records as cards and set how many fit on a line. |
| Access | `ReadOnlyFor` | Remove changes for the users an ability allows. |
| Empty table | `EmptyStateHeading`, `EmptyStateDescription`, `EmptyStateIcon` | Explain what belongs here. |
| First step | `EmptyStateAction` | Offer a header action in an empty list. |
| Own component | `EmptyState` | Draw the empty state yourself. |
| Side by side | `NewSplit`, `From` | Put parts beside each other from a card width. |
| Stack | `NewStack`, `Alignment` | Put parts one above the other. |
| Panel | `NewPanel`, `Collapsible`, `Collapsed` | Put details on their own surface. |
