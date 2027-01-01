# halogen

[![crates.io](https://img.shields.io/crates/v/halogen)](https://crates.io/crates/halogen) [![docs.rs](https://img.shields.io/docsrs/halogen)](https://docs.rs/halogen)

**Open-source admin panels for Laravel.** This crate is for Laravel Rust.

Describe a form and a table for a model. Halogen gives you the pages, and your policies decide who can use them. There is no frontend to build.

[Documentation](https://halogenhq.dev/rust/docs) · [Demo](https://demo.halogenhq.dev) · [Plugins](https://halogenhq.dev/plugins)

## Install

```shell
cargo add halogen halogen-react
```

`halogen-react` draws the panel with React. Use `halogen-vue` or `halogen-svelte` for another renderer. The [installation guide](https://halogenhq.dev/rust/docs/0.x/getting-started/installation) takes you to your first login.

## A resource

A resource describes one model: its form and its table.

```rust,standalone_crate
use app::models::{self, Product, ProductPolicy};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

#[halogen::resource(model = Product, policy = ProductPolicy)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required().max_length(255)])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name).sortable().searchable()])
    }
}

fn main() {}
```

Every field and column is a column of your model, so a wrong name doesn't compile. The policy decides who can open the list and who can save.

The [quickstart](https://halogenhq.dev/rust/docs/0.x/getting-started/quickstart) builds a whole resource, with a test. Each field and column has a page under [Forms](https://halogenhq.dev/rust/docs/0.x/forms) and [Tables](https://halogenhq.dev/rust/docs/0.x/tables).

## Upgrade

Each Halogen minor runs on one Laravel minor, and a minor may change the public API before 1.0. Read the [upgrade guide](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade) first.

## License

[MIT](LICENSE.md)
