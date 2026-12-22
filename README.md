<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="art/halogen-dark.svg">
    <img alt="Halogen" height="64" src="art/halogen-light.svg">
  </picture>
</h1>

Open-source admin panels for Laravel.

Bind a resource to a model and use policies to decide who can see and edit its records. Halogen runs on Laravel Rust and Laravel Go, and Laravel PHP is next on the [roadmap](roadmap/README.md).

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

In [Shop](rust/examples/shop/README.md), the team manages products by category, price and status. A resource defines the form fields and table columns. The policy controls access to the catalog and its records. The panel sends the schema and authorized data through Inertia to the embedded React renderer.

Both languages include record actions, dashboards, notifications, imports, exports, tenant panels and plugins. You can serve the panel without a frontend build. Try the [magazine demo](https://demo.halogenhq.dev) or build the store in [Rust](https://halogenhq.dev/rust/docs/0.x/tutorial/catalog) or [Go](https://halogenhq.dev/go/docs/0.x/tutorial/catalog).

## Quick start

### Rust

Install the panel and renderer in a Laravel Rust application of the version under [Requirements](#requirements).

```shell
cargo add halogen halogen-react
```

[Register the command provider](https://halogenhq.dev/rust/docs/0.x/getting-started/installation#add-the-dependencies-and-command-provider) and run `laravel halogen:install`. Replace the provider with `admin::panel()`. The generated panel calls `.renderer::<halogen_react::React>()`.

Here the required input and the searchable, sortable column use `Product::name` from [Shop's product model](rust/examples/shop/src/models/product.rs). `ProductPolicy` controls access.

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

Add `.resource::<ProductResource>()` to the panel. The [quickstart](https://halogenhq.dev/rust/docs/0.x/getting-started/quickstart) covers the other required fields, including SKU, price and stock.

### Go

Install the module in a Laravel Go application of the version under [Requirements](#requirements).

```shell
go get halogenhq.dev/halogen@latest
```

Register `halogenhq.dev/halogen/console` with `console.New[models.User]()` in `Packages` in `bootstrap/app.go`. Run `go mod tidy` to resolve the command package's dependencies. Run `laravel halogen:install --renderer halogenhq.dev/halogen/react`, add `admin.Panel()` alongside the commands and run `go mod tidy` again.

[Go Shop's panel](go/examples/shop/admin/panel.go) declares `panels`, `Resource` and `Policy` for its user type. Both builders take a pointer to the product's name.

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

List `Products()` in the panel's `Resources`. See the [complete resource](go/examples/shop/admin/products.go) for the other fields. The [installation guide](https://halogenhq.dev/go/docs/0.x/getting-started/installation) covers registration and sign-in.

## Resource builders

Look up the Rust builders below or find the constructors in the [Go packages](https://pkg.go.dev/halogenhq.dev/halogen). `Select::tree` builds a `TreeSelect`. Editable columns save through the corresponding form fields.

| Fields | `halogen::form` |
|---|---|
| Text and code | `TextInput`, `Textarea`, `OneTimeCodeInput`, `RichEditor`, `MarkdownEditor`, `CodeEditor` |
| Choices | `Select`, `TreeSelect`, `MorphToSelect`, `Radio`, `CheckboxList`, `ToggleButtons` |
| Flags | `Checkbox`, `Toggle` |
| Dates and times | `DatePicker`, `DateTimePicker`, `DateRangePicker`, `TimePicker` |
| Other values | `ColorPicker`, `IconPicker`, `Slider`, `Hidden`, `FileUpload` |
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

Each Halogen minor runs on one Laravel minor, the same in Rust and Go.

| Halogen | Laravel | Rust | Go |
|---|---|---|---|
| 0.6, on `main` until its release | 0.5 | 1.99 or later | 1.27 or later |
| 0.5 | 0.4 | 1.99 or later | 1.27 or later |

Your application supplies a PostgreSQL, MySQL, MariaDB or SQLite driver.

Before upgrading, check the [support policy](https://halogenhq.dev/rust/docs/0.x/prologue/support-policy#laravel-versions) and the requirements for [Rust](https://halogenhq.dev/rust/docs/0.x/getting-started/installation#requirements) or [Go](https://halogenhq.dev/go/docs/0.x/getting-started/installation#requirements).

## Contributing

See [Contributing](.github/CONTRIBUTING.md) for bug reports, proposals and pull requests. For help using Halogen, ask in [Discussions](https://github.com/halogenhq/halogen/discussions).

## Security

[Report vulnerabilities privately](.github/SECURITY.md).

## License

[MIT](LICENSE.md)
