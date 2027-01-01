# Halogen Signature

Take a signature on a record of your [Halogen](https://halogenhq.dev) panel: in a form, in an action, on a record's page, in a list and in a filter.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/signature/cover-dark.webp">
  <img src="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/signature/cover-light.webp" alt="A signature on a record's page: the signer's name, the drawn signature, the words that they signed and the time">
</picture>

> [!IMPORTANT]
> A signature here records that somebody signed on a colleague's device, when, and which words they read. It doesn't prove who signed: the name is what was typed. Where the law or a contract asks for more, use a service made for it.

- Somebody types their name, draws in the box and accepts. Whoever can't draw uses the typed name.
- The record keeps the words that they read, the time and who was signed in on the device.
- Nobody changes a signature. You say who may clear one, and nobody may until you do.
- The picture stays on a private disk, and your code reads it for a PDF or an email.

## Install

| Laravel | Command | Setup |
|---|---|---|
| Rust | `cargo add halogen-signature` | [Guide](rust/README.md) |
| Go | `go get github.com/halogenhq/halogen-signature/go` | [Guide](go/README.md) |
| PHP | `composer require halogen/signature` | [Guide](php/README.md) |

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions), report a bug in [Issues](https://github.com/halogenhq/halogen/issues) or a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## Contributing

This plugin is developed in [`plugins/signature`](https://github.com/halogenhq/halogen/tree/main/plugins/signature) of [halogenhq/halogen](https://github.com/halogenhq/halogen). `halogenhq/halogen-signature` is its read-only copy. Open your pull request in halogenhq/halogen.

## License

[MIT](LICENSE). The box is drawn with [Signature Pad](https://github.com/szimek/signature_pad), whose MIT license each package carries in `dist/licenses.md`.
