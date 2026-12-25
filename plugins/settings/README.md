# Halogen Settings

Keep your application's settings in a typed class or struct, edit them on a page of your [Halogen](https://halogenhq.dev) panel and read them in your code.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/settings/cover-dark.webp">
  <img src="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/settings/cover-light.webp" alt="The Settings page: the publication's name, tagline and contact email in a form, with tabs for redirects and a link check">
</picture>

- A page with the form and the policy that you choose.
- Encrypted secrets that never reach the browser.
- Two people can save at once without losing each other's changes.
- Settings of their own for each tenant.

## Install

| Laravel | Command | Setup |
|---|---|---|
| PHP | `composer require halogen/settings` | [Guide](php/README.md) |
| Rust | `cargo add halogen-settings` | [Guide](rust/README.md) |
| Go | `go get github.com/halogenhq/halogen-settings/go` | [Guide](go/README.md) |

In PHP, your settings are the classes of [Spatie's laravel-settings](https://github.com/spatie/laravel-settings).

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions), report a bug in [Issues](https://github.com/halogenhq/halogen/issues) or a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## Contributing

This plugin is developed in [`plugins/settings`](https://github.com/halogenhq/halogen/tree/main/plugins/settings) of [halogenhq/halogen](https://github.com/halogenhq/halogen). `halogenhq/halogen-settings` is its read-only copy. Open your pull request in halogenhq/halogen.

## License

[MIT](LICENSE)
