<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="art/halogen-dark.svg">
    <img alt="Halogen" height="64" src="art/halogen-light.svg">
  </picture>
</h1>

Open-source admin panels for Laravel.

Declare a resource against a model, give it a policy and choose how the team sees and edits its records. Halogen runs on Laravel Rust and Laravel Go, and Laravel PHP is next on the [roadmap](roadmap/README.md).

[![crates.io](https://img.shields.io/crates/v/halogen)](https://crates.io/crates/halogen) [![docs.rs](https://img.shields.io/docsrs/halogen)](https://docs.rs/halogen) [![npm](https://img.shields.io/npm/v/@halogenhq/react)](https://www.npmjs.com/package/@halogenhq/react) [![MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE.md)

[Docs](https://halogenhq.dev/docs) · [Demo](https://demo.halogenhq.dev) · [Changelog](CHANGELOG.md) · [Discussions](https://github.com/halogenhq/halogen/discussions)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="art/orders-dark.webp">
  <img alt="A Halogen panel's orders list, with status tabs and their counts, colored status badges, a Mark as shipped action on each row, two rows selected with their bulk actions, and pagination" src="art/orders-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="art/product-dark.webp">
  <img width="49%" alt="A product's edit form, with a content language switch, a rich text editor and a side column for its status and category" src="art/product-light.webp">
</picture>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="art/dashboard-dark.webp">
  <img width="49%" alt="A dashboard of revenue, order and customer stats with trends and sparklines, a revenue chart and an orders by status chart" src="art/dashboard-light.webp">
</picture>

## How a resource works

In [Shop](rust/examples/shop/README.md), a product has a category, a price and a status. The resource binds form fields and table columns to the model. A policy decides who can read the catalog and who can change it. The panel sends the schema and authorized data through Inertia to the embedded React renderer.

Both languages support record actions, dashboards, notifications, imports and exports, tenant panels and plugins. The renderer ships with the backend, so serving a panel needs no frontend build. Explore the [magazine demo](https://demo.halogenhq.dev) or follow the store tutorial in [Rust](https://halogenhq.dev/rust/docs/0.x/tutorial) or [Go](https://halogenhq.dev/go/docs/main/tutorial).

## Quick start

### Rust

In a Laravel Rust application, install the panel and renderer.

```shell
cargo add halogen halogen-react
```

[Register the command provider](https://halogenhq.dev/rust/docs/0.x/getting-started/installation), run `laravel halogen:install` and register `admin::panel()` in its place. The generated panel selects the renderer with `.renderer::<halogen_react::React>()`.

This excerpt uses [Shop's product model and policy](rust/examples/shop/src/models/product.rs). A required field and a sortable, searchable column both refer to `Product::name`.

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

Register `.resource::<ProductResource>()` on the panel. Follow the [quickstart](https://halogenhq.dev/rust/docs/0.x/getting-started/quickstart) for the remaining required fields, including the SKU, price and stock.

### Go

Install the development branch in a Laravel Go application.

```shell
go get halogenhq.dev/halogen/console@main
```

Add `console.New[models.User]()` to `Packages` in `bootstrap/app.go`. Run `laravel halogen:install --renderer halogenhq.dev/halogen/react`, add `admin.Panel()` beside the command package and run `go mod tidy`.

[Go Shop's panel](go/examples/shop/admin/panel.go) declares `panels`, `Resource` and `Policy` for the team member's user type. This excerpt binds the same field and column with pointers to a product's name.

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

Add `Products()` to the panel's `Resources`. Use the [full product resource](go/examples/shop/admin/products.go) for the remaining fields and the [installation guide](https://halogenhq.dev/go/docs/main/getting-started/installation) to check registration and sign in.

## Resource builders

These tables use the Rust builder names. See the [Go package map](https://halogenhq.dev/go/docs/main/reference/server-api) for the corresponding constructors. `Select::tree` creates a `TreeSelect`. Editable columns write through their form fields.

| Fields | `halogen::form` |
|---|---|
| Text and code | `TextInput`, `Textarea`, `OneTimeCodeInput`, `RichEditor`, `MarkdownEditor`, `CodeEditor` |
| Choices | `Select`, `TreeSelect`, `MorphToSelect`, `Radio`, `CheckboxList`, `ToggleButtons` |
| Flags | `Checkbox`, `Toggle` |
| Dates and times | `DatePicker`, `DateTimePicker`, `DateRangePicker`, `TimePicker` |
| Other values | `ColorPicker`, `Slider`, `Hidden`, `FileUpload` |
| Collections | `TagsInput`, `KeyValue`, `Repeater`, `Builder` |

| Columns | `halogen::table` |
|---|---|
| Display | `TextColumn`, `IconColumn`, `ImageColumn`, `ColorColumn` |
| Inline edits | `CheckboxColumn`, `ToggleColumn`, `SelectColumn`, `TextInputColumn` |

| Filters | `halogen::table` |
|---|---|
| Values | `SelectFilter`, `TernaryFilter`, `DateFilter` |
| Record state | `TrashedFilter`, `UntranslatedFilter` |
| Queries | `QueryFilter`, `QueryBuilder` |
| Custom input | `HostFilter` |

## Requirements

Use Rust 1.99 or later or Go 1.27 or later with the matching Laravel minor. Halogen 0.4 uses Laravel 0.4. The application supplies the driver for PostgreSQL, MySQL, MariaDB or SQLite. Check the [support policy](https://halogenhq.dev/docs/main/shared/support-policy#laravel-versions) and [compatibility reference](https://halogenhq.dev/rust/docs/0.x/getting-started/compatibility) before upgrading.

## Contributing

[Contributing](.github/CONTRIBUTING.md) covers bug reports, proposals and pull requests. Ask usage questions in [Discussions](https://github.com/halogenhq/halogen/discussions).

## Security

[Report vulnerabilities privately](SECURITY.md).

## License

[MIT](LICENSE.md)
