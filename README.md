# Halogen

Halogen is an admin panel framework for the Laravel editions, [Laravel for Rust](https://laravel.com/rust) and Laravel for Go, in the spirit of [Filament](https://filamentphp.com): "Filament, but type-safe and a real SPA". You describe your back office in your application's language, and Halogen serves it as a single-page app: lists, forms, actions and dashboards, in light and dark mode. Both editions share one design, one wire contract and one renderer, so a panel looks and behaves the same whichever language serves it.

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

Try it on [the live demo](https://demo.halogenhq.dev).

> **Status:** a preview. The Rust edition is the one released: its 0.x releases may change the public API from one minor version to the next, as the [upgrade guides](docs/rust/upgrade/index.md) describe, and the [roadmap](roadmap/README.md) lists what comes before 1.0. The Go edition is a spike with one resource, which reaches the Rust edition's features after 1.0; [`go/README.md`](go/README.md) describes what it holds.

## Rust

```shell
cargo add halogen halogen-react
```

A panel is Rust code. Its resources are fluent builders bound to your models' typed columns, so a field on a column that doesn't exist, or a `Toggle` on a text column, fails to compile. The builders produce a versioned JSON schema, which reaches the browser as Inertia props, and the panel's renderer draws it there. Halogen's renderer is React, from the `halogen-react` crate, which embeds the prebuilt bundle so that your binary serves it. The panel needs no Node, no Vite config and no frontend code in your application.

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput, Toggle};
use halogen::table::{IconColumn, Table, TextColumn};
use halogen::Panel;
use halogen_react::React;

use crate::models::{Product, ProductPolicy, User};
use crate::policies::AdminPolicy;

#[halogen::resource(model = Product, policy = ProductPolicy, record_title_attribute = Product::name)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            Toggle::new(Product::featured),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).sortable().searchable(),
            IconColumn::new(Product::featured).boolean(),
        ))
    }
}

/// The panel, a service provider that `src/app.rs` adds with `providers.add(admin::panel())`.
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<ProductResource>()
}
# fn main() {}
```

`ProductPolicy` authorizes every read and write of the resource. The macro calls its methods directly, so a missing one is a compile error. Writes go through the model's own setters, so your model's hooks and events run, and each page receives only the attributes it shows. Before a release, `laravel halogen:doctor` compares your resources with the database's tables and flags the defaults that are unsafe outside local development.

For what Halogen doesn't draw, such as a map or a calendar, you write a component of your own: for the panel's renderer, or as a standard custom element that any renderer hosts. A Rust struct types its props, and both sides read that one definition.

## Go

The Go module is `halogenhq.dev/halogen`. A panel is a Laravel for Go package, which your application lists in `laravel.Options.Packages` beside its renderer, and its builders take pointers to your model's fields, so a field that doesn't exist fails to compile. The panel resolves each pointer to its column when it registers, and `Register` returns every mistake it finds, joined, so the application refuses to start rather than serve a broken page.

```go
func Products() *halogen.Resource[models.Product, models.User] {
	return halogen.NewResource[models.Product, models.User]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
		}).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable().Sortable())
		})
}

