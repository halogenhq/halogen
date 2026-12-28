# Code Editor

Let your team edit code or JSON with line numbers.

## Introduction

A code editor lets your team edit code with line numbers. In this example, it holds the data that a product page gives to search engines:

```go title="admin/products.go" preview="A Structured data editor holding six numbered lines of code."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products edits the structured data that search engines read.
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
				form.NewCodeEditor(&p.StructuredData),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name),
			)
		})
}

```

Long lines wrap, and the text is saved as your team wrote it. If the column can be null, an empty editor saves null.

For a list of names and values, a [key-value field](key-value.md) is easier to fill in. Like every field, a code editor has methods for its [label, help and required mark](fields.md).

## Editing JSON

If the text is JSON, say so using the `Language` method:

```go title="admin/products.go" preview="The same editor with the names and values in color."
form.NewCodeEditor(&p.StructuredData).Language(schema.LanguageJSON),
```

The editor then colors the text, and the server refuses text that isn't valid JSON. JSON is the only language that you may choose.

### Using a JSON column

The editor also works on a JSON column, such as a `db.JSON[map[string]any]` field or a pointer to one. Your team sees the value with indentation, and Halogen turns the text back into JSON when someone saves the form. If the text isn't valid JSON, the field shows an error.

By default, the text of a JSON column has no colors. Call `Language` here too if you want them.

## Setting a default value

You may start the create page with some code using the `Default` method. Write it as text, even for a JSON column:

```go title="admin/products.go" preview="A Structured data editor on a Create form, starting with one line of JSON."
form.NewCodeEditor(&p.StructuredData).
	Language(schema.LanguageJSON).
	Default(`{ "@context": "https://schema.org" }`),
```

## Available methods

A code editor also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Editor | `NewCodeEditor` | Edit code or a JSON column. |
| Language | `Language` | Color the text and check that it's valid JSON. |
| Default | `Default` | Start a new record with some code. |
