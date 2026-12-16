<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="art/halogen-dark.svg">
    <img alt="Halogen" height="64" src="art/halogen-light.svg">
  </picture>
</h1>

Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.

[![crates.io](https://img.shields.io/crates/v/halogen)](https://crates.io/crates/halogen) [![docs.rs](https://img.shields.io/docsrs/halogen)](https://docs.rs/halogen) [![npm](https://img.shields.io/npm/v/@halogenhq/react)](https://www.npmjs.com/package/@halogenhq/react) [![MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE.md)

[Docs](https://halogenhq.dev/docs) · [Demo](https://demo.halogenhq.dev) · [Changelog](CHANGELOG.md) · [Discussions](https://github.com/halogenhq/halogen/discussions)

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

## Features

The Rust edition includes:

- Resources declared over typed model columns.
- Policies guarding every read and write.
- Forms with server validation and relationship fields.
- Tables with search, sorting, filters and bulk actions.
- Infolists for read-only record views.
- Typed actions with confirmation forms and queued execution.
- Dashboards with stats, charts and table widgets.
- Toasts and database notifications.
- Multiple panels with their own access rules.
- Multi-tenancy with scoped records and tenant membership checks.
- CSV and Excel import and export.
- Realtime record updates and collaborative rich text.
- Plugins for reusable panel features.
- Themes, dark mode and translated interfaces.
- A testing kit for panel requests, policies and side effects.
- A prebuilt renderer that needs no Node process at runtime.

## Quick start

### Rust

Add Halogen to your Laravel Rust application:

```shell
cargo add halogen halogen-react
```

This excerpt from [Shop's quickstart](https://halogenhq.dev/rust/docs/0.x/getting-started/quickstart) uses Shop's `app` crate for its models and policy. It declares a required name and a searchable, sortable column.

```rust,standalone_crate
use app::models::{self, Product, ProductPolicy};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

#[halogen::resource(model = Product, policy = ProductPolicy)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).sortable().searchable(),))
    }
}

fn main() {}
```

Follow the [installation guide](https://halogenhq.dev/rust/docs/0.x/getting-started/installation) to register the renderer and the panel, set access and add the resource. Keep your model's other required fields in its form; the quickstart includes Shop's SKU, price and stock.

### Go

Add the development branch to your Laravel Go application:

```shell
go get halogenhq.dev/halogen@main
```

This excerpt from [Go Shop's products resource](go/examples/shop/admin/products.go) uses its `models` and `policies` packages, with Halogen's `form` and `table`. The panel's package declares `panels`, `Resource` and `Policy` once, for its user type. Builders take pointers to model fields.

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

Follow the [Go installation guide](https://halogenhq.dev/go/docs/main/getting-started/installation) to register the panel and the renderer. Keep the model's other required fields in its form. Go resolves the field pointers to columns when the panel registers, and returns every configuration error together.

## Requirements

- Rust 1.99 or later.
- Laravel Rust (`laravel-rust`) 0.3.
- Go 1.27 or later.
- Laravel Go (`go.laravel.com`) v0.3.0 or later.
- PostgreSQL, MySQL, MariaDB or SQLite.

The [compatibility reference](https://halogenhq.dev/rust/docs/0.x/getting-started/compatibility) lists the supported versions of each dependency and database.

## Status

Rust 0.3.0 is released on crates.io and npm. Minor releases before 1.0 may change public APIs, and each one has an [upgrade guide](https://halogenhq.dev/rust/docs/0.x/upgrade).

The Go edition is untagged until it matches Rust, and its docs follow the development branch. Use a commit's pseudo-version while developing.

Halogen takes its naming and coverage from [Filament](https://filamentphp.com), and Filament is the PHP option if that's where you're building.

## Contributing

Read [CONTRIBUTING.md](.github/CONTRIBUTING.md) for bugs, feature proposals and pull requests. Questions go to [GitHub Discussions](https://github.com/halogenhq/halogen/discussions).

## Security

Report vulnerabilities privately through the process in [SECURITY.md](SECURITY.md).

## License

Halogen is licensed under [MIT](LICENSE.md).
