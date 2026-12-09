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

> **Status:** a preview. The 0.x releases may change the public API from one minor version to the next, as the [upgrade guide](crates/halogen/docs/upgrade.md) describes, and the [roadmap](docs/roadmap/README.md) lists what comes before 1.0.

```shell
cargo add halogen --features database
cargo add halogen-react
```

A panel is Rust code. Its resources are fluent builders bound to your models' typed columns, so a field on a column that doesn't exist, or a `Toggle` on a text column, fails to compile. The builders produce a versioned JSON schema, which reaches the browser as Inertia props, and the panel's renderer draws it there. Halogen's renderer is React, from the `halogen-react` crate, which embeds the prebuilt bundle so that your binary serves it. The panel needs no Node, no Vite config and no frontend code in your application.

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput, Toggle};
use halogen::table::{IconColumn, Table, TextColumn};
use halogen::Panel;
use halogen_react::React;

use crate::models::{Post, PostPolicy, User};
use crate::policies::AdminPolicy;

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            Toggle::new(Post::published),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((
            TextColumn::new(Post::title).sortable().searchable(),
            IconColumn::new(Post::published).boolean(),
        ))
    }
}

/// The panel, a service provider that `src/app.rs` adds with `providers.add(admin::panel())`.
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<PostResource>()
}
# fn main() {}
```

`PostPolicy` authorizes every read and write of the resource. The macro calls its methods directly, so a missing one is a compile error. Writes go through the model's own setters, so your model's hooks and events run, and each page receives only the attributes it shows. Before a release, `laravel halogen:doctor` compares your resources with the database's tables and flags the defaults that are unsafe outside local development.

For what Halogen doesn't draw, such as a map or a calendar, you write a component of your own: for the panel's renderer, or as a standard custom element that any renderer hosts. A Rust struct types its props, and both sides read that one definition.

## Documentation

The documentation is Markdown in [`crates/halogen/docs`](crates/halogen/docs/README.md). It ships inside the crate, so the copy in your Cargo registry matches the version you compile against, and CI compiles every code sample in it as a doctest of the reference app.

- [Installation](crates/halogen/docs/installation.md), [Resources](crates/halogen/docs/resources.md) and [Panel configuration](crates/halogen/docs/panel.md)
- [Fields](crates/halogen/docs/fields.md), [Columns](crates/halogen/docs/columns.md), [Filters](crates/halogen/docs/filters.md), [Actions](crates/halogen/docs/actions.md), [Entries](crates/halogen/docs/entries.md), [Plugins](crates/halogen/docs/plugins.md) and [Renderers](crates/halogen/docs/renderers.md)
- [Security](crates/halogen/docs/security.md), [Testing](crates/halogen/docs/testing.md) and [Deployment](crates/halogen/docs/deployment.md)
- [Upgrade guide](crates/halogen/docs/upgrade.md) and [Version support](crates/halogen/docs/version-support.md)
- [Contributing](crates/halogen/docs/contributing.md) and [Halogen and its alternatives](crates/halogen/docs/positioning.md)

The reference app is [The Forge](https://github.com/halogenhq/demo), in its own repository and checked out here as the submodule `examples/demo`: a software magazine whose newsroom, events and audience use every feature where the magazine needs it. Its coverage map links each feature to the page that documents it, and [demo.halogenhq.dev](https://demo.halogenhq.dev) runs it with a test account filled in.

## Requirements

- A Laravel for Rust application on `laravel-rust` 0.3.0 or later, below 0.4, with a database driver feature, which Halogen's `database` feature builds on for JSON columns. Halogen is tested on PostgreSQL, MySQL, MariaDB and SQLite.
- Rust 1.99 or later.
- Node only for frontend code of your own, such as a custom theme or components written in TypeScript, which import `@halogenhq/react` and `@halogenhq/core` from npm. The panel itself needs none.

## Security

Report a vulnerability privately, as [`SECURITY.md`](SECURITY.md) describes. The [security guide](crates/halogen/docs/security.md) covers what the panel protects by default and what remains your application's job.

## License

Halogen is open-source software licensed under the [MIT license](LICENSE.md).
