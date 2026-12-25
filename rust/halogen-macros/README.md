# halogen-macros

[![crates.io](https://img.shields.io/crates/v/halogen-macros)](https://crates.io/crates/halogen-macros) [![docs.rs](https://img.shields.io/docsrs/halogen-macros)](https://docs.rs/halogen-macros)

The macros of [Halogen](https://crates.io/crates/halogen), open-source admin panels for Laravel.

You don't need to install this crate: `halogen` exports every macro, such as `#[halogen::resource]` and `#[derive(halogen::HasLabel)]`.

## Label an enum

```rust
use halogen::HasLabel;

#[derive(halogen_macros::HasLabel)]
enum ProductStatus {
    Draft,
    #[label("For sale")]
    Active,
}

assert_eq!(ProductStatus::Active.label(), "For sale");
```

The docs cover [resources](https://halogenhq.dev/rust/docs/0.x/resources) and [labels in a select](https://halogenhq.dev/rust/docs/0.x/forms/select#enum_options).

## License

[MIT](LICENSE.md)
