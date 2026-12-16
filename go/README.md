# halogenhq.dev/halogen

[![Version](https://img.shields.io/badge/version-untagged-lightgrey)](https://github.com/halogenhq/halogen/tree/main/go) [![Go Reference](https://pkg.go.dev/badge/halogenhq.dev/halogen.svg)](https://pkg.go.dev/halogenhq.dev/halogen)

Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.

This module is the Laravel Go edition: the panel, the resource builders and the request handlers. Builders bind to pointers into your model's fields, resolved to columns when the panel registers. Policies guard every record before the panel sends its schema through Inertia to the renderer. The React renderer, `halogenhq.dev/halogen/react`, serves its prebuilt bundle without a Node process.

## Install

```shell
go get halogenhq.dev/halogen/console@main
```

The Go edition is untagged until it matches the Rust edition. Pin the resolved pseudo-version for repeatable builds; the [support policy](https://halogenhq.dev/docs/main/shared/support-policy) describes how it joins tagged releases.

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

Keep the model's other required fields in its form. The [Go installation guide](https://halogenhq.dev/go/docs/main/getting-started/installation) registers the panel and the renderer.

## License

[MIT](LICENSE).
