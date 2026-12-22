# halogenhq.dev/halogen

[![Go Reference](https://pkg.go.dev/badge/halogenhq.dev/halogen.svg)](https://pkg.go.dev/halogenhq.dev/halogen)

Open-source admin panels for Laravel.

This module is Halogen for Laravel Go: the panel, the resource builders and the request handlers.

Pass pointers to model fields into the builders. The panel resolves them to columns at registration and checks policies before sending records and schema through Inertia. The React renderer in `halogenhq.dev/halogen/react` embeds its bundle, so the panel runs without Node.

## Install

Use Go 1.27 or later. Halogen 0.6 runs on Laravel Go 0.5, and Halogen 0.5 on Laravel Go 0.4.

```shell
go get halogenhq.dev/halogen@latest
```

Each release tags the module with `go/vX.Y.Z` on the same commit as `vX.Y.Z`, the tag of the crates and npm packages. The first is 0.5.0. See the [support policy](https://halogenhq.dev/go/docs/0.x/prologue/support-policy) for fix coverage.

Follow the [installation guide](https://halogenhq.dev/go/docs/0.x/getting-started/installation) to register the commands, panel and renderer.

## Example

[Go Shop](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/admin/products.go) defines `panels`, `Resource` and `Policy` once for the panel's user type. This excerpt uses Shop's `models` and `policies` with `halogenhq.dev/halogen/form` and `halogenhq.dev/halogen/table`.

```go
func Products() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(Policy[models.Product]{
			ViewAny: policies.ViewAnyProducts, Create: policies.CreateProduct,
			Update: policies.UpdateProduct, Delete: policies.DeleteProduct,
		}).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Sortable().Searchable())
		})
}
```

Include the product's other required fields when you build its form.

## License

[MIT](LICENSE).
