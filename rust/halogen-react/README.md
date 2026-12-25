# halogen-react

[![crates.io](https://img.shields.io/crates/v/halogen-react)](https://crates.io/crates/halogen-react) [![docs.rs](https://img.shields.io/docsrs/halogen-react)](https://docs.rs/halogen-react)

Draws a [Halogen](https://crates.io/crates/halogen) panel with React. Halogen is open-source admin panels for Laravel.

The frontend is built into the crate, so your application serves the panel without Node.

## Install

```shell
cargo add halogen halogen-react
```

## Use

Name the renderer when you build the panel:

```rust
use app::models::User;
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen_react::React;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).renderer::<React>()
}
```

The [installation guide](https://halogenhq.dev/rust/docs/0.x/getting-started/installation) sets up the rest.

## License

[MIT](LICENSE.md)
