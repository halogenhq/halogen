# Halogen

Halogen is an admin panel framework for [Laravel for Rust](https://laravel.com/rust), in the spirit of [Filament](https://filamentphp.com): "Filament, but type-safe and a real SPA".

You declare resources in Rust with fluent builders bound to your models' typed columns. The builders produce a versioned JSON schema, sent as Inertia props, and a prebuilt React bundle embedded in this crate renders it. Your application needs no Node and no frontend code for the panel.

```rust
use halogen::form::{Form, TextInput, Toggle};
use halogen::table::{IconColumn, Table, TextColumn};

use crate::models::{Post, PostPolicy};

#[halogen::resource(model = Post, policy = PostPolicy)]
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
```

Mount it with a panel, registered as a service provider in `src/app.rs`:

```rust
Application::configure()
    // ..
    .with_providers(|providers| {
        providers.add(Panel::new(AdminPolicy::view_panel).resource(PostResource::new()));
    })
```

Halogen has text, number, choice, toggle, date and hidden fields, sections and grids, fields that show, hide, require or disable themselves on the form's values, tables with search, sort, filters, pagination and bulk delete, a login page and test helpers, all authorized by your policies.

The [README on GitHub](https://github.com/halogenhq/halogen#readme) walks through installation, the panel and its policy, your first resource, what Halogen can't do yet, and the versioning policy. [Getting started](https://github.com/halogenhq/halogen/blob/main/docs/getting-started.md) goes further, and [Testing](https://github.com/halogenhq/halogen/blob/main/docs/testing.md) shows how to test a panel.

## Versioning

Halogen will follow Semantic Versioning from its first release, and a 0.x minor release may break your code. It depends on `laravel-rust` with a caret requirement from 0.2.0, and its schema carries its own version, `v`, which changes only when the schema's shape breaks.

## License

Halogen is open-source software licensed under the [MIT license](LICENSE.md).
