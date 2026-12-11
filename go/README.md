# halogenhq.dev/halogen

[![Version](https://img.shields.io/badge/version-untagged-lightgrey)](https://github.com/halogenhq/halogen/tree/main/go) [![Go Reference](https://pkg.go.dev/badge/halogenhq.dev/halogen.svg)](https://pkg.go.dev/halogenhq.dev/halogen)

Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.

This module provides the Laravel Go panel, resource builders and request handlers. Builders bind to pointers into your model's fields, resolved to columns at registration. Policies guard record access before the panel sends its schema through Inertia to the configured renderer.

## Install

```shell
go get halogenhq.dev/halogen@main
```

Go is in progress and untagged until it matches Rust. Use the resolved commit's pseudo-version for repeatable builds; the [support policy](https://halogenhq.dev/docs/main/shared/support-policy) describes tagged releases.

## Example

This excerpt from [Go Shop](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/admin/products.go) uses its `models` and `policies` packages, plus `halogenhq.dev/halogen`, `halogenhq.dev/halogen/form` and `halogenhq.dev/halogen/table`:

```go
func Products() *halogen.Resource[models.Product, models.User] {
	return halogen.NewResource[models.Product, models.User]().
		Policy(halogen.Policy[models.Product, models.User]{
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

Keep the model's other required fields in its form. Follow the [Go installation guide](https://halogenhq.dev/go/docs/main/getting-started/installation) to register the panel and renderer.

## License

[MIT](LICENSE).
