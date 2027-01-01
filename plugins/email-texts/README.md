# Halogen Email Texts

Let your team word the emails that your application sends, in each language, from your [Halogen](https://halogenhq.dev) panel.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/email-texts/cover-dark.webp">
  <img src="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/email-texts/cover-light.webp" alt="An email's form: the subject and the body, with tags for the reader's first name, the publication and the confirm button">
</picture>

- The subject and the body of each email, in every language that you send it in.
- A preview of the whole email as you type, with sample values.
- A test to your own address, and one button back to the default text.
- The tags that an email needs, such as its link, can't be left out.
- Texts of their own for each tenant.

Your code says which emails there are, what fills each tag and what the default text is. Laravel sends them as before.

## Install

| Laravel | Command | Setup |
|---|---|---|
| Rust | `cargo add halogen-email-texts` | [Guide](rust/README.md) |
| Go | `go get github.com/halogenhq/halogen-email-texts/go` | [Guide](go/README.md) |
| PHP | `composer require halogen/email-texts` | [Guide](php/README.md) |

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions), report a bug in [Issues](https://github.com/halogenhq/halogen/issues) or a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## Contributing

This plugin is developed in [`plugins/email-texts`](https://github.com/halogenhq/halogen/tree/main/plugins/email-texts) of [halogenhq/halogen](https://github.com/halogenhq/halogen). `halogenhq/halogen-email-texts` is its read-only copy. Open your pull request in halogenhq/halogen.

## License

[MIT](LICENSE)
