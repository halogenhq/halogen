# halogen-vue

[![crates.io](https://img.shields.io/crates/v/halogen-vue)](https://crates.io/crates/halogen-vue) [![docs.rs](https://img.shields.io/docsrs/halogen-vue)](https://docs.rs/halogen-vue)

Draws a [Halogen](https://crates.io/crates/halogen) panel with Vue. Halogen is open-source admin panels for Laravel.

The frontend is built into the crate, so your application serves the panel without Node.

## Install

```shell
cargo add halogen halogen-vue
```

## Use

Name the renderer when you build the panel:

```rust
use app::models::User;
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen_vue::Vue;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).renderer::<Vue>()
}
```

The [installation guide](https://halogenhq.dev/rust/docs/0.x/getting-started/installation) sets up the rest.

## License

[MIT](LICENSE.md)
