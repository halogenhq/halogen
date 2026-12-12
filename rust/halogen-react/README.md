# halogen-react

[![crates.io](https://img.shields.io/crates/v/halogen-react)](https://crates.io/crates/halogen-react) [![docs.rs](https://img.shields.io/docsrs/halogen-react)](https://docs.rs/halogen-react)

Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.

This crate embeds the bundle built by `@halogenhq/react`. Its `React` type implements `halogen::Renderer`, so your application binary serves the panel without a Node process.

## Install

```shell
cargo add halogen halogen-react
```

## Example

Choose the renderer when building your panel. This uses Shop's user and access policy:

```rust
use app::models::User;
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen_react::React;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).renderer::<React>()
}
```

Follow the [installation guide](https://halogenhq.dev/rust/docs/0.x/getting-started/installation) for registration. Read [schema and renderers](https://halogenhq.dev/rust/docs/main/concepts/schema-and-renderers) for the rendering contract.

## License

[MIT](LICENSE.md).
