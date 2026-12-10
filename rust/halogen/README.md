# Halogen

Halogen is an admin panel framework for [Laravel for Rust](https://laravel.com/rust), in the spirit of [Filament](https://filamentphp.com): "Filament, but type-safe and a real SPA".

You declare a panel's resources in Rust, with fluent builders bound to your models' typed columns. The builders produce a versioned JSON schema, which reaches the browser as Inertia props, and the panel's renderer draws it there. This crate describes the panel and serves it, and names no frontend framework. The renderer comes from its own crate: [`halogen-react`](https://crates.io/crates/halogen-react) embeds the prebuilt React bundle, and the panel chooses it with `.renderer::<React>()`. Your application needs no Node and no frontend code for the panel.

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

## Features

- Typed form fields, layouts and conditions.
- Tables with search, sorting, filters, tabs and pagination.
- Typed actions, View pages, relation managers, imports and exports.
- A dashboard of widgets, schema and custom pages, database notifications and the auth pages.
- Plugins, whose components are written for the panel's renderer or as custom elements that every renderer hosts.
- Generators, test helpers, and `halogen:doctor`, which checks your tables and the panel's defaults before a release.

Your policies authorize all of it.

## Documentation

Read the documentation at [halogenhq.dev](https://halogenhq.dev/docs/getting-started/index). Start with [Installation](https://halogenhq.dev/docs/getting-started/installation), then follow the tutorial that builds Shop. The Markdown source lives in top-level `docs/` in the repository, versioned with the code. Coding agents use the same pages through [llms.txt](https://halogenhq.dev/llms.txt) and each page's `.md` URL. Select the version resolved in your `Cargo.lock`.


## Versioning

Halogen follows Semantic Versioning, so before 1.0 a minor release may break your code. This crate, `halogen-react`, and Halogen's other crates and npm packages share one version. The panel refuses to boot with a renderer built for another schema version than its own. The schema carries a version of its own, `v`, which changes only when the schema's shape breaks. Halogen requires `laravel-rust` with a caret requirement from 0.3.0. The [version support policy](https://halogenhq.dev/docs/project/versions) has the details.

## License

Halogen is open-source software licensed under the [MIT license](LICENSE.md).
