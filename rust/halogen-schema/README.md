# halogen-schema

[![crates.io](https://img.shields.io/crates/v/halogen-schema)](https://crates.io/crates/halogen-schema) [![docs.rs](https://img.shields.io/docsrs/halogen-schema)](https://docs.rs/halogen-schema)

Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.

This crate defines the Rust types of Halogen's schema and page props. Its contract tests validate and round-trip the shared JSON Schema corpus and presence cases. Applications reach these types through `halogen::schema`.

## Install

For a tool that reads or writes the wire types directly:

```shell
cargo add halogen-schema serde_json
```

## Example

Read a notification from its wire representation:

```rust
use halogen_schema::{Notification, Status};

let notification: Notification = serde_json::from_str(
    r#"{"title":"Product saved","status":"success"}"#,
)?;
assert_eq!(notification.status, Status::Success);
Ok::<(), serde_json::Error>(())
```

The [schema reference](https://halogenhq.dev/docs/0.x/shared/schema) describes the wire format and its versioning rules.

## License

[MIT](LICENSE.md).
