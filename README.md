# Halogen

Halogen is an admin panel framework for [Laravel for Rust](https://laravel.com/rust), in the spirit of [Filament](https://filamentphp.com): "Filament, but type-safe and a real SPA". You describe your back office in Rust, and Halogen serves it as a single-page app: lists, forms, actions and dashboards, in light and dark mode.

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

> **Status:** a preview. The 0.x releases may change the public API from one minor version to the next, as the [upgrade guide](docs/rust/upgrade/0-2.md) describes, and the [roadmap](roadmap/README.md) lists what comes before 1.0.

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

## Documentation

Read the documentation at [halogenhq.dev](https://halogenhq.dev/docs/getting-started/index), or its Markdown source in [`docs/`](docs/rust/getting-started/index.md). The pages are versioned with the code. Every Rust sample of a shipped API compiles as a doctest of [Shop](rust/examples/shop/README.md), the store that the tutorial builds. Samples of APIs specified by the roadmap carry their phase IDs in front matter and are ignored by rustdoc. Coding agents read the same pages through [llms.txt](https://halogenhq.dev/llms.txt) and per-page Markdown.

- [Installation](docs/rust/getting-started/installation.md), [Resources](docs/rust/resources/index.md) and [Panel configuration](docs/rust/panels/index.md)
- [Fields](docs/rust/forms/index.md), [Columns](docs/rust/tables/index.md), [Filters](docs/rust/tables/index.md), [Actions](docs/rust/actions/index.md), [Entries](docs/rust/infolists/index.md), [Plugins](docs/rust/plugins/build.md) and [Renderers](docs/rust/concepts/schema-and-renderers.md)
- [Security](docs/rust/concepts/security.md), [Testing](docs/rust/testing/index.md) and [Deployment](docs/rust/deployment/deployment.md)
- [Upgrade guide](docs/rust/upgrade/0-2.md) and [Version support](docs/rust/getting-started/compatibility.md)
- [Contributing](docs/rust/reference/contributing.md) and [Halogen and its alternatives](docs/rust/getting-started/alternatives.md)

The reference app is [The Forge](rust/examples/demo/README.md), in `rust/examples/demo`: a software magazine whose newsroom, events and audience use every feature where the magazine needs it. Its coverage map links each feature to the page that documents it, and [demo.halogenhq.dev](https://demo.halogenhq.dev) runs it with a test account filled in.

## Repository

The Rust crates and apps live in the Cargo workspace under [`rust/`](rust/Cargo.toml): `halogen`, `halogen-schema`, `halogen-macros` and `halogen-react`, with The Forge and Shop in `rust/examples`. The npm packages (`@halogenhq/core`, `@halogenhq/react` and `@halogenhq/conformance`) live in [`packages/`](packages), the documentation in [`docs/`](docs) and the roadmap in [`roadmap/`](roadmap/README.md). Cargo runs in `rust/` and npm at the repository's root, as the [contributing guide](docs/rust/reference/contributing.md) describes.

## Requirements

- A Laravel for Rust application on `laravel-rust` 0.3.0 or later, below 0.4, with a database driver feature, which completes the `database` feature that Halogen enables. Halogen is tested on PostgreSQL, MySQL, MariaDB and SQLite.
- Rust 1.99 or later.
- Node only for frontend code of your own, such as a custom theme or components written in TypeScript, which import `@halogenhq/react` and `@halogenhq/core` from npm. The panel itself needs none.

## Security

Report a vulnerability privately, as [`SECURITY.md`](SECURITY.md) describes. The [security guide](docs/rust/concepts/security.md) covers what the panel protects by default and what remains your application's job.

## License

Halogen is open-source software licensed under the [MIT license](LICENSE.md).
