# Halogen Redirects

Keep every old address of your website working, from your [Halogen](https://halogenhq.dev) panel.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/redirects/cover-dark.webp">
  <img src="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/redirects/cover-light.webp" alt="The Redirects list: four old addresses, each beside the address that it leads to, with tabs for those kept from renames and added by hand">
</picture>

- A renamed record keeps its old address. Visitors get a 301 to its page.
- Redirects that you add by hand, for one address or a whole section such as `/blog/*`.
- The number of visits that each redirect answered.
- The addresses that visitors missed, with the page that links to them. One click adds a redirect.
- **Check a link** tells you where a pasted link leads.

## Install

| Laravel | Command | Setup |
|---|---|---|
| PHP | `composer require halogen/redirects` | [Guide](php/README.md) |
| Rust | `cargo add halogen-redirects` | [Guide](rust/README.md) |
| Go | `go get github.com/halogenhq/halogen-redirects/go` | [Guide](go/README.md) |

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions), report a bug in [Issues](https://github.com/halogenhq/halogen/issues) or a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## Contributing

This plugin is developed in [`plugins/redirects`](https://github.com/halogenhq/halogen/tree/main/plugins/redirects) of [halogenhq/halogen](https://github.com/halogenhq/halogen). `halogenhq/halogen-redirects` is its read-only copy. Open your pull request in halogenhq/halogen.

## License

[MIT](LICENSE)
