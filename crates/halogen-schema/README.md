# halogen-schema

The versioned UI schema of [Halogen](https://crates.io/crates/halogen), an admin panel framework for [Laravel for Rust](https://laravel.com/rust).

Halogen's builders produce these serde types. They travel to the browser as Inertia props, where `@halogenhq/react` renders them from TypeScript types generated from this crate. Applications use them through `halogen::schema` and don't depend on this crate directly.

Every resource and page carries the schema version as `v`, which is `1`. `v` changes only when the shape of the schema breaks, and this crate refuses to read any other version. Components are open: a built-in component is a typed struct that converts into `{ component, ...props }`, so plugins can add components of their own.

## License

Halogen is open-source software licensed under the [MIT license](LICENSE.md).
