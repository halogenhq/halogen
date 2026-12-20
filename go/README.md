# halogenhq.dev/halogen

[![Go Reference](https://pkg.go.dev/badge/halogenhq.dev/halogen.svg)](https://pkg.go.dev/halogenhq.dev/halogen)

Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.

This module is the Laravel Go edition: the panel, the resource builders and the request handlers. Builders bind to pointers into your model's fields, resolved to columns when the panel registers. Policies guard every record before the panel sends its schema through Inertia to the renderer. The React renderer, `halogenhq.dev/halogen/react`, serves its prebuilt bundle without a Node process.

## Install

In a Laravel for Go 0.4 application:

```shell
go get halogenhq.dev/halogen/console
```

Halogen 0.5 requires `go.laravel.com` v0.4.0. Each release tags the module `go/vX.Y.Z`, on the commit of Halogen's crates and npm packages of the same version, starting with `go/v0.5.0`. The [support policy](https://halogenhq.dev/docs/0.x/shared/support-policy) says which lines receive fixes.

## Example

This excerpt from [Go Shop](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/admin/products.go) uses its `models` and `policies` packages, plus `halogenhq.dev/halogen/form` and `halogenhq.dev/halogen/table`. The panel's package declares `panels`, `Resource` and `Policy` once, for its user type:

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

Keep the model's other required fields in its form. The [Go installation guide](https://halogenhq.dev/go/docs/0.x/getting-started/installation) registers the panel and the renderer.

## License

[MIT](LICENSE).
