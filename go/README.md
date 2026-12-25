# halogenhq.dev/halogen

[![Go Reference](https://pkg.go.dev/badge/halogenhq.dev/halogen.svg)](https://pkg.go.dev/halogenhq.dev/halogen)

**Open-source admin panels for Laravel.** This module is for Laravel Go.

Describe a form and a table for a model. Halogen gives you the pages, and your policies decide who can use them.

[Documentation](https://halogenhq.dev/go/docs) · [Demo](https://demo.halogenhq.dev) · [Plugins](https://halogenhq.dev/plugins)

## Install

```shell
go get halogenhq.dev/halogen@latest
```

The module draws the panel with React, Vue or Svelte: you pick one when you run the installer. The [installation guide](https://halogenhq.dev/go/docs/0.x/getting-started/installation) takes you to your first login.

## A resource

A resource describes one model: its form and its table.

```go
func Products() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(Policy[models.Product]{
			ViewAny: policies.ViewAnyProducts, Create: policies.CreateProduct,
			Update: policies.UpdateProduct, Delete: policies.DeleteProduct,
		}).
		Form(productForm).
		Table(productTable)
}

func productForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
}

func productTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name).Sortable().Searchable())
}
```

A field or a column points to a field of your model, so a wrong name doesn't compile. A column of a relationship is a name, as in `table.NewRelationshipTextColumn(&p.Category, "name")`, which the panel checks when it starts. The policy decides who can open the list and who can save. `panels`, `Resource` and `Policy` are the panel's own names for your user type, as in [Shop](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/admin/panel.go).

The [quickstart](https://halogenhq.dev/go/docs/0.x/getting-started/quickstart) builds a whole resource, with a test. Each field and column has a page under [Forms](https://halogenhq.dev/go/docs/0.x/forms) and [Tables](https://halogenhq.dev/go/docs/0.x/tables).

## Upgrade

Each Halogen minor runs on one Laravel minor, and a minor may change the public API before 1.0. Read the [upgrade guide](https://halogenhq.dev/go/docs/0.x/prologue/upgrade) first.

## License

[MIT](LICENSE)
