# halogen-svelte

[![crates.io](https://img.shields.io/crates/v/halogen-svelte)](https://crates.io/crates/halogen-svelte) [![docs.rs](https://img.shields.io/docsrs/halogen-svelte)](https://docs.rs/halogen-svelte)

Draws a [Halogen](https://crates.io/crates/halogen) panel with Svelte. Halogen is open-source admin panels for Laravel.

The frontend is built into the crate, so your application serves the panel without Node.

## Install

```shell
cargo add halogen halogen-svelte
```

## Use

Name the renderer when you build the panel:

```rust
use app::models::User;
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen_svelte::Svelte;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).renderer::<Svelte>()
}
```

The [installation guide](https://halogenhq.dev/rust/docs/0.x/getting-started/installation) sets up the rest.

## License

[MIT](LICENSE.md)
