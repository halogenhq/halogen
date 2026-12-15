# halogen-react

[![crates.io](https://img.shields.io/crates/v/halogen-react)](https://crates.io/crates/halogen-react) [![docs.rs](https://img.shields.io/docsrs/halogen-react)](https://docs.rs/halogen-react)

Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.

This crate embeds the bundle that `@halogenhq/react` builds. Its `React` type implements `halogen::Renderer`, so your application binary serves the panel without a Node process.

## Install

```shell
cargo add halogen halogen-react
```

## Example

Choose the renderer when you build the panel. This uses Shop's user and its access policy:

```rust
use app::models::User;
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen_react::React;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).renderer::<React>()
}
```

Follow the [installation guide](https://halogenhq.dev/rust/docs/0.x/getting-started/installation) to register the panel. [Schema and renderers](https://halogenhq.dev/rust/docs/0.x/concepts/schema-and-renderers) explains the contract between the panel and its renderer.

## License

[MIT](LICENSE.md).
