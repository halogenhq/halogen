# Exporting

Let your team download the records of a list as a CSV file, an Excel workbook or a format of your own.

## Introduction

An export downloads the records of a list as a file. It follows the search, filters and sort on the screen, so your team gets the records they see.

Use `Export` on a resource to show an **Export** button above its list:

```go title="admin/products.go" preview="The Export dialog over the products, with a checkbox for each column."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose list downloads as the table shows it.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Export(func(*models.Product) *export.Exporter { return export.New() }).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Description(&p.SKU).Searchable(),
				table.NewTextColumn(&p.Category.Name).Label("Category"),
				table.NewTextColumn(&p.Price).Money("USD").Sortable(),
				table.NewTextColumn(&p.Stock).Numeric(0).Sortable(),
			)
		})
}

```

By default, the file has the table's columns, except images. The dialog lets your team leave some out. A column with `ToggleableHiddenByDefault` starts unchecked. If a user hides another column in the table, it stays checked in the dialog.

If you [choose the list's header buttons](listing-records.md) yourself, add the export button to them using `NewExportAction`.

### Generating an export

The `make:halogen-exporter` command adds an export to the resource of a model:

```sh
laravel make:halogen-exporter Product
```

The export has the table's columns. To add others, [write them yourself](#adding-and-changing-columns). Add `--xlsx` to offer an Excel workbook beside the CSV.

## Adding and changing columns

If the file needs more than the table shows, you may add columns using `export.New`:

```go title="admin/products.go"
Export(func(p *models.Product) *export.Exporter {
	return export.New(
		export.NewColumn(&p.SKU).Label("SKU"),
		export.NewColumn(&p.Category.Name).Label("Category"),
		export.NewColumn(&p.Price).Prefix("$"),
		export.NewColumn(&p.Status).StateFunc(func(_ context.Context, p *models.Product) any {
			return strings.ToUpper(p.Status.Label())
		}),
		export.NewRelationshipColumn(&p.Tags, func(t *models.Tag) *string { return &t.Name }).Label("Tags").Separator("; "),
		export.NewColumn(&p.Description).Limit(200),
	)
}).
```

The table's columns come first, and yours follow in this order. If yours has the same name as a table column, it replaces that one.

A column takes its value from the record or, with a pointer such as `&o.Customer.Email`, from a related record. `NewRelationshipColumn` lists the values of several related records. These methods change how the value looks:

- `Label` sets the header.
- `Prefix` and `Suffix` add text around the value.
- `Limit` shortens a long text and ends it with `...`.

If a table column is hidden from some users with `VisibleFor`, those users can't export it either. A [translatable field](../panels/languages.md) becomes one column per language.

### Calculating a value

You may calculate a value that no column holds using `StateFunc`, which receives the record. If a value is a list, such as a product's tags, `Separator` sets the text between its items:

```go title="admin/products.go"

func productsExport(p *models.Product) *export.Exporter {
	return export.New(
		export.NewColumn(&p.Name),
		export.NewColumn(&p.Stock).
			Label("To order").
			StateFunc(func(_ context.Context, p *models.Product) any { return max(10-p.Stock, 0) }),
		export.NewRelationshipColumn(&p.Tags, func(t *models.Tag) *string { return &t.Name }).Label("Tags").Separator("; "),
	)
}

```

By default, the items are separated by a comma and a space. An item that contains the separator, or that starts with a quote, is written in quotes, as in `"Tea, coffee", Milk`. The pairs of a [key-value field](../forms/key-value.md) are written as JSON, which an [import](importing.md) reads.

To only change the text of a value, use `FormatFunc`. It receives the value instead of the record, and runs once for each item of a list.

### Counting and adding up related records

A column may also sum up a relationship. `NewCountColumn` writes the number of related records. `NewSumColumn` and `NewAvgColumn` write the total or the average of one of their columns. `NewMaxColumn` and `NewMinColumn` write its largest and its smallest value:

```go title="admin/customers.go"

func customersExport(c *models.Customer) *export.Exporter {
	return export.New(
		export.NewColumn(&c.Name),
		export.NewCountColumn(&c.Orders).Label("Orders"),
		export.NewSumColumn(&c.Orders, func(o *models.Order) *numeric.Decimal { return &o.Total }).Label("Spent"),
		export.NewAvgColumn(&c.Orders, func(o *models.Order) *numeric.Decimal { return &o.Total }).Label("Average order"),
	)
}

```

The model needs a field for each result, tagged `model:"count"`, `model:"sum=orders.total"`, `model:"avg=orders.total"`, `model:"max=orders.total"` or `model:"min=orders.total"`.

### Starting with no columns checked

If there are many columns and your team usually needs only a few, you may start with none checked using `WithoutDefaultSelection`:

```go title="admin/products.go" preview="The Export dialog over the products, with every column unchecked."
return export.New().WithoutDefaultSelection()
```

### Allowing formulas

A spreadsheet runs a cell that starts with `=`, `+`, `-` or `@` as a formula. A customer could type one into their name, and it would run on your team's computer. To prevent that, Halogen puts a single quote before such text in a CSV, and [an import](importing.md) takes it off again. It does the same for text that starts with a tab or a line break. A signed number such as `-5` stays as it is.

If a column only holds text that you control, you may turn this off using `WithoutFormulaInjectionProtection`:

```go title="admin/products.go"
return export.New(
	export.NewColumn(&p.SKU).Label("SKU").WithoutFormulaInjectionProtection(),
)
```

:::warning
Keep the protection on every column that a customer or a member of your team can fill in.
:::

## Asking for options

You may ask a question in the dialog and use the answer in the file. For example, a wholesale price list takes a discount off each price.

Declare the answers as a struct and pass their fields to `Options`. Then read them in `StateOptionsFunc` or `FormatOptionsFunc`:

```go title="admin/products.go" preview="The Export dialog with a Discount field under the columns."

// PriceListOptions is what the team chooses as it exports the price list.
type PriceListOptions struct {
	// Discount is the percent that the list takes off each price, for a
	// wholesale customer.
	Discount int `json:"discount"`
}

// priceList lists the prices with the discount that the team chose.
func priceList(p *models.Product) *export.Exporter {
	return export.New(
		export.NewColumn(&p.Price).StateOptionsFunc(func(_ context.Context, p *models.Product, options PriceListOptions) any {
			return p.Price.Mul(numeric.FromInt(int64(100-options.Discount))).Div(numeric.FromInt(100), 2)
		}),
	).Options(func(in *PriceListOptions) []form.Component {
		return []form.Component{
			form.NewTextInput(&in.Discount).Suffix("%").Required().MinValue(0).MaxValue(50).Default(0),
		}
	})
}

```

The fields are validated before the export starts. They can't include a file upload or the user's current password.

## Choosing the format

By default, the file is a CSV that Excel can open. You may offer several formats using `Formats`. The dialog then asks for one and starts with the first:

```go title="admin/products.go" preview="The Export dialog with a choice between Excel and CSV."
Export(func(*models.Product) *export.Exporter {
	return export.New().Formats(xlsx.Workbook{}, export.CSV{})
}).
```

A workbook keeps numbers as numbers, so your team can add them up without converting them. It always runs [in the background](#exporting-in-the-background).

`xlsx.Workbook` is in the package `halogenhq.dev/halogen/export/xlsx`. If you don't import it, your binary doesn't include the Excel library.

### Writing your own format

If another system expects a format of its own, you may implement `export.Format`. This one writes a JSON object on each line:

```go title="admin/json_lines.go"
import (
	"encoding/json/v2"
	"io"
	"iter"

	"halogenhq.dev/halogen/export"
)

// JSONLines is one JSON object a line, which the warehouse's stock system
// reads.
type JSONLines struct{}

// ID returns json-lines.
func (JSONLines) ID() string { return "json-lines" }

// Label returns the name that the dialog shows.
func (JSONLines) Label() string { return "JSON Lines" }

// Extension returns jsonl.
func (JSONLines) Extension() string { return "jsonl" }

// ContentType returns the media type of JSON Lines.
func (JSONLines) ContentType() string { return "application/jsonl" }

// IsStreamed reports true: each line is written as its record is read.
func (JSONLines) IsStreamed() bool { return true }

// Write writes an object of the cells by their column's header, a line each.
func (JSONLines) Write(w io.Writer, headers []string, _ []bool, rows iter.Seq2[[]export.Cell, error]) error {
	for cells, err := range rows {
		if err != nil {
			return err
		}
		line := make(map[string]string, len(headers))
		for i, cell := range cells {
			line[headers[i]] = cell.Text
		}
		if err := json.MarshalWrite(w, line, json.Deterministic(true)); err != nil {
			return err
		}
		if _, err := io.WriteString(w, "\n"); err != nil {
			return err
		}
	}

	return nil
}

```

A format answers a few questions about its file:

- `ID` identifies the format in the request. Write it in kebab case.
- `Label` is the name that your team sees in the dialog.
- `Extension` ends the file's name, without the dot.
- `ContentType` tells the browser what kind of file it is.
- `IsStreamed` says whether the file can download while it's written. Return `false` if it's only complete after the last record. The export then runs in the background.
- `Write` receives the chosen columns and the rows, and writes the file.

If a spreadsheet will open the file, check the `protected` flag of each column and add the single quote yourself. `Cell.IsNumber` tells you which values are numbers.

Then offer the format like any other:

```go title="admin/products.go"
Export(func(*models.Product) *export.Exporter {
	return export.New().Formats(export.CSV{}, JSONLines{})
}).
```

## Exporting selected records

To let your team export only the rows they select, add `NewExportBulkAction` to the toolbar:

```go title="admin/products.go"
ToolbarActions(action.NewExportBulkAction(), action.NewDeleteBulkAction()).
```

It uses the same columns and formats, so the resource still needs its `Export`.

## Exporting related records

A [relation manager](managing-relationships.md) has its own `Export`. This one downloads the orders of the customer your team has open:

```go title="admin/orders.go"
Export(func(o *models.Order) *export.Exporter {
	return export.New(export.NewColumn(&o.PlacedAt), export.NewColumn(&o.Total))
}).
```

## Deciding who can export

By default, everyone who can list the records can export them. A file is easier to take away than a screen, so you may want a stricter rule. Add an `Export` ability to the policy:

```go title="policies/customers.go"
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// ExportCustomers lets an admin download the customers, whom the whole team
// lists.
func ExportCustomers() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}
		return auth.Deny("Only an admin exports the customers.")
	}
}

```

Then add it to the resource's `Policy` as `Export: policies.ExportCustomers`. The rule has no effect until you do.

## Exporting in the background

A short CSV downloads at once. A larger export runs on your [queue](../production/queues-and-files.md). A toast says that it's running, and turns into the link when the file is ready. The bell keeps the link too.

This needs [database notifications](../panels/notifications.md) on the panel. Without them, your team has to narrow a long list until it fits the limit. An export that always runs in the background, such as an Excel workbook, can't do without them. The panel then doesn't start.

If a worker stops halfway, such as during a deployment, the queue runs its job again, three times at most. Your team always gets the file, or a message that the export failed.

### Changing the limits

By default, an export with more than 50,000 records moves to the background. You may change this number using `MaxRows`.

A direct download stops after five minutes, and the browser marks it as failed. You may change this time, using `Timeout`:

```go title="admin/products.go"
return export.New().MaxRows(10_000).Timeout(2 * time.Minute)
```

### Always using the queue

You may send every export to the queue using `Queued`. To store the finished files on another disk than the panel's, use `FileDisk`:

```go title="admin/products.go"
return export.New().Queued().FileDisk("exports")
```

Halogen checks the user's permissions again before it writes the file, and only they can download it.

The export first notes which records the file will have, and in which order. It reads their values afterwards, so the file may include a change made in between.

:::warning
Use a private disk. On a public disk, anyone with the file's address can download it. The panel refuses to start with one, unless you call `AllowPublicFilesDisk`.
:::

## Available methods

These methods choose what a file holds and how your team gets it.

| Option | Method | Does |
|---|---|---|
| Button | `Export`, `export.New` | Offer an export above the list. |
| Header button | `NewExportAction` | Keep the button in a header of your own, with [your own words](../actions/built-in-actions.md#customizing-a-built-in-action). |
| Columns | `export.New`, `NewColumn` | Add columns, or replace those of the table. |
| Related value | `NewColumn`, `NewRelationshipColumn` | Write a column of a related record. |
| Totals | `NewCountColumn`, `NewSumColumn`, `NewAvgColumn`, `NewMaxColumn`, `NewMinColumn` | Count or add up related records, or write their largest or smallest value. |
| Header | `Label` | Change the column's header. |
| Value | `StateFunc`, `StateOptionsFunc` | Calculate the value from the record. |
| Text | `FormatFunc`, `FormatOptionsFunc` | Change the text of the value. |
| Added text | `Prefix`, `Suffix` | Add text before or after the value. |
| Length | `Limit` | Shorten a long text. |
| Lists | `Separator` | Set the text between items. |
| Formulas | `WithoutFormulaInjectionProtection` | Let a cell start a formula. |
| Checked columns | `WithoutDefaultSelection` | Start with no columns checked. |
| Questions | `Options` | Add fields to the dialog. |
| Formats | `Formats`, `export.CSV`, `xlsx.Workbook` | Choose the formats to offer. |
| Own format | `export.Format` | Write another kind of file. |
| Selection | `NewExportBulkAction` | Export the selected rows. |
| Limits | `MaxRows`, `Timeout` | Limit a direct download. |
| Queue | `Queued` | Always export in the background. |
| Disk | `FileDisk` | Choose where finished files are stored. |
