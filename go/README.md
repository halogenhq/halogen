# halogenhq.dev/halogen

[![Go Reference](https://pkg.go.dev/badge/halogenhq.dev/halogen.svg)](https://pkg.go.dev/halogenhq.dev/halogen)

Halogen is an open-source admin panel framework for Laravel for Go and Laravel for Rust. This module supplies the Go panel, resource builders and request handlers.

Pass pointers to model fields into the builders. The panel resolves them to columns at registration and checks policies before sending records and schema through Inertia. The React renderer in `halogenhq.dev/halogen/react` embeds its bundle, so the panel runs without Node.

## Install

Use Go 1.27 or later and Laravel for Go 0.4. Halogen 0.5 requires `go.laravel.com v0.4.0`.

```shell
go get halogenhq.dev/halogen@v0.5.0
```

The first Go tag, `go/v0.5.0`, points to the same commit as `v0.5.0` for the crates and npm packages. Each release uses that pair of tags with its own version. See the [support policy](https://halogenhq.dev/docs/0.x/shared/support-policy) for fix coverage.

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
