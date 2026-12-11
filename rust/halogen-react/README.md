# halogen-react

Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.

This crate serves Halogen's React renderer in a Laravel Rust application. It embeds the bundle built by `@halogenhq/react` and implements `halogen::Renderer` for `React`.

Add it beside `halogen` and choose it with `.renderer::<halogen_react::React>()` on your panel. Your binary serves the panel's assets without a Node process or an application frontend build.

Follow the [installation guide](https://halogenhq.dev/rust/docs/0.x/getting-started/installation) for registration and the [renderer guide](https://halogenhq.dev/rust/docs/0.x/concepts/schema-and-renderers) for how the schema reaches the browser.

[MIT license](LICENSE.md).
