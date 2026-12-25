# Halogen Backup

See your application's backups in your [Halogen](https://halogenhq.dev) panel, download them and make one, with [Spatie's laravel-backup](https://spatie.be/docs/laravel-backup).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/backup/cover-dark.webp">
  <img src="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/backup/cover-light.webp" alt="The Backups page: the destination's card says Healthy with the newest archive's age and size, above the list of archives">
</picture>

- A card for each backup disk that says if it's healthy.
- A list of every archive, to download or delete.
- A **Back up now** button that follows the backup to its end.
- A download asks for the user's password.
- The newest backup of a disk can't be deleted.

## Install

| Laravel | Command | Setup |
|---|---|---|
| PHP | `composer require halogen/backup` | [Guide](php/README.md) |
| Rust | `cargo add halogen-backup --features database-postgres` | [Guide](rust/README.md) |
| Go | `go get github.com/halogenhq/halogen-backup/go` | [Guide](go/README.md) |

In Rust, use the feature of your own database, such as `database-mysql`.

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions), report a bug in [Issues](https://github.com/halogenhq/halogen/issues) or a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## Contributing

This plugin is developed in [`plugins/backup`](https://github.com/halogenhq/halogen/tree/main/plugins/backup) of [halogenhq/halogen](https://github.com/halogenhq/halogen). `halogenhq/halogen-backup` is its read-only copy. Open your pull request in halogenhq/halogen.

## License

[MIT](LICENSE)
