# Halogen

Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.

Declare resources, forms and tables alongside your models, and let your policies decide who can read or change each record. Halogen serves your panel through Inertia, with search, sorting and validation built into those declarations. Both editions share one design and one schema, with a prebuilt renderer that your application serves without a Node process.

[Docs](https://halogenhq.dev/docs) · [Demo](https://demo.halogenhq.dev) · [Changelog](CHANGELOG.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="art/orders-dark.webp">
  <img alt="A Halogen panel's orders list, with status tabs and their counts, a search, colored status badges, a Mark as shipped action on each row, bulk actions and pagination" src="art/orders-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="art/product-dark.webp">
  <img width="49%" alt="A product's edit form, in sections with a rich text editor, a money input and a side column for its status and category" src="art/product-light.webp">
</picture>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="art/dashboard-dark.webp">
  <img width="49%" alt="A dashboard of revenue, order and customer stats with trends and sparklines, a revenue chart and an orders by status chart" src="art/dashboard-light.webp">
</picture>

## Rust

Add Halogen to your Laravel Rust application:

```shell
cargo add halogen halogen-react
```

This excerpt from [Shop's quickstart](docs/rust/getting-started/quickstart.md) declares a required product name and a searchable, sortable column. The resource names its model and policy; the builders take typed columns.

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use crate::models::{Product, ProductPolicy};

#[halogen::resource(model = Product, policy = ProductPolicy)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }
    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).sortable().searchable(),))
    }
}
# fn main() {}
```

Follow the [installation guide](docs/rust/getting-started/installation.md) to register the renderer and panel, set access and add the resource. Keep your model's other required fields in its form; the quickstart includes Shop's SKU, price and stock.

## Go

Add the development branch to your Laravel Go application:

```shell
go get halogenhq.dev/halogen@main
```

The same declaration uses pointers to model fields. This excerpt from [Go Shop's products resource](go/examples/shop/admin/products.go) uses its `models` and `policies` packages, plus Halogen's `halogen`, `form` and `table` packages.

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

Follow the [installation guide](docs/go/getting-started/installation.md) to register the panel and renderer. Keep the model's other required fields in the form. Go resolves field pointers to columns when the panel registers and returns configuration errors together.

## Status

| Edition | Status |
|---|---|
| Rust | 0.2.0 is released on crates.io and npm. Minor releases before 1.0 may change public APIs. |
| Go | In progress and untagged until it matches Rust. Use a commit's pseudo-version while developing. |

Halogen takes its naming and coverage from [Filament](https://filamentphp.com), and Filament is the PHP option if that's where you're building.

Contributing: [Help with code, tests or documentation](docs/shared/contributing.md).
Security: [Report a vulnerability privately](SECURITY.md).
License: [MIT](LICENSE.md).
