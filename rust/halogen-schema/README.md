# halogen-schema

Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.

This crate holds the Rust types for Halogen's schema and page props. Builders produce these types, and Inertia carries them to the browser. Tests check them against the JSON Schema contract shared by both editions.

Applications use the types through `halogen::schema`; you don't need a direct dependency on this crate.

Read the [schema reference](https://halogenhq.dev/docs/main/shared/schema) for the wire format and its versioning rules.

[MIT license](LICENSE.md).
