# halogen-macros

The procedural macros of [Halogen](https://crates.io/crates/halogen), an admin panel framework for [Laravel for Rust](https://laravel.com/rust).

Don't depend on this crate directly. Add `halogen` and use the macros through it, as `#[halogen::resource]`. The generated code names `halogen`'s items, and this crate is released with `halogen` under the same version.

`#[halogen::resource(model = Post, policy = PostPolicy)]` turns an `impl` block with `form` and `table` functions into a panel resource: the list, create, edit and delete endpoints, authorized by the policy, with typed writes through the model's own setters. The [resources guide](https://github.com/halogenhq/halogen/blob/main/crates/halogen/docs/resources.md) shows how to use it.

## License

Halogen is open-source software licensed under the [MIT license](LICENSE.md).
