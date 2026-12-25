# halogen-schema

[![crates.io](https://img.shields.io/crates/v/halogen-schema)](https://crates.io/crates/halogen-schema) [![docs.rs](https://img.shields.io/docsrs/halogen-schema)](https://docs.rs/halogen-schema)

The Rust types of the JSON that a [Halogen](https://crates.io/crates/halogen) panel sends to the browser. Halogen is open-source admin panels for Laravel.

An application has these types already, as `halogen::schema`. Install the crate for a tool that reads or writes the JSON on its own.

## Install

```shell
cargo add halogen-schema serde_json
```

## Read a notification

```rust
use halogen_schema::{Notification, Status};

let notification: Notification = serde_json::from_str(
    r#"{"title":"Product saved","status":"success"}"#,
)?;
assert_eq!(notification.status, Status::Success);
Ok::<(), serde_json::Error>(())
```

The [schema reference](https://halogenhq.dev/docs/0.x/shared/schema) describes every type.

## License

[MIT](LICENSE.md)
