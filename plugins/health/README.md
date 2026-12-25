# Halogen Health

See the health checks of your application in your [Halogen](https://halogenhq.dev) panel and run them again, with [Spatie's laravel-health](https://spatie.be/docs/laravel-health).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/health/cover-dark.webp">
  <img src="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/health/cover-light.webp" alt="The Health page: cards for the database, the cache and the disk space used, above the last runs of the checks">
</picture>

- A card for each check with its last result.
- The runs of the last five days.
- A **Run checks** button.
- The number of checks that need attention, in the sidebar and on the dashboard.

## Install

| Laravel | Command | Setup |
|---|---|---|
| PHP | `composer require halogen/health` | [Guide](php/README.md) |
| Rust | `cargo add halogen-health` | [Guide](rust/README.md) |
| Go | `go get github.com/halogenhq/halogen-health/go` | [Guide](go/README.md) |

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions), report a bug in [Issues](https://github.com/halogenhq/halogen/issues) or a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## Contributing

This plugin is developed in [`plugins/health`](https://github.com/halogenhq/halogen/tree/main/plugins/health) of [halogenhq/halogen](https://github.com/halogenhq/halogen). `halogenhq/halogen-health` is its read-only copy. Open your pull request in halogenhq/halogen.

## License

[MIT](LICENSE)
