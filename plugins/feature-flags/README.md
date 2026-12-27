# Halogen Feature Flags

See whom each of your application's feature flags is on for, and turn them on and off, in your [Halogen](https://halogenhq.dev) panel.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/feature-flags/cover-dark.webp">
  <img src="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/feature-flags/cover-light.webp" alt="The page of the new-editor flag: on for 4 and off for 10, with the button Turn on for and a list of the people it is stored for">
</picture>

- Every flag that your code defines, with how many it's on and off for.
- Turning a flag on or off for one person, for a team or for the whole application.
- Changing all the stored values of a flag at once, or forgetting them.
- Seeing the flags and changing them are separate permissions.

It works on Laravel's own feature flags: Pennant in PHP, and the framework's in Rust and Go.

## Install

| Laravel | Command | Setup |
|---|---|---|
| PHP | `composer require halogen/feature-flags` | [Guide](php/README.md) |
| Rust | `cargo add halogen-feature-flags` | [Guide](rust/README.md) |
| Go | `go get github.com/halogenhq/halogen-feature-flags/go` | [Guide](go/README.md) |

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions), report a bug in [Issues](https://github.com/halogenhq/halogen/issues) or a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## Contributing

This plugin is developed in [`plugins/feature-flags`](https://github.com/halogenhq/halogen/tree/main/plugins/feature-flags) of [halogenhq/halogen](https://github.com/halogenhq/halogen). `halogenhq/halogen-feature-flags` is its read-only copy. Open your pull request in halogenhq/halogen.

## License

[MIT](LICENSE)
