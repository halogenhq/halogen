# Halogen

Halogen is an admin panel framework for [Laravel for Rust](https://laravel.com/rust), in the spirit of [Filament](https://filamentphp.com): "Filament, but type-safe and a real SPA".

You declare a panel's resources in Rust, with fluent builders bound to your models' typed columns. The builders produce a versioned JSON schema, which reaches the browser as Inertia props, and the panel's renderer draws it there. This crate describes the panel and serves it, and names no frontend framework. The renderer comes from its own crate: [`halogen-react`](https://crates.io/crates/halogen-react) embeds the prebuilt React bundle, and the panel chooses it with `.renderer::<React>()`. Your application needs no Node and no frontend code for the panel.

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

## Features

- Typed form fields, layouts and conditions.
- Tables with search, sorting, filters, tabs and pagination.
- Typed actions, View pages, relation managers, imports and exports.
- A dashboard of widgets, schema and custom pages, database notifications and the auth pages.
- Plugins, whose components are written for the panel's renderer or as custom elements that every renderer hosts.
- Generators, test helpers, and `halogen:doctor`, which checks your tables and the panel's defaults before a release.

Your policies authorize all of it.

## Documentation

The documentation ships inside this crate, in its `docs/` directory, so the copy in your Cargo registry matches the version you compile against. Start with [Installation](https://github.com/halogenhq/halogen/blob/main/crates/halogen/docs/installation.md), or browse [the guide's index](https://github.com/halogenhq/halogen/blob/main/crates/halogen/docs/README.md).

## Versioning

Halogen follows Semantic Versioning, so before 1.0 a minor release may break your code. This crate, `halogen-react`, and Halogen's other crates and npm packages share one version. The panel refuses to boot with a renderer built for another schema version than its own. The schema carries a version of its own, `v`, which changes only when the schema's shape breaks. Halogen requires `laravel-rust` with a caret requirement from 0.2.0. The [version support policy](https://github.com/halogenhq/halogen/blob/main/crates/halogen/docs/version-support.md) has the details.

## License

Halogen is open-source software licensed under the [MIT license](LICENSE.md).
