# halogen-macros

Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.

This crate supplies Halogen's procedural macros for Laravel Rust. They turn resource, page and action declarations into the code that connects models, policies and panel requests.

Use the macros through `halogen`, such as `#[halogen::resource]`. You don't need a direct dependency on this crate.

Read the [resource guide](https://halogenhq.dev/rust/docs/0.x/resources) to declare a form, table and policy for a model.

[MIT license](LICENSE.md).
