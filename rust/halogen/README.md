# halogen

[![crates.io](https://img.shields.io/crates/v/halogen)](https://crates.io/crates/halogen) [![docs.rs](https://img.shields.io/docsrs/halogen)](https://docs.rs/halogen)

Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.

This crate provides the Laravel Rust panel, its resource builders and its request handlers. Builders bind to typed model columns, and policies guard every read and write. The panel sends its schema through Inertia to the renderer you choose.

## Install

```shell
cargo add halogen
```

Add a renderer and register the panel with the [installation guide](https://halogenhq.dev/rust/docs/0.x/getting-started/installation).

## Example

This excerpt uses Shop's `app` crate for its models and policy. It declares a required product name and a searchable, sortable column.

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

Keep the model's other required fields in its form. The [quickstart](https://halogenhq.dev/rust/docs/0.x/getting-started/quickstart) includes Shop's SKU, price and stock.

## Releases

Rust 0.4.1 is released. Minor releases before 1.0 may change public APIs: read the [support policy](https://halogenhq.dev/docs/0.x/shared/support-policy) and the [upgrade guide](https://halogenhq.dev/rust/docs/0.x/upgrade) before you upgrade.

## License

[MIT](LICENSE.md).
