# halogen-macros

The procedural macros of [Halogen](https://crates.io/crates/halogen), an admin panel framework for [Laravel for Rust](https://laravel.com/rust).

Don't depend on this crate directly: add `halogen` and use the macros through it, as `#[halogen::resource]`. The generated code names `halogen`'s items, and this crate is released with `halogen` under the same version.

The attribute macros turn Rust declarations into panel code. `#[halogen::resource(model = Post, policy = PostPolicy)]` turns an `impl` block with `form` and `table` functions into a resource, with list, create, edit and delete endpoints that the policy authorizes and typed writes through the model's own setters. `#[halogen::page]`, `#[halogen::relation_manager]` and `#[halogen::database_notification]` do the same for schema pages, relation managers and the notifications' model. The derives `Action`, `Input`, `Blocks`, `HasLabel` and `HasOptions` implement Halogen's traits for actions, typed input, builder blocks and enums.

The [resources guide](https://github.com/halogenhq/halogen/blob/main/crates/halogen/docs/resources.md) shows how to use them.

## License

Halogen is open-source software licensed under the [MIT license](LICENSE.md).
