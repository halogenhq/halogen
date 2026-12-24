# halogen-svelte

[![crates.io](https://img.shields.io/crates/v/halogen-svelte)](https://crates.io/crates/halogen-svelte) [![docs.rs](https://img.shields.io/docsrs/halogen-svelte)](https://docs.rs/halogen-svelte)

Svelte renderer for Halogen, open-source admin panels for Laravel.

This crate embeds the bundle that `@halogenhq/svelte` builds. Its `Svelte` type implements `halogen::Renderer`, so your application binary serves the panel without a Node process.

## Install

```shell
cargo add halogen halogen-svelte
```

## Example

Choose the renderer when you build the panel. This uses Shop's user and its access policy:

```rust
use app::models::User;
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen_svelte::Svelte;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).renderer::<Svelte>()
}
```

Follow the [installation guide](https://halogenhq.dev/rust/docs/0.x/getting-started/installation) to register the panel. [Schema and renderers](https://halogenhq.dev/rust/docs/0.x/getting-started/how-it-works#schema-and-renderers) explains the contract between the panel and its renderer.

## License

[MIT](LICENSE.md).
