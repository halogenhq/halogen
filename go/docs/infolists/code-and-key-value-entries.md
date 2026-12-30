# Code & Key-Value Entries

Show JSON with its syntax highlighted, or a product's specifications as a table of two columns.

## Introduction

A code entry shows text the way a programmer reads it. A key-value entry shows names and values as a table. For example, a product's page may show the data it sends to search engines and the product's specifications.

## Showing code

Pass the field to `entries.NewCodeEntry` and name its language using `Language`:

```go title="admin/products.go" preview="Highlighted JSON with the product’s type, brand and barcode."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products shows the structured data that search engines read.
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
		Infolist(func(p *models.Product) *entries.Infolist {
			return entries.New(
				entries.NewCodeEntry(&p.StructuredData).Language(schema.LanguageJSON),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name),
			)
		})
}

```

JSON is the only language that Halogen highlights. Without a language, the entry shows plain text in a monospace font.

The field may hold text or a JSON value. Text appears exactly as you stored it, including its line breaks and spaces. A JSON value is indented for you.

### Copying the code

You may add a copy button using `Copyable`:

```go title="admin/products.go" preview="Highlighted JSON beside a copy button."
entries.NewCodeEntry(&p.StructuredData).
	Language(schema.LanguageJSON).
	Copyable(),
```

## Showing keys and values

Pass a field that holds a map of text to `entries.NewKeyValueEntry`:

```go title="admin/products.go" preview="A table with Battery, Bluetooth and Weight beside their values under the headings Key and Value."
entries.NewKeyValueEntry(&p.Specifications),
```

The field holds the map as JSON, such as `db.JSON[map[string]string]`. If the order of the rows matters, store a list of pairs, such as `db.JSON[[][2]string]`.

A key without a value shows a dash. To let your team edit the same pairs, use a [key-value field](../forms/key-value.md).

### Naming the columns

By default, the headings are Key and Value. You may change them using `KeyLabel` and `ValueLabel`:

```go title="admin/products.go" preview="The same table under the headings Specification and Detail."
entries.NewKeyValueEntry(&p.Specifications).
	KeyLabel("Specification").
	ValueLabel("Detail"),
```

## Available methods

Both entries also have the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Code | `NewCodeEntry` | Show text or a JSON value as code. |
| Language | `Language` | Highlight JSON. |
| Copy | `Copyable` | Copy the code. |
| Keys and values | `NewKeyValueEntry` | Show a map or a list of pairs as a table. |
| Headings | `KeyLabel`, `ValueLabel` | Replace Key and Value. |
