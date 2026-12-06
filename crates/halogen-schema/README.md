# halogen-schema

The versioned UI schema of [Halogen](https://crates.io/crates/halogen), an admin panel framework for [Laravel for Rust](https://laravel.com/rust).

Halogen's builders describe a panel in these serde types. The panel's pages carry them to the browser as Inertia props, beside the props that every page shares and each page's own. This crate generates their TypeScript types into `@halogenhq/core`, the framework-free package that every renderer of the panel is written against, so the server and the browser read one definition. Applications reach the types through `halogen::schema` and don't depend on this crate directly.

Every resource and page carries the schema's version as `v`, which is `1`. The version changes only when the shape of the schema breaks, and this crate refuses to read any other. Components are open: a built-in component is a typed struct that converts into `{ component, ...props }`, so a plugin can add components of its own beside Halogen's.

## License

Halogen is open-source software licensed under the [MIT license](LICENSE.md).
