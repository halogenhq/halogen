# Halogen Documents

Give the records of your [Halogen](https://halogenhq.dev) panel a PDF, such as an order's invoice. You write the view.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/documents/cover-dark.webp">
  <img src="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/documents/cover-light.webp" alt="A writer's fee statement, a PDF open over the page: two articles with their dates and fees, and the total">
</picture>

- Open a record's document over the page, to read, print or download.
- Open the documents of a selection in one file.
- Keep the file that was made, whatever changes in the record later, and make another version.
- Email it to the record's address.
- See every kept file on one page, with its record, its version and where it was sent.
- Delete old files after a time that you set.

## Install

| Laravel | Command | Setup |
|---|---|---|
| PHP | `composer require halogen/documents` | [Guide](php/README.md) |
| Rust | `cargo add halogen-documents` | [Guide](rust/README.md) |
| Go | `go get github.com/halogenhq/halogen-documents/go` | [Guide](go/README.md) |

It prints with Spatie's PDF package, which needs Chrome or Gotenberg.

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions), report a bug in [Issues](https://github.com/halogenhq/halogen/issues) or a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## Contributing

This plugin is developed in [`plugins/documents`](https://github.com/halogenhq/halogen/tree/main/plugins/documents) of [halogenhq/halogen](https://github.com/halogenhq/halogen). `halogenhq/halogen-documents` is its read-only copy. Open your pull request in halogenhq/halogen.

## License

[MIT](LICENSE)
