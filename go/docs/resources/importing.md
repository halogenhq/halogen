# Importing

Let your team add and update records from a CSV file or an Excel workbook, with the same rules as the form.

## Introduction

An import reads a spreadsheet and writes each of its rows as a record. Your team uploads the file, checks which column goes to which field and starts the import. It runs in the background. A toast [shows the progress](../actions/queued-actions.md#following-and-cancelling-a-run), and a notification tells them how it ended.

Each row follows the same validation as a record that your team types into the form. The policy and the [lifecycle hooks](lifecycle-hooks.md) apply too.

## Preparing the application

An import runs as a workflow on your queue. It needs a few tables, so run the installer and then migrate:

```sh
laravel halogen:install --imports
```

The installer lists its migration and `workflow.CreateTables` in `database/migrations/migrations.go`. If your list has no `queue.CreateTables`, add it. Then run `laravel migrate`.

You also need a running [queue worker](../production/queues-and-files.md) and [database notifications](../panels/notifications.md) on the panel.

## Adding an import

The `make:halogen-importer` command writes an import from the fields of the resource's form:

```sh
laravel make:halogen-importer Customer
```

An import lists the columns it can read. Add it to the resource using `Import`:

```go title="admin/customers.go" preview="The Import dialog over the customers, with a field to choose a file."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers is the shop's customers, whom a spreadsheet adds and updates.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Import(func(c *models.Customer) *imports.Importer {
			return imports.New(
				imports.NewColumn(&c.Name).RequiredMapping().Example("Olivia Martin"),
				imports.NewColumn(&c.Email).
					RequiredMapping().
					Guess("E-mail", "Email address").
					Example("olivia@example.com"),
				imports.NewColumn(&c.Phone).Sensitive().IgnoreBlankState(),
				imports.NewColumn(&c.Country).RequiredMapping().Example("Canada"),
			).ResolveRecord(&c.Email)
		}).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
				form.NewTextInput(&c.Phone).Tel(),
				form.NewTextInput(&c.Country).Required().MaxLength(100),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable(), table.NewTextColumn(&c.Email))
		})
}

```

An **Import** button appears above the list. If you [choose the header buttons](listing-records.md) yourself, add it to them using `NewImportAction`.

Every column needs a field in the resource's form, because the form validates the value.

A CSV file may separate its values with commas, semicolons, tabs or bars. If a quoted value never closes, or text follows its closing quote, Halogen refuses the file before it writes a record. A quote inside a value without quotes is plain text, as in `5" pipe`.

Halogen reads a CSV file as UTF-8, or as UTF-16 if it starts with a byte order mark. If the file is neither, Halogen reads it as Windows-1252, which Excel saves in Western Europe. If your files come from a program that uses another encoding, name it using `CSVEncoding`:

```go title="admin/customers.go"
return imports.New(
	imports.NewColumn(&c.Name).RequiredMapping(),
	imports.NewColumn(&c.Email).RequiredMapping(),
).
	CSVEncoding("windows-1250")
```

Use a name from the [WHATWG Encoding Standard](https://encoding.spec.whatwg.org/#names-and-labels), such as `windows-1250` for Polish, `windows-1258` for Vietnamese or `shift_jis` for Japanese. UTF-8 files still work, so one import can take both. If a file has a byte that the encoding doesn't know, Halogen refuses it.

### Reading Excel workbooks

Your team may also upload an Excel workbook. Halogen reads its first sheet.

To accept workbooks, call `WorkbookImports(xlsx.Reader{})` on the panel, with `xlsx` from `halogenhq.dev/halogen/imports/xlsx`. If you only read CSV, leave it out and your binary doesn't include the Excel library.

## Matching the file's headers

Halogen compares each header with the field's label and name, and fills in the matches it finds. Your team can correct them before the import starts. If the file has a header twice, an import that reads it asks your team to rename one. These methods help with that step:

- `RequiredMapping` refuses to start until your team matches this field to one of the file's columns.
- `Guess` lists other headers that mean the same, such as "E-mail".
- `Label` changes the name that your team sees.
- `Example` puts a value in the example file that the dialog offers.

A [translatable field](../panels/languages.md) becomes one column per language, such as `name_en`. Only the first language keeps the required match and the example. None of them uses the other headers you listed.

If the file starts with a title or a note, skip those rows using `HeaderOffset`. Blank rows don't count.

## Updating existing records

By default, each row creates a record. To update the records you have, name a column that identifies them using `ResolveRecord`. In the first example, a row with a known email updates that customer, and any other row creates one. If several records have the same value, the row fails.

:::warning
Add a unique index to that column. Without it, two rows that run at the same time could create the same customer twice.
:::

Some files should only update. For example, a supplier's price list should never add a product. To refuse the rows that match nothing, add `UpdateOnly`:

```go title="admin/products.go"
Import(func(p *models.Product) *imports.Importer {
	return imports.New(
		imports.NewColumn(&p.SKU).Label("SKU").RequiredMapping().Guess("Item number"),
		imports.NewColumn(&p.Price).CastFunc(func(cell string) string {
			return strings.ReplaceAll(strings.ReplaceAll(cell, ".", ""), ",", ".")
		}),
		imports.NewColumn(&p.Stock).Guess("Available", "Qty").IgnoreBlankState(),
	).
		ResolveRecord(&p.SKU).
		UpdateOnly().
		HeaderOffset(2)
}).
```

By default, a blank cell clears the field. Here, `IgnoreBlankState` keeps the stock that the store already has.

## Converting a cell

Halogen reads a cell the way your team writes it in the form:

- A toggle or a checkbox takes `yes`, `on`, `true` or `1`, and `no`, `off`, `false` or `0`, in any case.
- A field with options takes the value that you save or the label that your team sees, in any case. If two options have that label, the row fails. A select that loads its options as your team types, or that lists [countries, currencies, languages or time zones](../forms/select.md#countries-currencies-languages-and-time-zones), takes the value alone.
- A field that [saves its amount in cents](../forms/text-input.md#saving-amounts-in-cents) takes the amount itself. For $19.99, the file has `19.99`. An amount with too many decimals, such as `19.999`, fails its row.
- A date and time, such as `2026-12-07 16:05`, is in the time zone of the person who imports the file, or in [the field's own](../forms/date-time-picker.md#timezone). A time with an offset, such as `2026-12-07T16:05:00+07:00`, keeps it.
- A [key-value field](../forms/key-value.md) takes its pairs as JSON, such as `{"Color": "Red", "Size": "M"}`. Pairs in an order are a list, such as `[["Color", "Red"], ["Size", "M"]]`.

If a file writes a value in another way, you may convert the text of a cell using `CastFunc`. In the previous example, it turns `1.299,50` into `1299.50` before the form validates it. Return an empty string to treat the cell as blank.

If a field takes a list, one cell holds all its items. Halogen splits the cell at each comma. You may set another separator using `Separator`. If an item contains the separator, put it in quotes, as in `"Tea, coffee", Milk`. An [export](exporting.md#calculating-a-value) writes such an item the same way.

### Finding a related record

A spreadsheet has the name of a category, but the product stores its key. A pointer through the relationship, as in `imports.NewColumn(&p.Category.Name)`, looks up the category by its name:

```go title="admin/products.go"

func productsImport(p *models.Product) *imports.Importer {
	return imports.New(
		imports.NewColumn(&p.Name).RequiredMapping(),
		imports.NewColumn(&p.Category.Name).Label("Category").Fallback("Uncategorized"),
		imports.NewBelongsToManyColumn(&p.Tags, func(t *models.Tag) *string { return &t.Name }),
	)
}

```

The form needs a [relationship select](../forms/relationship-select.md) for the category. If no category has that name, or several do, the row fails. In this example, `Fallback` uses the "Uncategorized" category when none has it.

A product may also have several tags. `imports.NewBelongsToManyColumn` reads their names from one cell, as in `Kitchen, Gifts`, and finds each of them the same way. The form needs a [select of several related records](../forms/relationship-select.md#many-to-many-relationships) for the tags. The product ends up with exactly the tags in the cell, and a blank cell removes them all unless you add `IgnoreBlankState`.

### Filling a field that stores its own value

A plugin's field may keep its value outside the model, using a `form.RelatedValue`. An import can fill it if the value knows how to read a cell.

Implement `form.RelatedImporter` on the value. Its `Import` method turns the text into a value. Then pass the model's field, which is tagged `db:"-"`, to `imports.NewColumn` like any other.

## Filling in values the file doesn't have

If the file leaves out a field that your table needs, you may give each created record a value using `FillOnCreate`. It doesn't change a record that already exists:

```go title="admin/customers.go"
return imports.New(
	imports.NewColumn(&c.Name).RequiredMapping(),
	imports.NewColumn(&c.Email).RequiredMapping(),
).
	ResolveRecord(&c.Email).
	FillOnCreate(&c.Country, "Canada")
```

### Asking for the value

If the value differs from file to file, ask your team for it in the dialog. Declare the answers as a struct and pass their fields to `Options`. Then use an answer in `FillOnCreateFunc`:

```go title="admin/customers.go" preview="The Import dialog with a Discount slider under the file field."

// CustomerImportOptions is what the team chooses as it imports customers.
type CustomerImportOptions struct {
	// Discount is the percent off every order of the customers that the
	// file adds.
	Discount int `json:"discount"`
}

// customersImport adds a trade fair's customers with the discount that the team chose.
func customersImport(c *models.Customer) *imports.Importer {
	return imports.New(
		imports.NewColumn(&c.Name).RequiredMapping(),
		imports.NewColumn(&c.Email).RequiredMapping(),
		imports.NewColumn(&c.Country).RequiredMapping(),
	).
		ResolveRecord(&c.Email).
		FillOnCreateFunc(&c.Discount, func(options CustomerImportOptions) int { return options.Discount }).
		Options(func(in *CustomerImportOptions) []form.Component {
			return []form.Component{
				form.NewSlider(&in.Discount).
					MaxValue(30).
					Step(5).
					HelperText("Percent off every order of the customers that the file adds."),
			}
		})
}

```

An answer may also decide how to read a cell. Pass it to `CastOptionsFunc`:

```go title="admin/products.go"

// PriceImportOptions is what the team says of a supplier's file.
type PriceImportOptions struct {
	// DecimalComma is whether the file writes 1.299,50 for 1,299.50.
	DecimalComma bool `json:"decimal_comma"`
}

func pricesImport(p *models.Product) *imports.Importer {
	return imports.New(
		imports.NewColumn(&p.SKU).RequiredMapping(),
		imports.NewColumn(&p.Price).CastOptionsFunc(func(cell string, options PriceImportOptions) string {
			if options.DecimalComma {
				return strings.ReplaceAll(strings.ReplaceAll(cell, ".", ""), ",", ".")
			}

			return strings.ReplaceAll(cell, ",", "")
		}),
	).
		ResolveRecord(&p.SKU).
		Options(func(in *PriceImportOptions) []form.Component {
			return []form.Component{form.NewToggle(&in.DecimalComma)}
		})
}

```

If the form has fields that the model doesn't, use `ImportWithExtra` with the same input type as `FormWithExtra`. Set those fields using `FillOnCreate` or `FillOnCreateFunc`. They can't come from a column of the file.

The fields can't include a file upload or the user's current password.

## Importing related records

A [relation manager](managing-relationships.md) has its own `Import`. The rows belong to the owner your team has open, so the file needs no customer column:

```go title="admin/orders.go"
Import(func(o *models.Order) *imports.Importer {
	return imports.New(
		imports.NewColumn(&o.Number).RequiredMapping(),
		imports.NewColumn(&o.Total).RequiredMapping(),
		imports.NewColumn(&o.ShippingCountry).RequiredMapping(),
		imports.NewColumn(&o.PlacedAt).RequiredMapping(),
	)
}).
```

Each job looks the owner up again before it writes. If the person who started the import can't reach that customer by then, the job writes nothing.

## Deciding who can import

By default, a user who can create records can import them. An import that only updates asks for permission to list the records instead. To decide separately, add an `Import` ability to the policy.

Halogen still checks each row. The user needs permission to create the record, or to update the one it matches.

## Understanding failed rows

A row that fails doesn't stop the others. The notification offers a CSV of the failed rows, with the reason beside each one. Your team can correct that file and import it. A single quote before a value such as `=1+1` keeps the spreadsheet from running it as a formula, and the import takes the quote off again.

If your database refuses a row or a hook fails on it, the file only says that something went wrong with it. The error goes to your log.

That file repeats the cells of the row, and a reason may quote one. If a column holds private data, leave it out of both using `Sensitive`, as the first example does for the phone number. If the import requires that column, your team adds it to the file again.

If the worker stops halfway, the notification offers **Try again**. A second attempt skips the rows that are already written, so none is written twice. If your team cancels an import, those rows stay.

## Limiting the file

By default, a file may be 20 MiB and have 10,000 rows, and each job writes 100 rows. You may change these limits:

- `MaxBytes` sets the size of the file in bytes.
- `MaxRows` sets the number of rows, at least one.
- `ChunkSize` sets the rows that each job writes, at least one. Use fewer if each row takes long to write.
- `FileDisk` chooses the disk that holds the uploaded file. It must be private, since the files may hold personal data.

Here is an import with all four:

```go title="admin/customers.go"
return imports.New(imports.NewColumn(&c.Email).RequiredMapping()).
	MaxBytes(5 * 1024 * 1024).
	MaxRows(2_000).
	ChunkSize(50).
	FileDisk("imports")
```



Two other limits are fixed. A row may have 200 columns. A workbook may grow to ten times the file limit once it's unpacked.

## Available methods

These methods map a file to your records and control how it's written.

| Option | Method | Does |
|---|---|---|
| Button | `Import`, `ImportWithExtra`, `imports.New` | Offer an import above the list. |
| Header button | `NewImportAction` | Keep the button in a header of your own, with [your own words](../actions/built-in-actions.md#customizing-a-built-in-action). |
| Columns | `imports.New`, `NewColumn` | Choose the fields a file can fill. |
| Workbooks | `WorkbookImports` | Accept Excel files. |
| Name | `Label` | Change the name your team sees. |
| Other headers | `Guess` | List headers that mean the same. |
| Required column | `RequiredMapping` | Refuse to start until this field has a column. |
| Example | `Example` | Add a value to the example file. |
| Encoding | `CSVEncoding` | Name the encoding of CSV files that aren't UTF-8. |
| Skipped rows | `HeaderOffset` | Skip rows before the header. |
| Match | `ResolveRecord` | Find the record that a row updates. |
| Updates only | `UpdateOnly` | Refuse rows that match nothing. |
| Conversion | `CastFunc`, `CastOptionsFunc` | Convert the text of a cell. |
| Lists | `Separator` | Split a cell into items. |
| Blank cells | `IgnoreBlankState` | Keep the stored value. |
| Related record | `NewColumn`, `Fallback` | Find a related record by its title. |
| Several related records | `NewBelongsToManyColumn` | Find related records by their titles. |
| Plugin's field | `NewColumn`, `form.RelatedImporter` | Fill a field that has its own `RelatedValue`. |
| Fixed value | `FillOnCreate`, `FillOnCreateFunc` | Set a field on created records. |
| Questions | `Options` | Add fields to the dialog. |
| Private column | `Sensitive` | Leave a column out of the file of failed rows. |
| Limits | `MaxBytes`, `MaxRows`, `ChunkSize` | Limit the file and the size of each job. |
| Disk | `FileDisk` | Choose where files are stored. |
