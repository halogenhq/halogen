# halogen-react

The React renderer of [Halogen](https://crates.io/crates/halogen), an admin panel framework for [Laravel for Rust](https://laravel.com/rust).

Halogen describes a panel as a versioned schema, and a renderer draws that schema in the browser. This crate embeds the bundle that `@halogenhq/react` builds, with React 19, Inertia's React adapter and shadcn's components on UI SDK, and implements `halogen::Renderer` for `React`. Your application serves the panel from the binary, with no Node and no frontend build.

Add it beside `halogen`, and choose it on the panel:

```rust
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).renderer::<React>()
}
```

Before the application has a panel, register `halogen::HalogenServiceProvider::<React>::new()` among its providers to run `halogen:install`, which scaffolds the panel with this renderer.

The panel serves the bundle at `/vendor/halogen-react/`: `app.js`, its stylesheet `app.css`, the fonts' `fonts.css`, Vite's `manifest.json`, and the entries of the modules that a host's asset module shares with the panel through the page's import map. Those are Halogen's `@halogenhq/core`, `@halogenhq/core/registry` and `@inertiajs/core`, and this renderer's `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react` and `@halogenhq/react`. A host's theme imports `@halogenhq/react/app.css`.

## License

Halogen is open-source software licensed under the [MIT license](LICENSE.md).