// In bootstrap/app.go:
laravel.Options{
	Packages: []laravel.Package{
		react.New(),
		halogen.NewPanel("admin", policies.ViewPanel()).
			Renderer(react.New()).
			Resources(Products()),
	},
}
```

The Go edition draws with the same React bundle, which `halogenhq.dev/halogen/react` embeds and serves as a package of its own, so a Go binary serves the panel with no Node either. It holds the products resource of Shop, the guide's store, with a text column, search, sorting and a create and edit form, held to Shop's smoke case for products on SQLite and PostgreSQL. Its module is untagged until it reaches the Rust edition's features, when it joins the product's version with tags such as `go/v1.3.0` beside `v1.3.0`.

## Documentation

Read the documentation at [halogenhq.dev](https://halogenhq.dev/docs), where you pick your edition, or its Markdown source in [`docs/`](docs/rust/getting-started/index.md), which is versioned with the code. It has two editions with the same sections, pages and headings, Rust's in `docs/rust` and Go's in `docs/go`, and a shared section, `docs/shared`, for what doesn't depend on the language, such as the schema and the HTTP API. The site serves each edition at `/<edition>/docs/<version>/…`, where `0.x` is the latest release and `main` the main branch, and the shared pages at `/docs/<version>/shared/…`. Every Rust sample of a shipped API compiles as a doctest of [Shop](rust/examples/shop/README.md), the store that the tutorial builds, and a sample of an API that the roadmap specifies carries its phase IDs in front matter and is ignored by rustdoc. A Go page is written once every section of it holds in Go, with its samples as regions of [Go Shop](go/examples/shop/README.md)'s files, which CI builds and tests; until then, [`docs/go/known-missing.json`](docs/go/known-missing.json) names the phase that writes it. Coding agents start at [llms.txt](https://halogenhq.dev/llms.txt), which links each edition's index of pages and its full text for each version, such as the [Rust edition's latest release](https://halogenhq.dev/llms.mdx/rust/docs/0.x/llms.txt), and read every page as Markdown.

- [Installation](docs/rust/getting-started/installation.md), [Resources](docs/rust/resources/index.md) and [Panel configuration](docs/rust/panels/configuration.md)
- [Fields](docs/rust/forms/field-basics.md), [Columns](docs/rust/tables/column-basics.md), [Filters](docs/rust/tables/filter-basics.md), [Actions](docs/rust/actions/index.md), [Entries](docs/rust/infolists/entry-basics.md), [Plugins](docs/rust/plugins/build.md) and [Renderers](docs/rust/concepts/schema-and-renderers.md)
- [Security](docs/rust/concepts/security.md), [Testing](docs/rust/testing/index.md) and [Deployment](docs/rust/deployment/deployment.md)
- [Upgrade guides](docs/rust/upgrade/index.md), [Requirements and compatibility](docs/rust/getting-started/compatibility.md) and [the release and support policy](docs/shared/support-policy.md)
- [Contributing](docs/rust/reference/contributing.md) and [Halogen and its alternatives](docs/rust/getting-started/alternatives.md)
- [The schema](docs/shared/schema.md), [the HTTP API](docs/shared/http-api.md) and [the glossary](docs/shared/glossary.md), shared by both editions

The reference app is [The Forge](rust/examples/demo/README.md), in `rust/examples/demo`: a software magazine whose newsroom, events and audience use every feature where the magazine needs it. Its coverage map links each feature to the page that documents it, and [demo.halogenhq.dev](https://demo.halogenhq.dev) runs it with a test account filled in.

## Repository

The repository holds one root per toolchain. The Rust crates and apps live in the Cargo workspace under [`rust/`](rust/Cargo.toml): `halogen`, `halogen-schema`, `halogen-macros` and `halogen-react`, with The Forge and Shop in `rust/examples`. The Go module lives in [`go/`](go/README.md), with its packages `halogen`, `form`, `table`, `schema`, `react`, `lang` and `halogentest`, and Go Shop in `go/examples/shop`. The npm packages (`@halogenhq/core`, `@halogenhq/react` and `@halogenhq/conformance`) live in [`packages/`](packages). Between them sit the [contract](contract/README.md), the JSON Schema files that say what a backend sends and a renderer reads, and [`conformance/`](conformance), the test data that every language runs: the frozen schema corpus, the builder parity cases and the HTTP cases. The documentation is in [`docs/`](docs) and the roadmap in [`roadmap/`](roadmap/README.md). Cargo runs in `rust/`, Go in `go/` and npm at the repository's root, as the [contributing guide](docs/rust/reference/contributing.md) describes.

## Requirements

For the Rust edition:

- A Laravel for Rust application on `laravel-rust` 0.3.0 or later, below 0.4, with a database driver feature, which completes the `database` feature that Halogen enables. Halogen is tested on PostgreSQL, MySQL, MariaDB and SQLite.
- Rust 1.99 or later.

For the Go edition:

- A Laravel for Go application on `go.laravel.com` 0.3.0 or later, with the database driver your application registers in `laravel.Options.Drivers`. The spike is tested on SQLite and PostgreSQL.
- Go 1.27 or later.

In both, Node only for frontend code of your own, such as a custom theme or components written in TypeScript, which import `@halogenhq/react` and `@halogenhq/core` from npm. The panel itself needs none.

## Security

Report a vulnerability privately, as [`SECURITY.md`](SECURITY.md) describes. The [security guide](docs/rust/concepts/security.md) covers what the panel protects by default and what remains your application's job.

## License

Halogen is open-source software licensed under the [MIT license](LICENSE.md).
