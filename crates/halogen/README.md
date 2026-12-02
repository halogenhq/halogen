# Halogen

Halogen is an admin panel framework for [Laravel for Rust](https://laravel.com/rust), in the spirit of [Filament](https://filamentphp.com): "Filament, but type-safe and a real SPA".

You declare resources in Rust with fluent builders bound to your models' typed columns. The builders produce a versioned JSON schema, sent as Inertia props, and a prebuilt React bundle embedded in this crate renders it. Your application needs no Node and no frontend code for the panel.

```rust
use halogen::form::{Form, Toggle, TextInput};
use halogen::table::{BooleanColumn, Table, TextColumn};

use crate::models::{Post, PostPolicy};

#[halogen::resource(model = Post, policy = PostPolicy)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.schema((
            TextInput::new(Post::title).required().max_length(255),
            Toggle::new(Post::published),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((
            TextColumn::new(Post::title).sortable().searchable(),
            BooleanColumn::new(Post::published),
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

Halogen 0.1 has six form fields (`TextInput`, `Textarea`, `Toggle`, `Select`, `Select::relationship` and `DateTimePicker`), four table columns, two filters, search, sort, pagination, bulk delete and a login page, all authorized by your policies.

The [README on GitHub](https://github.com/halogenhq/halogen#readme) walks through installation, the panel and its policy, your first resource, what v0.1 can't do yet, and the versioning policy. [Getting started](https://github.com/halogenhq/halogen/blob/main/docs/getting-started.md) goes further.

## Versioning

Halogen follows Semantic Versioning, and a 0.x minor release may break your code. It depends on `laravel-rust` with a caret requirement from 0.1.2, and its schema carries its own version, `v`, which changes only when the schema's shape breaks.

## License

Halogen is open-source software licensed under the [MIT license](LICENSE.md).
