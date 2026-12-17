# halogen-backup

The application's backups on a page of a [Halogen](https://github.com/halogenhq/halogen) panel, over Spatie's [laravel-backup](https://spatie.be/docs/laravel-backup-rust) for Laravel for Rust and [its Go port](https://spatie.be/docs/laravel-backup-go). Each destination has a card that says what is wrong with it, and one list has the archives of all of them. **Back up now** makes a backup on the queue, and the page follows it to its end. A scheduled run that failed at night shows there in the morning, with its reason.

| Edition | Package |
|---|---|
| [Laravel for Rust](rust/README.md) | `halogen-backup` |
| [Laravel for Go](go/README.md) | `github.com/halogenhq/halogen-backup/go` |

Neither package has a release yet. An edition's README has its installation from this repository, its settings and its tests.

A backup holds every tenant's data, and the page shows all of them. Read [who may see them](rust/README.md#who-may-see-them) before you give the ability.

The plugin draws with Halogen's own list and widgets, so it has no frontend of its own and runs on every renderer.

## Releases

A tag `vX.Y.Z` releases the crate and the Go module at that version, once `CHANGELOG.md` has a section of it, the manifest is at it and both build.

## Reporting a vulnerability

Report a vulnerability privately through the repository's security advisories, not in an issue. Once a release fixes it, the maintainers publish it in:

- Halogen's [plugin directory](https://github.com/halogenhq/plugins), through a pull request that adds it to `advisories.toml`, or an issue. `halogen:doctor --advisories` then warns the applications on an affected version.
- The database that the edition's tools read: [RustSec's](https://github.com/rustsec/advisory-db) for a crate, once it meets [the lower bounds of use](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md), and [Go's](https://go.dev/doc/security/vuln/) for a module, through an [issue](https://github.com/golang/vulndb/issues/new/choose).

## License

Licensed under the [MIT license](LICENSE).
