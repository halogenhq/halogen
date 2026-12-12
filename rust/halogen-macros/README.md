# halogen-macros

[![crates.io](https://img.shields.io/crates/v/halogen-macros)](https://crates.io/crates/halogen-macros) [![docs.rs](https://img.shields.io/docsrs/halogen-macros)](https://docs.rs/halogen-macros)

Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.

This crate provides procedural macros for resources, pages, actions and typed inputs. Applications normally use the macros re-exported by `halogen`. Macro expansions use Halogen's runtime traits.

## Install

For direct macro imports, keep both crates on the same release:

```shell
cargo add halogen halogen-macros
```

## Example

Derive labels for product statuses:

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

Read the [resource guide](https://halogenhq.dev/rust/docs/0.x/resources) for resource declarations and [select enum choices](https://halogenhq.dev/rust/docs/0.x/forms/select#enum_options) for using labels in a form.

## License

[MIT](LICENSE.md).
